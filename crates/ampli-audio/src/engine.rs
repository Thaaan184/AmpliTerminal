use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use ampli_dsp::asrc::{asrc_pair, AsrcConsumer, AsrcProducer, AsrcStatus};
use ampli_dsp::cab_ir::PreparedIr;
use ampli_dsp::mixer::{DynamicLineKind, MixerGraph, MixerInputs, StripId, StripRouting, MAX_DYNAMIC_LINES};
use ampli_dsp::params::{ParamUpdate, VocalParams};
use ampli_dsp::rig::GuitarRig;
use ampli_dsp::vocal::VocalStrip;
use serde::{Deserialize, Serialize};
use windows::Win32::Media::Audio::{AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_E_DEVICE_INVALIDATED};

use crate::backing::{BackingPlayer, BackingState};
use crate::config::{load_config, save_config, AudioConfig, AudioMode, BusId, SafetyRing, SavedDynamicLine};
use crate::devices::enumerate_audio_devices;
use crate::recorder::WavRecorder;
use crate::telemetry::{
    asrc_status_to_flags, AtomicTelemetryHub, METER_FLAG_CLIPPED, METER_FLAG_MASTER_CLOCK,
    METER_FLAG_PAUSED_EXCL, METER_FLAG_PAUSED_FEEDBACK,
};
use crate::wasapi_io::{
    decode_frames_to_stereo, encode_stereo_to_wasapi, get_render_and_capture_services,
    open_exclusive_stream, open_shared_stream, MmcssGuard, WasapiError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineStatus {
    Idle,
    Running,
    Fault,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineFault {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixerStripDto {
    pub id: u32,
    pub kind: DynamicLineKind,
    pub device_id: String,
    pub label: String,
    pub routing: StripRouting,
    pub paused_exclusive: bool,
    pub paused_feedback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStateSnapshot {
    pub status: EngineStatus,
    pub fault: Option<EngineFault>,
    pub mode: AudioMode,
    pub safety_ring: SafetyRing,
    pub master_clock_label: String,
    pub sample_rate: u32,
    pub buffer_frames: u32,
    pub estimated_rtl_ms: f32,
    pub bus_a_device_id: Option<String>,
    pub bus_b_device_id: Option<String>,
    pub bus_b_active: bool,
    pub guitar_device_id: Option<String>,
    pub mic_device_id: Option<String>,
    pub guitar_routing: StripRouting,
    pub mic_routing: StripRouting,
    pub backing_routing: StripRouting,
    pub mixer_strips: Vec<MixerStripDto>,
    pub recording_active: bool,
    pub direct_monitor_hint_dismissed: bool,
}

pub enum BackingCmd {
    Load(PathBuf),
    Play,
    Pause,
    Seek(f32),
    SetLoop(Option<f32>, Option<f32>),
    SetSpeed(f32),
}

pub enum EngineRtCmd {
    Param(ParamUpdate),
    Vocal(VocalParams),
    SwapIr(PreparedIr),
    SetRouting(StripId, StripRouting),
    SetBusGainMute { bus: BusId, gain_db: f32, mute: bool },
    Backing(BackingCmd),
    ToggleRecord(Option<BusId>),
}

/// Deduplicated honest RTL estimator (prevents double-counting DMA duration in `GetStreamLatency`).
pub fn compute_honest_rtl_ms(
    capture_period_ms: f32,
    render_period_ms: f32,
    safety_ring_ms: f32,
    cap_stream_latency_ms: f32,
    ren_stream_latency_ms: f32,
) -> f32 {
    let buffer_rtl = capture_period_ms + render_period_ms + safety_ring_ms;
    let extra_cap = (cap_stream_latency_ms - capture_period_ms).max(0.0);
    let extra_ren = (ren_stream_latency_ms - render_period_ms).max(0.0);
    let hardware_floor = (extra_cap + extra_ren).max(1.5);
    buffer_rtl + hardware_floor
}

pub trait AudioEngine: Send {
    fn state(&self) -> EngineStateSnapshot;
    fn start(&mut self) -> Result<EngineStateSnapshot, String>;
    fn stop(&mut self) -> Result<EngineStateSnapshot, String>;
    fn apply_config(&mut self, cfg: AudioConfig) -> Result<EngineStateSnapshot, String>;
    fn send_param(&mut self, upd: ParamUpdate) -> Result<(), String>;
    fn set_vocal_params(&mut self, params: VocalParams) -> Result<(), String>;
    fn load_ir(&mut self, ir: PreparedIr) -> Result<(), String>;
    fn add_line(&mut self, kind: DynamicLineKind, device_id: String) -> Result<u32, String>;
    fn remove_line(&mut self, line_id: u32) -> Result<(), String>;
    fn set_strip_routing(&mut self, id: StripId, routing: StripRouting) -> Result<(), String>;
    fn set_bus_master(&mut self, bus: BusId, gain_db: f32, mute: bool) -> Result<(), String>;
    fn backing_cmd(&mut self, cmd: BackingCmd) -> Result<BackingState, String>;
    fn toggle_record(&mut self, bus: Option<BusId>) -> Result<bool, String>;
    fn reset_counters(&mut self);
    fn dismiss_direct_monitor_hint(&mut self);
    fn telemetry_hub(&self) -> Arc<AtomicTelemetryHub>;
}

struct RunningWorker {
    stop_flag: Arc<AtomicBool>,
    rt_tx: Sender<EngineRtCmd>,
    master_join: Option<JoinHandle<()>>,
    aux_joins: Vec<JoinHandle<()>>,
    gc_join: Option<JoinHandle<()>>,
}

impl RunningWorker {
    fn shutdown(mut self) {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(h) = self.master_join.take() {
            let _ = h.join();
        }
        for h in self.aux_joins.drain(..) {
            let _ = h.join();
        }
        if let Some(h) = self.gc_join.take() {
            let _ = h.join();
        }
    }
}

pub struct HybridWasapiEngine {
    config_path: PathBuf,
    config: AudioConfig,
    status: EngineStatus,
    fault: Option<EngineFault>,
    runtime_fault: Arc<std::sync::Mutex<Option<EngineFault>>>,
    master_clock_label: String,
    sample_rate: u32,
    buffer_frames: u32,
    estimated_rtl_ms: f32,
    bus_b_active: bool,
    guitar_routing: StripRouting,
    mic_routing: StripRouting,
    backing_routing: StripRouting,
    dynamic_strips: Vec<MixerStripDto>,
    next_dyn_id: u32,
    recording_active: bool,
    hub: Arc<AtomicTelemetryHub>,
    worker: Option<RunningWorker>,
    cached_rig_params: ampli_dsp::params::RigParams,
}

impl HybridWasapiEngine {
    pub fn new(config_path: PathBuf) -> Self {
        let loaded = load_config(&config_path);
        let config = loaded.clone().unwrap_or_default();
        let mut engine = Self {
            config_path,
            config,
            status: EngineStatus::Idle,
            fault: None,
            runtime_fault: Arc::new(std::sync::Mutex::new(None)),
            master_clock_label: "--".to_string(),
            sample_rate: 48_000,
            buffer_frames: 0,
            estimated_rtl_ms: 0.0,
            bus_b_active: false,
            guitar_routing: StripRouting::default(),
            mic_routing: StripRouting { send_bus_a: false, send_bus_b: true, ..Default::default() },
            backing_routing: StripRouting { gain_db: -3.0, ..Default::default() },
            dynamic_strips: Vec::new(),
            next_dyn_id: 1,
            recording_active: false,
            hub: Arc::new(AtomicTelemetryHub::new()),
            worker: None,
            cached_rig_params: ampli_dsp::params::RigParams::default(),
        };

        // Populate dynamic lines from saved config
        for line in &engine.config.dynamic_lines.clone() {
            let id = engine.next_dyn_id;
            engine.next_dyn_id += 1;
            engine.dynamic_strips.push(MixerStripDto {
                id,
                kind: line.kind,
                device_id: line.device_id.clone(),
                label: line.label.clone(),
                routing: StripRouting::default(),
                paused_exclusive: false,
                paused_feedback: false,
            });
        }

        // Subsequent runs with existing config auto-start cleanly (falling back to Idle/Fault if missing/busy)
        if loaded.is_some() {
            let _ = engine.start();
        }
        engine
    }

    fn resolve_defaults_if_missing(&mut self) -> Result<(), String> {
        let catalog = enumerate_audio_devices()?;
        if self.config.bus_a_device_id.is_none() {
            let spk = catalog
                .render
                .iter()
                .find(|d| d.name.contains("Realtek") && d.name.contains("Speaker"))
                .or_else(|| catalog.render.iter().find(|d| !d.is_virtual_bus))
                .or_else(|| catalog.render.first());
            self.config.bus_a_device_id = spk.map(|d| d.id.clone());
        }
        if self.config.guitar_device_id.is_none() {
            let line_in = catalog
                .capture
                .iter()
                .find(|d| d.is_line_in)
                .or_else(|| catalog.capture.iter().find(|d| d.name.contains("Line In")));
            self.config.guitar_device_id = line_in.map(|d| d.id.clone());
        }
        if self.config.bus_b_device_id.is_none() {
            let vm = catalog.render.iter().find(|d| d.is_virtual_bus);
            self.config.bus_b_device_id = vm.map(|d| d.id.clone());
        }
        if self.config.mic_device_id.is_none() {
            let mic = catalog
                .capture
                .iter()
                .find(|d| !d.is_line_in && !d.is_virtual_bus && d.name.contains("USB"))
                .or_else(|| catalog.capture.iter().find(|d| !d.is_line_in && !d.is_virtual_bus));
            self.config.mic_device_id = mic.map(|d| d.id.clone());
        }
        Ok(())
    }

    fn sync_hub_idle(&self) {
        self.hub.engine_status.store(
            match self.status {
                EngineStatus::Idle => 0,
                EngineStatus::Running => 1,
                EngineStatus::Fault => 2,
            },
            Ordering::Relaxed,
        );
        self.hub.mode.store(
            match self.config.mode {
                AudioMode::MultiAppShared => 0,
                AudioMode::WasapiExclusive => 1,
            },
            Ordering::Relaxed,
        );
        self.hub.buffer_frames.store(self.buffer_frames, Ordering::Relaxed);
        self.hub.sample_rate.store(self.sample_rate, Ordering::Relaxed);
        self.hub.estimated_rtl_bits.store(self.estimated_rtl_ms.to_bits(), Ordering::Relaxed);
    }

    fn spawn_capture_thread(
        device_id: String,
        loopback: bool,
        mut prod: AsrcProducer,
        stop_flag: Arc<AtomicBool>,
        err_tx: Sender<WasapiError>,
    ) -> JoinHandle<()> {
        thread::Builder::new()
            .name(if loopback { "ampli-loopback-cap".into() } else { "ampli-aux-cap".into() })
            .spawn(move || {
                crate::wasapi_io::init_com_mta();
                let _mmcss = MmcssGuard::enter_pro_audio();
                let opened = match open_shared_stream(&device_id, loopback) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = err_tx.send(e);
                        return;
                    }
                };
                let (_, Some(cap_client)) = get_render_and_capture_services(&opened.client) else {
                    return;
                };
                if unsafe { opened.client.Start() }.is_err() {
                    return;
                }
                let mut scratch = vec![0.0_f32; 8192];
                while !stop_flag.load(Ordering::Acquire) {
                    if let Some(ev) = opened.event.as_ref() {
                        ev.wait(25);
                    } else {
                        thread::sleep(std::time::Duration::from_millis(5));
                    }
                    loop {
                        let mut ptr: *mut u8 = std::ptr::null_mut();
                        let mut frames = 0_u32;
                        let mut flags = 0_u32;
                        let hr = unsafe { cap_client.GetBuffer(&mut ptr, &mut frames, &mut flags, None, None) };
                        if let Err(e) = hr {
                            if e.code() == AUDCLNT_E_DEVICE_INVALIDATED {
                                let _ = err_tx.send(WasapiError::from_win("Capture invalidated", e));
                            }
                            break;
                        }
                        if frames == 0 {
                            let _ = unsafe { cap_client.ReleaseBuffer(0) };
                            break;
                        }
                        let f_usize = (frames as usize).min(scratch.len() / 2);
                        if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                            scratch[..f_usize * 2].fill(0.0);
                        } else {
                            unsafe { decode_frames_to_stereo(ptr, f_usize, &opened.format, &mut scratch) };
                        }
                        prod.push_interleaved_stereo(&scratch[..f_usize * 2]);
                        let _ = unsafe { cap_client.ReleaseBuffer(frames) };
                    }
                }
                let _ = unsafe { opened.client.Stop() };
            })
            .expect("spawn aux capture thread")
    }
}

impl Drop for HybridWasapiEngine {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

impl AudioEngine for HybridWasapiEngine {
    fn state(&self) -> EngineStateSnapshot {
        let rt_fault = self.runtime_fault.lock().ok().and_then(|g| g.clone());
        let (status, fault) = if let Some(f) = rt_fault {
            (EngineStatus::Fault, Some(f))
        } else {
            (self.status, self.fault.clone())
        };
        let is_excl = self.config.mode == AudioMode::WasapiExclusive;
        let mixer_strips = self
            .dynamic_strips
            .iter()
            .cloned()
            .map(|mut s| {
                let is_loop = s.kind == DynamicLineKind::SystemLoopback;
                s.paused_exclusive = is_excl && is_loop;
                s.paused_feedback = is_loop
                    && (self.config.bus_a_device_id.as_deref() == Some(s.device_id.as_str())
                        || self.config.bus_b_device_id.as_deref() == Some(s.device_id.as_str()));
                s
            })
            .collect();
        EngineStateSnapshot {
            status,
            fault,
            mode: self.config.mode,
            safety_ring: self.config.safety_ring,
            master_clock_label: self.master_clock_label.clone(),
            sample_rate: self.sample_rate,
            buffer_frames: self.buffer_frames,
            estimated_rtl_ms: self.estimated_rtl_ms,
            bus_a_device_id: self.config.bus_a_device_id.clone(),
            bus_b_device_id: self.config.bus_b_device_id.clone(),
            bus_b_active: self.bus_b_active,
            guitar_device_id: self.config.guitar_device_id.clone(),
            mic_device_id: self.config.mic_device_id.clone(),
            guitar_routing: self.guitar_routing,
            mic_routing: self.mic_routing,
            backing_routing: self.backing_routing,
            mixer_strips,
            recording_active: self.recording_active,
            direct_monitor_hint_dismissed: self.config.direct_monitor_hint_dismissed,
        }
    }

    fn start(&mut self) -> Result<EngineStateSnapshot, String> {
        let _ = self.stop();
        self.fault = None;
        if let Ok(mut g) = self.runtime_fault.lock() {
            *g = None;
        }
        self.resolve_defaults_if_missing()?;

        let bus_a_id = self
            .config
            .bus_a_device_id
            .clone()
            .ok_or_else(|| "No Bus A render device available".to_string())?;
        let guitar_id = self.config.guitar_device_id.clone();

        let (rt_tx, rt_rx) = mpsc::channel::<EngineRtCmd>();
        let (gc_tx, gc_rx): (Sender<PreparedIr>, Receiver<PreparedIr>) = mpsc::channel();
        let (err_tx, err_rx) = mpsc::channel::<WasapiError>();
        let stop_flag = Arc::new(AtomicBool::new(false));

        // Open Bus A render first on control thread to validate Exclusive/Shared availability cleanly
        let opened_bus_a = match self.config.mode {
            AudioMode::WasapiExclusive => open_exclusive_stream(&bus_a_id),
            AudioMode::MultiAppShared => open_shared_stream(&bus_a_id, false),
        };
        let opened_bus_a = match opened_bus_a {
            Ok(s) => s,
            Err(e) => {
                self.status = EngineStatus::Fault;
                self.fault = Some(EngineFault {
                    code: e.code.clone(),
                    message: e.message.clone(),
                    recoverable: e.recoverable,
                });
                self.sync_hub_idle();
                return Err(e.message);
            }
        };

        let sr = opened_bus_a.format.sample_rate;
        let ren_frames = opened_bus_a.format.period_frames;
        let ren_ms = opened_bus_a.format.period_ms;
        let ren_lat = opened_bus_a.format.stream_latency_ms;

        // Open guitar capture (Exclusive in Exclusive mode, Shared in Multi-App)
        let mut cap_ms = ren_ms;
        let mut cap_lat = ren_lat;
        let mut aux_joins = Vec::new();
        let mut guitar_cons_opt: Option<AsrcConsumer> = None;

        if let Some(gid) = guitar_id {
            let opened_g = match self.config.mode {
                AudioMode::WasapiExclusive => open_exclusive_stream(&gid),
                AudioMode::MultiAppShared => open_shared_stream(&gid, false),
            };
            match opened_g {
                Ok(og) => {
                    cap_ms = og.format.period_ms;
                    cap_lat = og.format.stream_latency_ms;
                    let target_prefill = if self.config.mode == AudioMode::WasapiExclusive
                        && og.format.period_frames == ren_frames
                    {
                        match self.config.safety_ring {
                            SafetyRing::Tight => (og.format.period_frames as f32 * 0.5).max(48.0),
                            SafetyRing::Safe => og.format.period_frames as f32,
                        }
                    } else {
                        (og.format.period_frames as f32 * 1.1).max(ren_frames as f32)
                    };
                    let (mut prod, cons) = asrc_pair(4096, target_prefill);
                    guitar_cons_opt = Some(cons);
                    let sf = Arc::clone(&stop_flag);
                    let etx = err_tx.clone();
                    let j = thread::Builder::new()
                        .name("ampli-guitar-cap".into())
                        .spawn(move || {
                            let og = og;
                            crate::wasapi_io::init_com_mta();
                            let _mmcss = MmcssGuard::enter_pro_audio();
                            let (_, Some(cap)) = get_render_and_capture_services(&og.client) else { return };
                            if unsafe { og.client.Start() }.is_err() {
                                return;
                            }
                            let mut buf = vec![0.0_f32; 4096];
                            while !sf.load(Ordering::Acquire) {
                                if let Some(ev) = og.event.as_ref() {
                                    ev.wait(25);
                                }
                                loop {
                                    let mut ptr = std::ptr::null_mut();
                                    let mut frames = 0_u32;
                                    let mut flags = 0_u32;
                                    let hr = unsafe { cap.GetBuffer(&mut ptr, &mut frames, &mut flags, None, None) };
                                    if let Err(e) = hr {
                                        if e.code() == AUDCLNT_E_DEVICE_INVALIDATED {
                                            let _ = etx.send(WasapiError::from_win("Guitar capture invalidated", e));
                                        }
                                        break;
                                    }
                                    if frames == 0 {
                                        let _ = unsafe { cap.ReleaseBuffer(0) };
                                        break;
                                    }
                                    let f_u = (frames as usize).min(buf.len() / 2);
                                    if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                                        buf[..f_u * 2].fill(0.0);
                                    } else {
                                        unsafe { decode_frames_to_stereo(ptr, f_u, &og.format, &mut buf) };
                                    }
                                    prod.push_interleaved_stereo(&buf[..f_u * 2]);
                                    let _ = unsafe { cap.ReleaseBuffer(frames) };
                                }
                            }
                            let _ = unsafe { og.client.Stop() };
                        })
                        .expect("spawn guitar capture");
                    aux_joins.push(j);
                }
                Err(e) => {
                    self.status = EngineStatus::Fault;
                    self.fault = Some(EngineFault {
                        code: e.code.clone(),
                        message: e.message.clone(),
                        recoverable: e.recoverable,
                    });
                    self.sync_hub_idle();
                    return Err(e.message);
                }
            }
        }

        // Secondary Mic capture (always Shared Low-Latency IAudioClient3 + ASRC)
        let mut mic_cons_opt: Option<AsrcConsumer> = None;
        if let Some(mid) = self.config.mic_device_id.clone() {
            let (prod, cons) = asrc_pair(4096, 480.0);
            mic_cons_opt = Some(cons);
            aux_joins.push(Self::spawn_capture_thread(
                mid,
                false,
                prod,
                Arc::clone(&stop_flag),
                err_tx.clone(),
            ));
        }

        // Dynamic lines capture (HardwareCapture or SystemLoopback, skipped when paused by Exclusive or feedback guard)
        let is_excl = self.config.mode == AudioMode::WasapiExclusive;
        let mut dyn_consumers: Vec<Option<AsrcConsumer>> = Vec::with_capacity(MAX_DYNAMIC_LINES);
        for d in self.dynamic_strips.iter().take(MAX_DYNAMIC_LINES) {
            let is_loop = d.kind == DynamicLineKind::SystemLoopback;
            let paused_excl = is_excl && is_loop;
            let paused_fb = is_loop
                && (d.device_id == bus_a_id
                    || self.config.bus_b_device_id.as_deref() == Some(d.device_id.as_str()));
            if paused_excl || paused_fb {
                dyn_consumers.push(None);
            } else {
                let (prod, cons) = asrc_pair(4096, 480.0);
                dyn_consumers.push(Some(cons));
                aux_joins.push(Self::spawn_capture_thread(
                    d.device_id.clone(),
                    is_loop,
                    prod,
                    Arc::clone(&stop_flag),
                    err_tx.clone(),
                ));
            }
        }

        // Concurrent Bus B render (Shared Low-Latency IAudioClient3 + ASRC, active in BOTH Exclusive and Multi-App!)
        let mut bus_b_prod_opt: Option<AsrcProducer> = None;
        self.bus_b_active = false;
        if let Some(bid) = self.config.bus_b_device_id.clone() {
            if bid != bus_a_id {
                if let Ok(ob) = open_shared_stream(&bid, false) {
                    self.bus_b_active = true;
                    let (prod, mut cons) = asrc_pair(8192, (ob.format.period_frames as f32).max(192.0));
                    bus_b_prod_opt = Some(prod);
                    let sf = Arc::clone(&stop_flag);
                    let j = thread::Builder::new()
                        .name("ampli-bus-b-ren".into())
                        .spawn(move || {
                            let ob = ob;
                            crate::wasapi_io::init_com_mta();
                            let _mmcss = MmcssGuard::enter_pro_audio();
                            let (Some(ren), _) = get_render_and_capture_services(&ob.client) else { return };
                            if unsafe { ob.client.Start() }.is_err() {
                                return;
                            }
                            let mut l = vec![0.0_f32; 2048];
                            let mut r = vec![0.0_f32; 2048];
                            while !sf.load(Ordering::Acquire) {
                                if let Some(ev) = ob.event.as_ref() {
                                    ev.wait(25);
                                }
                                let pad = unsafe { ob.client.GetCurrentPadding().unwrap_or(0) };
                                let total = unsafe { ob.client.GetBufferSize().unwrap_or(ob.format.period_frames) };
                                let avail = total.saturating_sub(pad) as usize;
                                if avail == 0 {
                                    continue;
                                }
                                let n = avail.min(2048);
                                if let Ok(dst) = unsafe { ren.GetBuffer(n as u32) } {
                                    cons.pull_resampled(&mut l[..n], &mut r[..n]);
                                    if let Some(nn) = std::ptr::NonNull::new(dst) {
                                        unsafe { encode_stereo_to_wasapi(&l[..n], &r[..n], n, &ob.format, nn) };
                                    }
                                    let _ = unsafe { ren.ReleaseBuffer(n as u32, 0) };
                                }
                            }
                            let _ = unsafe { ob.client.Stop() };
                        })
                        .expect("spawn bus b render");
                    aux_joins.push(j);
                }
            }
        }

        // Off-thread GC for retired Cab IR buffers
        let gc_sf = Arc::clone(&stop_flag);
        let gc_join = thread::Builder::new()
            .name("ampli-ir-gc".into())
            .spawn(move || {
                while !gc_sf.load(Ordering::Acquire) {
                    while let Ok(old_ir) = gc_rx.recv_timeout(std::time::Duration::from_millis(50)) {
                        drop(old_ir);
                    }
                }
            })
            .ok();

        let safety_ms = match self.config.safety_ring {
            SafetyRing::Tight => cap_ms * 0.5,
            SafetyRing::Safe => cap_ms,
        };
        let honest_rtl = compute_honest_rtl_ms(cap_ms, ren_ms, safety_ms, cap_lat, ren_lat);

        self.sample_rate = sr;
        self.buffer_frames = ren_frames;
        self.estimated_rtl_ms = honest_rtl;
        self.master_clock_label = format!("Bus A {} Hz", sr);
        self.status = EngineStatus::Running;
        self.sync_hub_idle();

        // Spawn master Bus A render + DSP thread
        let hub = Arc::clone(&self.hub);
        let rt_fault_ref = Arc::clone(&self.runtime_fault);
        let sf = Arc::clone(&stop_flag);
        let rig_params = self.cached_rig_params.clone();
        let rec_dir = PathBuf::from(&self.config.recording_dir);
        let rec_bus = self.config.recording_bus;
        let dyn_cfg = self.dynamic_strips.clone();
        let bus_a_clone = Some(bus_a_id);
        let bus_b_clone = self.config.bus_b_device_id.clone();

        let master_join = thread::Builder::new()
            .name("ampli-master-dsp".into())
            .spawn(move || {
                let opened_bus_a = opened_bus_a;
                crate::wasapi_io::init_com_mta();
                let _mmcss = MmcssGuard::enter_pro_audio();
                let (Some(ren_client), _) = get_render_and_capture_services(&opened_bus_a.client) else {
                    return;
                };

                let mut rig = GuitarRig::new(sr as f32);
                rig.apply_update(ParamUpdate::ApplyRigParams(Box::new(rig_params)));
                let mut vocal = VocalStrip::new(sr as f32);
                let mut mixer = MixerGraph::new(sr as f32);
                mixer.set_active_bus_devices(bus_a_clone.as_deref(), bus_b_clone.as_deref());
                for d in &dyn_cfg {
                    let _ = mixer.add_dynamic_strip(d.kind, d.device_id.clone(), d.label.clone());
                }
                let mut backing = BackingPlayer::new(sr);
                let mut recorder: Option<WavRecorder> = None;

                let mut g_in_l = vec![0.0_f32; 2048];
                let mut g_in_r = vec![0.0_f32; 2048];
                let mut g_out_l = vec![0.0_f32; 2048];
                let mut g_out_r = vec![0.0_f32; 2048];
                let mut m_in_l = vec![0.0_f32; 2048];
                let mut m_in_r = vec![0.0_f32; 2048];
                let mut m_proc = vec![0.0_f32; 2048];
                let mut b_l = vec![0.0_f32; 2048];
                let mut b_r = vec![0.0_f32; 2048];
                let mut bus_a_l = vec![0.0_f32; 2048];
                let mut bus_a_r = vec![0.0_f32; 2048];
                let mut bus_b_l = vec![0.0_f32; 2048];
                let mut bus_b_r = vec![0.0_f32; 2048];
                let mut bus_b_interleaved = vec![0.0_f32; 4096];
                let mut dyn_l: Vec<Vec<f32>> = (0..MAX_DYNAMIC_LINES).map(|_| vec![0.0_f32; 2048]).collect();
                let mut dyn_r: Vec<Vec<f32>> = (0..MAX_DYNAMIC_LINES).map(|_| vec![0.0_f32; 2048]).collect();

                if let Ok(_init_dst) = unsafe { ren_client.GetBuffer(ren_frames) } {
                    let _ = unsafe {
                        ren_client.ReleaseBuffer(ren_frames, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)
                    };
                }
                if unsafe { opened_bus_a.client.Start() }.is_err() {
                    return;
                }

                let mut callback_idx = 0_u32;
                while !sf.load(Ordering::Acquire) {
                    if let Ok(err) = err_rx.try_recv() {
                        if let Ok(mut g) = rt_fault_ref.lock() {
                            *g = Some(EngineFault {
                                code: err.code,
                                message: err.message,
                                recoverable: err.recoverable,
                            });
                        }
                        hub.engine_status.store(2, Ordering::Relaxed);
                        break;
                    }
                    if let Some(ev) = opened_bus_a.event.as_ref() {
                        if ev.wait(25) != 0 {
                            continue;
                        }
                    }

                    // Drain control commands lock-free
                    while let Ok(cmd) = rt_rx.try_recv() {
                        match cmd {
                            EngineRtCmd::Param(u) => rig.apply_update(u),
                            EngineRtCmd::Vocal(v) => vocal.set_params(
                                v.gate_threshold_db,
                                v.low_db,
                                v.mid_db,
                                v.high_db,
                                v.comp_threshold_db,
                                v.comp_ratio,
                                v.reverb_send,
                                v.bypass,
                            ),
                            EngineRtCmd::SwapIr(ir) => {
                                if let Some(old) = rig.swap_ir(ir) {
                                    let _ = gc_tx.send(old);
                                }
                            }
                            EngineRtCmd::SetRouting(id, r) => mixer.set_routing(id, r),
                            EngineRtCmd::SetBusGainMute { bus, gain_db, mute } => match bus {
                                BusId::BusA => {
                                    mixer.bus_a_gain_db = gain_db;
                                    mixer.bus_a_mute = mute;
                                }
                                BusId::BusB => {
                                    mixer.bus_b_gain_db = gain_db;
                                    mixer.bus_b_mute = mute;
                                }
                            },
                            EngineRtCmd::Backing(bc) => match bc {
                                BackingCmd::Load(p) => { let _ = backing.load_file(&p); }
                                BackingCmd::Play => backing.play(),
                                BackingCmd::Pause => backing.pause(),
                                BackingCmd::Seek(s) => backing.seek(s),
                                BackingCmd::SetLoop(a, b) => backing.set_loop(a, b),
                                BackingCmd::SetSpeed(sp) => backing.set_speed(sp),
                            },
                            EngineRtCmd::ToggleRecord(bus_opt) => {
                                if let Some(r) = recorder.take() {
                                    let _ = r.stop();
                                    hub.rec_active.store(0, Ordering::Relaxed);
                                } else {
                                    let _ = bus_opt.unwrap_or(rec_bus);
                                    let ts = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_secs())
                                        .unwrap_or(0);
                                    let path = rec_dir.join(format!("AmpliTerminal_{ts}.wav"));
                                    if let Ok(r) = WavRecorder::start(&path, sr) {
                                        recorder = Some(r);
                                        hub.rec_active.store(1, Ordering::Relaxed);
                                    }
                                }
                            }
                        }
                    }

                    let avail = if is_excl {
                        ren_frames as usize
                    } else {
                        let pad = unsafe { opened_bus_a.client.GetCurrentPadding().unwrap_or(0) };
                        let total = unsafe { opened_bus_a.client.GetBufferSize().unwrap_or(ren_frames) };
                        total.saturating_sub(pad) as usize
                    };
                    if avail == 0 {
                        continue;
                    }
                    let n = avail.min(2048);
                    let t0 = Instant::now();

                    // 1. Pull guitar input
                    let g_tel = if let Some(gc) = guitar_cons_opt.as_mut() {
                        gc.pull_resampled(&mut g_in_l[..n], &mut g_in_r[..n])
                    } else {
                        g_in_l[..n].fill(0.0);
                        ampli_dsp::asrc::AsrcTelemetry {
                            ppm: 0.0,
                            status: AsrcStatus::Master,
                            underruns: 0,
                            overruns: 0,
                        }
                    };
                    rig.process_block(&g_in_l[..n], &mut g_out_l[..n], &mut g_out_r[..n]);

                    // 2. Pull Mic + VocalStrip
                    let (mic_slice, m_tel) = if let Some(mc) = mic_cons_opt.as_mut() {
                        let tel = mc.pull_resampled(&mut m_in_l[..n], &mut m_in_r[..n]);
                        for i in 0..n {
                            let (vo, _) = vocal.process_sample(m_in_l[i]);
                            m_proc[i] = vo;
                        }
                        (Some(&m_proc[..n]), tel)
                    } else {
                        (
                            None,
                            ampli_dsp::asrc::AsrcTelemetry {
                                ppm: 0.0,
                                status: AsrcStatus::Locked,
                                underruns: 0,
                                overruns: 0,
                            },
                        )
                    };

                    // 3. Pull Backing Track & Dynamic Lines
                    backing.pull_audio(&mut b_l[..n], &mut b_r[..n]);
                    for (idx, cons_opt) in dyn_consumers.iter_mut().enumerate() {
                        if let Some(cons) = cons_opt.as_mut() {
                            cons.pull_resampled(&mut dyn_l[idx][..n], &mut dyn_r[idx][..n]);
                        } else {
                            dyn_l[idx][..n].fill(0.0);
                            dyn_r[idx][..n].fill(0.0);
                        }
                    }

                    // 4. Mix & Safety Limit
                    let inputs = MixerInputs {
                        guitar_l: &g_out_l[..n],
                        guitar_r: &g_out_r[..n],
                        mic: mic_slice,
                        backing_l: Some(&b_l[..n]),
                        backing_r: Some(&b_r[..n]),
                        dynamic_l: [
                            &dyn_l[0][..n],
                            &dyn_l[1][..n],
                            &dyn_l[2][..n],
                            &dyn_l[3][..n],
                        ],
                        dynamic_r: [
                            &dyn_r[0][..n],
                            &dyn_r[1][..n],
                            &dyn_r[2][..n],
                            &dyn_r[3][..n],
                        ],
                    };
                    let meters = mixer.mix_block(
                        &inputs,
                        (&mut bus_a_l[..n], &mut bus_a_r[..n]),
                        (&mut bus_b_l[..n], &mut bus_b_r[..n]),
                    );

                    // 5. Write Bus A render buffer
                    match unsafe { ren_client.GetBuffer(n as u32) } {
                        Ok(dst) => {
                            if let Some(nn) = std::ptr::NonNull::new(dst) {
                                unsafe {
                                    encode_stereo_to_wasapi(&bus_a_l[..n], &bus_a_r[..n], n, &opened_bus_a.format, nn)
                                };
                            }
                            let _ = unsafe { ren_client.ReleaseBuffer(n as u32, 0) };
                        }
                        Err(e) => {
                            if e.code() == AUDCLNT_E_DEVICE_INVALIDATED {
                                if let Ok(mut g) = rt_fault_ref.lock() {
                                    *g = Some(EngineFault {
                                        code: "AUDCLNT_E_DEVICE_INVALIDATED".to_string(),
                                        message: format!("Bus A render device invalidated: {e}"),
                                        recoverable: true,
                                    });
                                }
                                hub.engine_status.store(2, Ordering::Relaxed);
                                break;
                            }
                        }
                    }

                    // 6. Forward Bus B & WAV Recorder
                    if let Some(bp) = bus_b_prod_opt.as_mut() {
                        for i in 0..n {
                            bus_b_interleaved[i * 2] = bus_b_l[i];
                            bus_b_interleaved[i * 2 + 1] = bus_b_r[i];
                        }
                        bp.push_interleaved_stereo(&bus_b_interleaved[..n * 2]);
                    }
                    if let Some(rec) = recorder.as_mut() {
                        match rec_bus {
                            BusId::BusA => rec.push_audio(&bus_a_l[..n], &bus_a_r[..n]),
                            BusId::BusB => rec.push_audio(&bus_b_l[..n], &bus_b_r[..n]),
                        }
                        hub.rec_elapsed_bits.store(rec.elapsed_sec(sr).to_bits(), Ordering::Relaxed);
                    }

                    // 7. Update atomic telemetry lock-free
                    let dsp_us = t0.elapsed().as_micros() as f32;
                    let budget_us = (n as f32 / sr as f32) * 1_000_000.0;
                    hub.cpu_dsp_bits.store(((dsp_us / budget_us.max(1.0)) * 100.0).to_bits(), Ordering::Relaxed);
                    hub.xrun_count.store(g_tel.underruns + m_tel.underruns, Ordering::Relaxed);

                    callback_idx = callback_idx.wrapping_add(1);
                    if callback_idx % 8 == 0 {
                        let tr = rig.tuner_reading();
                        hub.tuner_freq_bits.store(tr.freq_hz.to_bits(), Ordering::Relaxed);
                        hub.tuner_cents_bits.store(tr.cents.to_bits(), Ordering::Relaxed);
                        hub.tuner_midi.store(tr.midi_note as i32, Ordering::Relaxed);
                        hub.tuner_locked.store(if tr.locked { 1 } else { 0 }, Ordering::Relaxed);
                    }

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
                        meters.mic.peak_l_db,
                        meters.mic.peak_r_db,
                        meters.mic.rms_l_db,
                        m_tel.ppm,
                        asrc_status_to_flags(m_tel.status, meters.mic.clipped),
                    );
                    hub.write_meter_slot(
                        2,
                        3,
                        meters.backing.peak_l_db,
                        meters.backing.peak_r_db,
                        meters.backing.rms_l_db,
                        0.0,
                        if meters.backing.clipped { METER_FLAG_CLIPPED } else { 0 },
                    );
                    hub.write_meter_slot(
                        3,
                        4,
                        meters.bus_a.peak_l_db,
                        meters.bus_a.peak_r_db,
                        meters.bus_a.rms_l_db,
                        0.0,
                        METER_FLAG_MASTER_CLOCK | if meters.bus_a.clipped { METER_FLAG_CLIPPED } else { 0 },
                    );
                    hub.write_meter_slot(
                        4,
                        5,
                        meters.bus_b.peak_l_db,
                        meters.bus_b.peak_r_db,
                        meters.bus_b.rms_l_db,
                        0.0,
                        if meters.bus_b.clipped { METER_FLAG_CLIPPED } else { 0 },
                    );
                    hub.meter_count.store(5, Ordering::Relaxed);
                }

                if let Some(r) = recorder.take() {
                    let _ = r.stop();
                }
                let _ = unsafe { opened_bus_a.client.Stop() };
                let _ = (METER_FLAG_PAUSED_EXCL, METER_FLAG_PAUSED_FEEDBACK);
            })
            .map_err(|e| format!("spawn master dsp failed: {e}"))?;

        self.worker = Some(RunningWorker {
            stop_flag,
            rt_tx,
            master_join: Some(master_join),
            aux_joins,
            gc_join,
        });

        let _ = save_config(&self.config_path, &self.config);
        Ok(self.state())
    }

    fn stop(&mut self) -> Result<EngineStateSnapshot, String> {
        if let Some(w) = self.worker.take() {
            w.shutdown();
        }
        if let Ok(mut g) = self.runtime_fault.lock() {
            *g = None;
        }
        self.status = EngineStatus::Idle;
        self.buffer_frames = 0;
        self.estimated_rtl_ms = 0.0;
        self.recording_active = false;
        self.hub.rec_active.store(0, Ordering::Relaxed);
        self.sync_hub_idle();
        Ok(self.state())
    }

    fn apply_config(&mut self, mut cfg: AudioConfig) -> Result<EngineStateSnapshot, String> {
        if cfg.recording_dir.trim().is_empty() {
            cfg.recording_dir = self.config.recording_dir.clone();
        }
        self.config = cfg;
        save_config(&self.config_path, &self.config)?;
        if self.status == EngineStatus::Running {
            self.start()
        } else {
            self.sync_hub_idle();
            Ok(self.state())
        }
    }

    fn send_param(&mut self, upd: ParamUpdate) -> Result<(), String> {
        match &upd {
            ParamUpdate::ApplyRigParams(b) => self.cached_rig_params = (**b).clone(),
            ParamUpdate::SetAmpModel(m) => self.cached_rig_params.amp_model = *m,
            ParamUpdate::SetOversampling(os) => self.cached_rig_params.amp_oversampling = *os,
            _ => {}
        }
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::Param(upd)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn set_vocal_params(&mut self, params: VocalParams) -> Result<(), String> {
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::Vocal(params)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn load_ir(&mut self, ir: PreparedIr) -> Result<(), String> {
        self.cached_rig_params.cab_ir_id = ir.id.clone();
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::SwapIr(ir)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn add_line(&mut self, kind: DynamicLineKind, device_id: String) -> Result<u32, String> {
        if self.dynamic_strips.len() >= MAX_DYNAMIC_LINES {
            return Err("Maximum 4 dynamic lines reached".to_string());
        }
        if kind == DynamicLineKind::SystemLoopback
            && (self.config.bus_a_device_id.as_deref() == Some(device_id.as_str())
                || self.config.bus_b_device_id.as_deref() == Some(device_id.as_str()))
        {
            return Err("Cannot loopback active Bus A or Bus B device (feedback guard)".into());
        }
        let id = self.next_dyn_id;
        self.next_dyn_id += 1;
        let label = format!("Line {id}");
        self.config.dynamic_lines.push(SavedDynamicLine {
            kind,
            device_id: device_id.clone(),
            label: label.clone(),
        });
        self.dynamic_strips.push(MixerStripDto {
            id,
            kind,
            device_id,
            label,
            routing: StripRouting::default(),
            paused_exclusive: false,
            paused_feedback: false,
        });
        let _ = save_config(&self.config_path, &self.config);
        if self.status == EngineStatus::Running {
            let _ = self.start();
        }
        Ok(id)
    }

    fn remove_line(&mut self, line_id: u32) -> Result<(), String> {
        self.dynamic_strips.retain(|s| s.id != line_id);
        self.config.dynamic_lines = self
            .dynamic_strips
            .iter()
            .map(|s| SavedDynamicLine {
                kind: s.kind,
                device_id: s.device_id.clone(),
                label: s.label.clone(),
            })
            .collect();
        let _ = save_config(&self.config_path, &self.config);
        if self.status == EngineStatus::Running {
            let _ = self.start();
        }
        Ok(())
    }

    fn set_strip_routing(&mut self, id: StripId, routing: StripRouting) -> Result<(), String> {
        match id {
            StripId::Guitar => self.guitar_routing = routing,
            StripId::Mic => self.mic_routing = routing,
            StripId::Backing => self.backing_routing = routing,
            StripId::Dynamic(did) => {
                if let Some(s) = self.dynamic_strips.iter_mut().find(|d| d.id == did) {
                    s.routing = routing;
                }
            }
        }
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::SetRouting(id, routing)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn set_bus_master(&mut self, bus: BusId, gain_db: f32, mute: bool) -> Result<(), String> {
        if let Some(w) = &self.worker {
            w.rt_tx
                .send(EngineRtCmd::SetBusGainMute { bus, gain_db, mute })
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn backing_cmd(&mut self, cmd: BackingCmd) -> Result<BackingState, String> {
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::Backing(cmd)).map_err(|e| e.to_string())?;
        }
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

    fn toggle_record(&mut self, bus: Option<BusId>) -> Result<bool, String> {
        self.recording_active = !self.recording_active;
        if let Some(w) = &self.worker {
            w.rt_tx.send(EngineRtCmd::ToggleRecord(bus)).map_err(|e| e.to_string())?;
        }
        Ok(self.recording_active)
    }

    fn reset_counters(&mut self) {
        self.hub.xrun_count.store(0, Ordering::Relaxed);
    }

    fn dismiss_direct_monitor_hint(&mut self) {
        self.config.direct_monitor_hint_dismissed = true;
        let _ = save_config(&self.config_path, &self.config);
    }

    fn telemetry_hub(&self) -> Arc<AtomicTelemetryHub> {
        Arc::clone(&self.hub)
    }
}
