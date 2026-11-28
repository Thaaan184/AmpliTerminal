use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use ampli_dsp::asrc::AsrcStatus;
use ampli_dsp::cab_ir::PreparedIr;
use ampli_dsp::mixer::{DynamicLineKind, MixerGraph, MixerInputs, StripId, StripRouting, MAX_DYNAMIC_LINES};
use ampli_dsp::params::{ParamUpdate, VocalParams};
use ampli_dsp::rig::GuitarRig;

use crate::backing::BackingState;
use crate::config::{AudioConfig, AudioMode, BusId, SafetyRing};
use crate::engine::{
    compute_honest_rtl_ms, AudioEngine, BackingCmd, EngineFault, EngineStateSnapshot, EngineStatus,
    MixerStripDto,
};
use crate::telemetry::{
    asrc_status_to_flags, AtomicTelemetryHub, METER_FLAG_CLIPPED, METER_FLAG_MASTER_CLOCK,
    METER_FLAG_PAUSED_EXCL, METER_FLAG_PAUSED_FEEDBACK,
};

/// Deterministic software-only audio backend for `cargo test` and `--mock` desktop verification.
pub struct MockAudioBackend {
    config: AudioConfig,
    status: EngineStatus,
    fault: Option<EngineFault>,
    mixer: MixerGraph,
    guitar_routing: StripRouting,
    mic_routing: StripRouting,
    backing_routing: StripRouting,
    bus_b_active: bool,
    recording_active: bool,
    hub: Arc<AtomicTelemetryHub>,
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Default for MockAudioBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MockAudioBackend {
    pub fn new() -> Self {
        let mut config = AudioConfig::default();
        config.bus_a_device_id = Some("mock-spk-a".into());
        config.bus_b_device_id = Some("mock-vm-vaio".into());
        config.guitar_device_id = Some("mock-line-in".into());
        config.mic_device_id = Some("mock-usb-mic".into());

        let mut mixer = MixerGraph::new(48_000.0);
        mixer.set_active_bus_devices(
            config.bus_a_device_id.as_deref(),
            config.bus_b_device_id.as_deref(),
        );

        Self {
            config,
            status: EngineStatus::Idle,
            fault: None,
            mixer,
            guitar_routing: StripRouting::default(),
            mic_routing: StripRouting { send_bus_a: false, send_bus_b: true, ..Default::default() },
            backing_routing: StripRouting { gain_db: -3.0, ..Default::default() },
            bus_b_active: false,
            recording_active: false,
            hub: Arc::new(AtomicTelemetryHub::new()),
            stop_flag: Arc::new(AtomicBool::new(false)),
            worker: None,
        }
    }

    pub fn inject_fault(&mut self, code: &str, message: &str) {
        let _ = self.stop();
        self.status = EngineStatus::Fault;
        self.fault = Some(EngineFault {
            code: code.to_string(),
            message: message.to_string(),
            recoverable: true,
        });
        self.hub.engine_status.store(2, Ordering::Relaxed);
    }

    fn current_rtl_and_frames(&self) -> (u32, f32) {
        match self.config.mode {
            AudioMode::WasapiExclusive => {
                let ring_ms = match self.config.safety_ring {
                    SafetyRing::Tight => 1.5,
                    SafetyRing::Safe => 3.0,
                };
                (144, compute_honest_rtl_ms(3.0, 3.0, ring_ms, 3.0, 3.0))
            }
            AudioMode::MultiAppShared => (480, compute_honest_rtl_ms(10.0, 10.0, 5.0, 10.0, 10.0)),
        }
    }

    fn sync_bus_b_and_strips(&mut self) {
        self.bus_b_active = self.config.bus_b_device_id.is_some()
            && self.config.bus_b_device_id != self.config.bus_a_device_id;
        self.mixer.set_active_bus_devices(
            self.config.bus_a_device_id.as_deref(),
            self.config.bus_b_device_id.as_deref(),
        );
    }
}

impl Drop for MockAudioBackend {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

impl AudioEngine for MockAudioBackend {
    fn state(&self) -> EngineStateSnapshot {
        let (frames, rtl) = if self.status == EngineStatus::Running {
            self.current_rtl_and_frames()
        } else {
            (0, 0.0)
        };
        let strips = self
            .mixer
            .dynamic_strips()
            .iter()
            .map(|s| {
                let paused_excl = self.config.mode == AudioMode::WasapiExclusive
                    && s.kind == DynamicLineKind::SystemLoopback
                    && self.config.bus_a_device_id.as_deref() == Some(s.device_id.as_str());
                MixerStripDto {
                    id: s.id,
                    kind: s.kind,
                    device_id: s.device_id.clone(),
                    label: s.label.clone(),
                    routing: s.routing,
                    paused_exclusive: paused_excl,
                    paused_feedback: s.paused_feedback,
                }
            })
            .collect();

        EngineStateSnapshot {
            status: self.status,
            fault: self.fault.clone(),
            mode: self.config.mode,
            safety_ring: self.config.safety_ring,
            master_clock_label: if self.status == EngineStatus::Running {
                "Realtek 48 kHz".to_string()
            } else {
                "--".to_string()
            },
            sample_rate: 48_000,
            buffer_frames: frames,
            estimated_rtl_ms: rtl,
            bus_a_device_id: self.config.bus_a_device_id.clone(),
            bus_b_device_id: self.config.bus_b_device_id.clone(),
            bus_b_active: self.bus_b_active,
            guitar_device_id: self.config.guitar_device_id.clone(),
            mic_device_id: self.config.mic_device_id.clone(),
            guitar_routing: self.guitar_routing,
            mic_routing: self.mic_routing,
            backing_routing: self.backing_routing,
            mixer_strips: strips,
            recording_active: self.recording_active,
            direct_monitor_hint_dismissed: self.config.direct_monitor_hint_dismissed,
        }
    }

    fn start(&mut self) -> Result<EngineStateSnapshot, String> {
        let _ = self.stop();
        self.fault = None;
        self.status = EngineStatus::Running;
        self.sync_bus_b_and_strips();
        let (frames, rtl) = self.current_rtl_and_frames();

        self.hub.engine_status.store(1, Ordering::Relaxed);
        self.hub.mode.store(
            match self.config.mode {
                AudioMode::MultiAppShared => 0,
                AudioMode::WasapiExclusive => 1,
            },
            Ordering::Relaxed,
        );
        self.hub.buffer_frames.store(frames, Ordering::Relaxed);
        self.hub.estimated_rtl_bits.store(rtl.to_bits(), Ordering::Relaxed);

        let sf = Arc::new(AtomicBool::new(false));
        self.stop_flag = Arc::clone(&sf);
        let hub = Arc::clone(&self.hub);

        self.worker = Some(
            thread::Builder::new()
                .name("ampli-mock-dsp".into())
                .spawn(move || {
                    let mut rig = GuitarRig::new(48_000.0);
                    let mut mixer = MixerGraph::new(48_000.0);
                    let mut phase = 0.0_f32;
                    let mut mono = [0.0_f32; 144];
                    let mut gl = [0.0_f32; 144];
                    let mut gr = [0.0_f32; 144];
                    let mut al = [0.0_f32; 144];
                    let mut ar = [0.0_f32; 144];
                    let mut bl = [0.0_f32; 144];
                    let mut br = [0.0_f32; 144];

                    while !sf.load(Ordering::Acquire) {
                        for slot in &mut mono {
                            *slot = 0.18 * (phase).sin();
                            phase = (phase + std::f32::consts::TAU * 82.41 / 48_000.0) % std::f32::consts::TAU;
                        }
                        rig.process_block(&mono, &mut gl, &mut gr);
                        let inputs = MixerInputs {
                            guitar_l: &gl,
                            guitar_r: &gr,
                            mic: None,
                            backing_l: None,
                            backing_r: None,
                            dynamic_l: [&[]; MAX_DYNAMIC_LINES],
                            dynamic_r: [&[]; MAX_DYNAMIC_LINES],
                        };
                        let meters = mixer.mix_block(&inputs, (&mut al, &mut ar), (&mut bl, &mut br));
                        let tr = rig.tuner_reading();
                        hub.tuner_freq_bits.store(tr.freq_hz.to_bits(), Ordering::Relaxed);
                        hub.tuner_cents_bits.store(tr.cents.to_bits(), Ordering::Relaxed);
                        hub.tuner_midi.store(tr.midi_note as i32, Ordering::Relaxed);
                        hub.tuner_locked.store(if tr.locked { 1 } else { 0 }, Ordering::Relaxed);
                        hub.write_meter_slot(
                            0,
                            1,
                            meters.guitar.peak_l_db,
                            meters.guitar.peak_r_db,
                            meters.guitar.rms_l_db,
                            0.0,
                            METER_FLAG_MASTER_CLOCK | if meters.guitar.clipped { METER_FLAG_CLIPPED } else { 0 },
                        );
                        hub.write_meter_slot(
                            1,
                            2,
                            -36.0,
                            -36.0,
                            -42.0,
                            12.4,
                            asrc_status_to_flags(AsrcStatus::Locked, false),
                        );
                        hub.write_meter_slot(
                            3,
                            4,
                            meters.bus_a.peak_l_db,
                            meters.bus_a.peak_r_db,
                            meters.bus_a.rms_l_db,
                            0.0,
                            METER_FLAG_MASTER_CLOCK,
                        );
                        hub.write_meter_slot(
                            4,
                            5,
                            meters.bus_b.peak_l_db,
                            meters.bus_b.peak_r_db,
                            meters.bus_b.rms_l_db,
                            0.0,
                            0,
                        );
                        hub.meter_count.store(5, Ordering::Relaxed);
                        let _ = (METER_FLAG_PAUSED_EXCL, METER_FLAG_PAUSED_FEEDBACK);
                        thread::sleep(std::time::Duration::from_millis(16));
                    }
                })
                .expect("spawn mock thread"),
        );
        Ok(self.state())
    }

    fn stop(&mut self) -> Result<EngineStateSnapshot, String> {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
        self.status = EngineStatus::Idle;
        self.hub.engine_status.store(0, Ordering::Relaxed);
        self.hub.buffer_frames.store(0, Ordering::Relaxed);
        self.hub.estimated_rtl_bits.store(0.0_f32.to_bits(), Ordering::Relaxed);
        Ok(self.state())
    }

    fn apply_config(&mut self, cfg: AudioConfig) -> Result<EngineStateSnapshot, String> {
        self.config = cfg;
        self.sync_bus_b_and_strips();
        if self.status == EngineStatus::Running {
            let (frames, rtl) = self.current_rtl_and_frames();
            self.hub.buffer_frames.store(frames, Ordering::Relaxed);
            self.hub.estimated_rtl_bits.store(rtl.to_bits(), Ordering::Relaxed);
        }
        Ok(self.state())
    }

    fn send_param(&mut self, _upd: ParamUpdate) -> Result<(), String> {
        Ok(())
    }

    fn set_vocal_params(&mut self, _params: VocalParams) -> Result<(), String> {
        Ok(())
    }

    fn load_ir(&mut self, _ir: PreparedIr) -> Result<(), String> {
        Ok(())
    }

    fn add_line(&mut self, kind: DynamicLineKind, device_id: String) -> Result<u32, String> {
        let label = format!("Line {}", device_id);
        self.mixer.add_dynamic_strip(kind, device_id, label)
    }

    fn remove_line(&mut self, line_id: u32) -> Result<(), String> {
        self.mixer.remove_dynamic_strip(line_id);
        Ok(())
    }

    fn set_strip_routing(&mut self, id: StripId, routing: StripRouting) -> Result<(), String> {
        match id {
            StripId::Guitar => self.guitar_routing = routing,
            StripId::Mic => self.mic_routing = routing,
            StripId::Backing => self.backing_routing = routing,
            StripId::Dynamic(_) => self.mixer.set_routing(id, routing),
        }
        Ok(())
    }

    fn set_bus_master(&mut self, _bus: BusId, _gain_db: f32, _mute: bool) -> Result<(), String> {
        Ok(())
    }

    fn backing_cmd(&mut self, _cmd: BackingCmd) -> Result<BackingState, String> {
        Ok(BackingState {
            loaded_path: None,
            playing: false,
            position_sec: 0.0,
            duration_sec: 0.0,
            loop_a_sec: None,
            loop_b_sec: None,
            speed: 1.0,
        })
    }

    fn toggle_record(&mut self, _bus: Option<BusId>) -> Result<bool, String> {
        self.recording_active = !self.recording_active;
        self.hub.rec_active.store(if self.recording_active { 1 } else { 0 }, Ordering::Relaxed);
        Ok(self.recording_active)
    }

    fn reset_counters(&mut self) {
        self.hub.xrun_count.store(0, Ordering::Relaxed);
    }

    fn dismiss_direct_monitor_hint(&mut self) {
        self.config.direct_monitor_hint_dismissed = true;
    }

    fn telemetry_hub(&self) -> Arc<AtomicTelemetryHub> {
        Arc::clone(&self.hub)
    }
}
