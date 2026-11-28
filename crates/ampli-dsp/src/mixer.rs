use std::f32::consts::FRAC_PI_4;

use serde::{Deserialize, Serialize};

use crate::util::{db_to_linear, linear_to_db, sanitize_sample};

pub const MAX_DYNAMIC_LINES: usize = 4;
/// -0.3 dBFS brickwall ceiling = 10^(-0.3/20) = 0.9660509
pub const SAFETY_CEILING_LINEAR: f32 = 0.966_050_9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DynamicLineKind {
    HardwareCapture,
    SystemLoopback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StripId {
    Guitar,
    Mic,
    Backing,
    Dynamic(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StripRouting {
    pub gain_db: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub send_bus_a: bool,
    pub send_bus_b: bool,
}

impl Default for StripRouting {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            pan: 0.0,
            mute: false,
            solo: false,
            send_bus_a: true,
            send_bus_b: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicStripState {
    pub id: u32,
    pub kind: DynamicLineKind,
    pub device_id: String,
    pub label: String,
    pub routing: StripRouting,
    pub paused_feedback: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StripMeter {
    pub peak_l_db: f32,
    pub peak_r_db: f32,
    pub rms_l_db: f32,
    pub clipped: bool,
}

pub struct MixerBlockMeters {
    pub guitar: StripMeter,
    pub mic: StripMeter,
    pub backing: StripMeter,
    pub dynamic: [(u32, StripMeter); MAX_DYNAMIC_LINES],
    pub dynamic_count: usize,
    pub bus_a: StripMeter,
    pub bus_b: StripMeter,
}

pub struct MixerInputs<'a> {
    pub guitar_l: &'a [f32],
    pub guitar_r: &'a [f32],
    pub mic: Option<&'a [f32]>,
    pub backing_l: Option<&'a [f32]>,
    pub backing_r: Option<&'a [f32]>,
    pub dynamic_l: [&'a [f32]; MAX_DYNAMIC_LINES],
    pub dynamic_r: [&'a [f32]; MAX_DYNAMIC_LINES],
}

impl<'a> MixerInputs<'a> {
    pub fn guitar_only(guitar_l: &'a [f32], guitar_r: &'a [f32]) -> Self {
        Self {
            guitar_l,
            guitar_r,
            mic: None,
            backing_l: None,
            backing_r: None,
            dynamic_l: [&[]; MAX_DYNAMIC_LINES],
            dynamic_r: [&[]; MAX_DYNAMIC_LINES],
        }
    }
}

/// Multi-line dual-bus mixer with hard loopback anti-feedback invariant and `-0.3 dBFS` safety limiter.
pub struct MixerGraph {
    guitar_routing: StripRouting,
    mic_routing: StripRouting,
    backing_routing: StripRouting,
    dynamic: Vec<DynamicStripState>,
    next_dynamic_id: u32,
    pub bus_a_gain_db: f32,
    pub bus_a_mute: bool,
    pub bus_b_gain_db: f32,
    pub bus_b_mute: bool,
    active_bus_a_device: Option<String>,
    active_bus_b_device: Option<String>,
}

impl MixerGraph {
    pub fn new(_sample_rate: f32) -> Self {
        Self {
            guitar_routing: StripRouting::default(),
            mic_routing: StripRouting { send_bus_a: false, send_bus_b: true, ..Default::default() },
            backing_routing: StripRouting { gain_db: -3.0, ..Default::default() },
            dynamic: Vec::with_capacity(MAX_DYNAMIC_LINES),
            next_dynamic_id: 1,
            bus_a_gain_db: 0.0,
            bus_a_mute: false,
            bus_b_gain_db: 0.0,
            bus_b_mute: false,
            active_bus_a_device: None,
            active_bus_b_device: None,
        }
    }

    pub fn set_active_bus_devices(&mut self, bus_a_id: Option<&str>, bus_b_id: Option<&str>) {
        self.active_bus_a_device = bus_a_id.map(|s| s.to_string());
        self.active_bus_b_device = bus_b_id.map(|s| s.to_string());
        self.enforce_loopback_guards();
    }

    fn enforce_loopback_guards(&mut self) {
        for strip in &mut self.dynamic {
            if strip.kind != DynamicLineKind::SystemLoopback {
                strip.paused_feedback = false;
                continue;
            }
            let hits_a = self.active_bus_a_device.as_deref() == Some(strip.device_id.as_str());
            let hits_b = self.active_bus_b_device.as_deref() == Some(strip.device_id.as_str());
            if hits_a || hits_b {
                strip.paused_feedback = true;
                if hits_a {
                    strip.routing.send_bus_a = false;
                }
                if hits_b {
                    strip.routing.send_bus_b = false;
                }
            } else {
                strip.paused_feedback = false;
            }
        }
    }

    pub fn add_dynamic_strip(
        &mut self,
        kind: DynamicLineKind,
        device_id: String,
        label: String,
    ) -> Result<u32, String> {
        if self.dynamic.len() >= MAX_DYNAMIC_LINES {
            return Err("Maximum 4 dynamic lines reached".to_string());
        }
        if kind == DynamicLineKind::SystemLoopback
            && (self.active_bus_a_device.as_deref() == Some(device_id.as_str())
                || self.active_bus_b_device.as_deref() == Some(device_id.as_str()))
        {
            return Err("Cannot loopback active Bus A or Bus B device (feedback guard)".to_string());
        }
        let id = self.next_dynamic_id;
        self.next_dynamic_id += 1;
        let default_routing = if kind == DynamicLineKind::SystemLoopback {
            StripRouting { send_bus_a: false, send_bus_b: true, ..Default::default() }
        } else {
            StripRouting::default()
        };
        self.dynamic.push(DynamicStripState {
            id,
            kind,
            device_id,
            label,
            routing: default_routing,
            paused_feedback: false,
        });
        Ok(id)
    }

    pub fn remove_dynamic_strip(&mut self, id: u32) -> bool {
        let prev = self.dynamic.len();
        self.dynamic.retain(|s| s.id != id);
        self.dynamic.len() < prev
    }

    pub fn dynamic_strips(&self) -> &[DynamicStripState] {
        &self.dynamic
    }

    pub fn set_routing(&mut self, id: StripId, mut routing: StripRouting) {
        if let StripId::Dynamic(dyn_id) = id {
            if let Some(strip) = self.dynamic.iter_mut().find(|s| s.id == dyn_id) {
                if strip.kind == DynamicLineKind::SystemLoopback {
                    if self.active_bus_a_device.as_deref() == Some(strip.device_id.as_str()) {
                        routing.send_bus_a = false;
                    }
                    if self.active_bus_b_device.as_deref() == Some(strip.device_id.as_str()) {
                        routing.send_bus_b = false;
                    }
                }
                strip.routing = routing;
            }
            return;
        }
        match id {
            StripId::Guitar => self.guitar_routing = routing,
            StripId::Mic => self.mic_routing = routing,
            StripId::Backing => self.backing_routing = routing,
            StripId::Dynamic(_) => {}
        }
    }

    pub fn get_routing(&self, id: StripId) -> StripRouting {
        match id {
            StripId::Guitar => self.guitar_routing,
            StripId::Mic => self.mic_routing,
            StripId::Backing => self.backing_routing,
            StripId::Dynamic(dyn_id) => self
                .dynamic
                .iter()
                .find(|s| s.id == dyn_id)
                .map(|s| s.routing)
                .unwrap_or_default(),
        }
    }

    pub fn is_strip_paused_feedback(&self, id: StripId) -> bool {
        match id {
            StripId::Dynamic(dyn_id) => self
                .dynamic
                .iter()
                .find(|s| s.id == dyn_id)
                .map(|s| s.paused_feedback)
                .unwrap_or(false),
            _ => false,
        }
    }

    #[inline]
    fn pan_gains(pan: f32) -> (f32, f32) {
        let angle = (pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
        (angle.cos(), angle.sin())
    }

    #[inline]
    fn safety_limit(x: f32) -> (f32, bool) {
        let x = sanitize_sample(x);
        if x.abs() <= SAFETY_CEILING_LINEAR * 0.85 {
            (x, false)
        } else {
            let knee_start = SAFETY_CEILING_LINEAR * 0.85;
            let excess = x.abs() - knee_start;
            let headroom = SAFETY_CEILING_LINEAR - knee_start;
            let compressed = knee_start + headroom * (excess / headroom).tanh();
            let out = x.signum() * compressed.min(SAFETY_CEILING_LINEAR);
            (out, x.abs() >= SAFETY_CEILING_LINEAR)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn accumulate_stereo(
        src_l: &[f32],
        src_r: &[f32],
        routing: StripRouting,
        any_solo: bool,
        paused: bool,
        n: usize,
        bus_a: &mut (&mut [f32], &mut [f32]),
        bus_b: &mut (&mut [f32], &mut [f32]),
    ) -> StripMeter {
        let active = !paused && !routing.mute && (!any_solo || routing.solo);
        let gain = if active { db_to_linear(routing.gain_db.clamp(-60.0, 12.0)) } else { 0.0 };
        let (pl, pr) = Self::pan_gains(routing.pan);
        let gl = gain * pl * std::f32::consts::SQRT_2;
        let gr = gain * pr * std::f32::consts::SQRT_2;

        let mut pk_l = 0.0_f32;
        let mut pk_r = 0.0_f32;
        let mut sum_sq = 0.0_f32;

        for i in 0..n {
            let sl = sanitize_sample(src_l.get(i).copied().unwrap_or(0.0)) * gl;
            let sr = sanitize_sample(src_r.get(i).copied().unwrap_or(0.0)) * gr;
            pk_l = pk_l.max(sl.abs());
            pk_r = pk_r.max(sr.abs());
            sum_sq += sl * sl;

            if active && routing.send_bus_a {
                bus_a.0[i] += sl;
                bus_a.1[i] += sr;
            }
            if active && routing.send_bus_b {
                bus_b.0[i] += sl;
                bus_b.1[i] += sr;
            }
        }

        let rms = (sum_sq / n.max(1) as f32).sqrt();
        StripMeter {
            peak_l_db: linear_to_db(pk_l),
            peak_r_db: linear_to_db(pk_r),
            rms_l_db: linear_to_db(rms),
            clipped: pk_l >= 1.0 || pk_r >= 1.0,
        }
    }

    pub fn mix_block(
        &mut self,
        inputs: &MixerInputs<'_>,
        mut bus_a: (&mut [f32], &mut [f32]),
        mut bus_b: (&mut [f32], &mut [f32]),
    ) -> MixerBlockMeters {
        let n = inputs
            .guitar_l
            .len()
            .min(inputs.guitar_r.len())
            .min(bus_a.0.len())
            .min(bus_a.1.len())
            .min(bus_b.0.len())
            .min(bus_b.1.len());

        bus_a.0[..n].fill(0.0);
        bus_a.1[..n].fill(0.0);
        bus_b.0[..n].fill(0.0);
        bus_b.1[..n].fill(0.0);

        let any_solo = self.guitar_routing.solo
            || self.mic_routing.solo
            || self.backing_routing.solo
            || self.dynamic.iter().any(|s| s.routing.solo);

        let guitar_m = Self::accumulate_stereo(
            inputs.guitar_l,
            inputs.guitar_r,
            self.guitar_routing,
            any_solo,
            false,
            n,
            &mut bus_a,
            &mut bus_b,
        );

        let mic_m = if let Some(mic) = inputs.mic {
            Self::accumulate_stereo(
                mic,
                mic,
                self.mic_routing,
                any_solo,
                false,
                n,
                &mut bus_a,
                &mut bus_b,
            )
        } else {
            StripMeter { peak_l_db: -120.0, peak_r_db: -120.0, rms_l_db: -120.0, clipped: false }
        };

        let backing_m = if let (Some(bl), Some(br)) = (inputs.backing_l, inputs.backing_r) {
            Self::accumulate_stereo(
                bl,
                br,
                self.backing_routing,
                any_solo,
                false,
                n,
                &mut bus_a,
                &mut bus_b,
            )
        } else {
            StripMeter { peak_l_db: -120.0, peak_r_db: -120.0, rms_l_db: -120.0, clipped: false }
        };

        let mut dyn_meters = [(0_u32, StripMeter::default()); MAX_DYNAMIC_LINES];
        let dyn_count = self.dynamic.len().min(MAX_DYNAMIC_LINES);
        for (idx, strip) in self.dynamic.iter().take(dyn_count).enumerate() {
            let m = Self::accumulate_stereo(
                inputs.dynamic_l[idx],
                inputs.dynamic_r[idx],
                strip.routing,
                any_solo,
                strip.paused_feedback,
                n,
                &mut bus_a,
                &mut bus_b,
            );
            dyn_meters[idx] = (strip.id, m);
        }

        let bus_a_m = Self::finalize_bus(bus_a.0, bus_a.1, n, self.bus_a_gain_db, self.bus_a_mute);
        let bus_b_m = Self::finalize_bus(bus_b.0, bus_b.1, n, self.bus_b_gain_db, self.bus_b_mute);

        MixerBlockMeters {
            guitar: guitar_m,
            mic: mic_m,
            backing: backing_m,
            dynamic: dyn_meters,
            dynamic_count: dyn_count,
            bus_a: bus_a_m,
            bus_b: bus_b_m,
        }
    }

    fn finalize_bus(l: &mut [f32], r: &mut [f32], n: usize, gain_db: f32, mute: bool) -> StripMeter {
        let g = if mute { 0.0 } else { db_to_linear(gain_db.clamp(-60.0, 12.0)) };
        let mut pk_l = 0.0_f32;
        let mut pk_r = 0.0_f32;
        let mut sum_sq = 0.0_f32;
        let mut clipped = false;

        for i in 0..n {
            let (ol, cl) = Self::safety_limit(l[i] * g);
            let (or, cr) = Self::safety_limit(r[i] * g);
            l[i] = ol;
            r[i] = or;
            pk_l = pk_l.max(ol.abs());
            pk_r = pk_r.max(or.abs());
            sum_sq += ol * ol;
            clipped |= cl || cr;
        }

        StripMeter {
            peak_l_db: linear_to_db(pk_l),
            peak_r_db: linear_to_db(pk_r),
            rms_l_db: linear_to_db((sum_sq / n.max(1) as f32).sqrt()),
            clipped,
        }
    }
}
