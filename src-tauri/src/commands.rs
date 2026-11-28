use std::path::PathBuf;
use std::sync::Mutex;

use ampli_audio::backing::BackingState;
use ampli_audio::config::{AudioConfig, BusId};
use ampli_audio::devices::{enumerate_audio_devices, DeviceCatalog};
use ampli_audio::engine::{AudioEngine, BackingCmd, EngineStateSnapshot};
use ampli_audio::telemetry::{encode_telemetry_packet, AtomicTelemetryHub};
use ampli_dsp::cab_ir::{builtin_factory_irs, PreparedIr};
use ampli_dsp::mixer::{DynamicLineKind, StripId, StripRouting};
use ampli_dsp::params::{AmpModel, ModuleId, OversamplingFactor, ParamTarget, ParamUpdate, VocalParams};
use serde::{Deserialize, Serialize};
use tauri::ipc::{Channel, Response};
use tauri::State;

use crate::presets::{PresetStore, RigPreset};

pub struct AppState {
    pub engine: Mutex<Box<dyn AudioEngine>>,
    pub presets: PresetStore,
    pub hub: std::sync::Arc<AtomicTelemetryHub>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum IrSourceDto {
    BuiltIn(String),
    CustomWav(String),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", content = "arg")]
pub enum BackingTransportDto {
    Play,
    Pause,
    Seek(f32),
}

#[derive(Debug, Clone, Serialize)]
pub struct BackingStateDto {
    pub loaded_path: Option<String>,
    pub playing: bool,
    pub position_sec: f32,
    pub duration_sec: f32,
    pub loop_a_sec: Option<f32>,
    pub loop_b_sec: Option<f32>,
    pub speed: f32,
}

impl From<BackingState> for BackingStateDto {
    fn from(s: BackingState) -> Self {
        Self {
            loaded_path: s.loaded_path,
            playing: s.playing,
            position_sec: s.position_sec,
            duration_sec: s.duration_sec,
            loop_a_sec: s.loop_a_sec,
            loop_b_sec: s.loop_b_sec,
            speed: s.speed,
        }
    }
}

#[tauri::command]
pub fn list_audio_devices() -> Result<DeviceCatalog, String> {
    enumerate_audio_devices()
}

#[tauri::command]
pub fn get_engine_state(state: State<'_, AppState>) -> Result<EngineStateSnapshot, String> {
    let eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    Ok(eng.state())
}

#[tauri::command]
pub fn start_engine(state: State<'_, AppState>) -> Result<EngineStateSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.start()
}

#[tauri::command]
pub fn stop_engine(state: State<'_, AppState>) -> Result<EngineStateSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.stop()
}

#[tauri::command]
pub fn set_audio_config(
    state: State<'_, AppState>,
    config: AudioConfig,
) -> Result<EngineStateSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.apply_config(config)
}

#[tauri::command]
pub fn set_param(
    state: State<'_, AppState>,
    target: ParamTarget,
    value: f32,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::SetParam(target, value))
}

#[tauri::command]
pub fn set_bool_param(
    state: State<'_, AppState>,
    target: ParamTarget,
    value: bool,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::SetBoolParam(target, value))
}

#[tauri::command]
pub fn toggle_bypass(
    state: State<'_, AppState>,
    module: ModuleId,
    bypassed: bool,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::SetBypass(module, bypassed))
}

#[tauri::command]
pub fn set_amp_model(state: State<'_, AppState>, model: AmpModel) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::SetAmpModel(model))
}

#[tauri::command]
pub fn set_oversampling(
    state: State<'_, AppState>,
    factor: OversamplingFactor,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::SetOversampling(factor))
}

#[tauri::command]
pub fn set_vocal_params(state: State<'_, AppState>, params: VocalParams) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.set_vocal_params(params)
}

#[tauri::command]
pub fn load_cab_ir(state: State<'_, AppState>, source: IrSourceDto) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    let sr = eng.state().sample_rate.max(44_100);
    let ir = match source {
        IrSourceDto::BuiltIn(id) => {
            let built = builtin_factory_irs(sr);
            built
                .into_iter()
                .find(|i| i.id == id)
                .ok_or_else(|| format!("Unknown built-in IR: {id}"))?
        }
        IrSourceDto::CustomWav(path) => load_wav_ir(&path, sr)?,
    };
    eng.load_ir(ir)
}

fn load_wav_ir(path: &str, target_sr: u32) -> Result<PreparedIr, String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| format!("open IR wav failed: {e}"))?;
    let spec = reader.spec();
    let ch = spec.channels.max(1) as usize;
    let raw: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .filter_map(Result::ok)
            .step_by(ch)
            .collect(),
        hound::SampleFormat::Int => {
            let max_v = ((1_i64 << (spec.bits_per_sample.saturating_sub(1))) - 1).max(1) as f32;
            reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .step_by(ch)
                .map(|s| s as f32 / max_v)
                .collect()
        }
    };
    let name = PathBuf::from(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Custom IR")
        .to_string();
    Ok(PreparedIr::with_meta(path, &name, &raw, spec.sample_rate, target_sr, true))
}

#[tauri::command]
pub fn mixer_add_line(
    state: State<'_, AppState>,
    kind: DynamicLineKind,
    device_id: String,
) -> Result<u32, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.add_line(kind, device_id)
}

#[tauri::command]
pub fn mixer_remove_line(state: State<'_, AppState>, line_id: u32) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.remove_line(line_id)
}

#[tauri::command]
pub fn mixer_set_channel(
    state: State<'_, AppState>,
    strip: StripId,
    routing: StripRouting,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.set_strip_routing(strip, routing)
}

#[tauri::command]
pub fn mixer_set_bus_master(
    state: State<'_, AppState>,
    bus: BusId,
    gain_db: f32,
    mute: bool,
) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.set_bus_master(bus, gain_db, mute)
}

#[tauri::command]
pub fn backing_load(state: State<'_, AppState>, path: String) -> Result<BackingStateDto, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.backing_cmd(BackingCmd::Load(PathBuf::from(path))).map(Into::into)
}

#[tauri::command]
pub fn backing_transport(
    state: State<'_, AppState>,
    cmd: BackingTransportDto,
) -> Result<BackingStateDto, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    let c = match cmd {
        BackingTransportDto::Play => BackingCmd::Play,
        BackingTransportDto::Pause => BackingCmd::Pause,
        BackingTransportDto::Seek(s) => BackingCmd::Seek(s),
    };
    eng.backing_cmd(c).map(Into::into)
}

#[tauri::command]
pub fn backing_set_loop(
    state: State<'_, AppState>,
    a_sec: Option<f32>,
    b_sec: Option<f32>,
) -> Result<BackingStateDto, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.backing_cmd(BackingCmd::SetLoop(a_sec, b_sec)).map(Into::into)
}

#[tauri::command]
pub fn backing_set_speed(state: State<'_, AppState>, rate: f32) -> Result<BackingStateDto, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.backing_cmd(BackingCmd::SetSpeed(rate)).map(Into::into)
}

#[tauri::command]
pub fn recorder_toggle(state: State<'_, AppState>, bus: Option<BusId>) -> Result<bool, String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.toggle_record(bus)
}

#[tauri::command]
pub fn preset_list(state: State<'_, AppState>) -> Result<Vec<RigPreset>, String> {
    state.presets.list()
}

#[tauri::command]
pub fn preset_load(state: State<'_, AppState>, id: String) -> Result<RigPreset, String> {
    let list = state.presets.list()?;
    let preset = list
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("Preset not found: {id}"))?;
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.send_param(ParamUpdate::ApplyRigParams(Box::new(preset.rig.clone())))?;
    Ok(preset)
}

#[tauri::command]
pub fn preset_save(state: State<'_, AppState>, preset: RigPreset) -> Result<(), String> {
    state.presets.save(&preset)
}

#[tauri::command]
pub fn preset_delete(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.presets.delete(&id)
}

#[tauri::command]
pub fn reset_clip_xrun_counters(state: State<'_, AppState>) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.reset_counters();
    Ok(())
}

#[tauri::command]
pub fn dismiss_direct_monitor_hint(state: State<'_, AppState>) -> Result<(), String> {
    let mut eng = state.engine.lock().map_err(|_| "engine lock poisoned".to_string())?;
    eng.dismiss_direct_monitor_hint();
    Ok(())
}

#[tauri::command]
pub async fn subscribe_telemetry(
    state: State<'_, AppState>,
    on_telemetry: Channel<Response>,
) -> Result<(), String> {
    let hub = std::sync::Arc::clone(&state.hub);
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(16));
        let mut buf = Vec::with_capacity(512);
        loop {
            interval.tick().await;
            let pkt = hub.snapshot();
            encode_telemetry_packet(&pkt, &mut buf);
            if on_telemetry.send(Response::new(buf.clone())).is_err() {
                break;
            }
        }
    });
    Ok(())
}
