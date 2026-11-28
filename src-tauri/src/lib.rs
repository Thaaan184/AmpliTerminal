pub mod commands;
pub mod presets;

use std::sync::Mutex;

use ampli_audio::config::default_config_path;
use ampli_audio::engine::{AudioEngine, HybridWasapiEngine};
use ampli_audio::mock::MockAudioBackend;

use crate::commands::AppState;
use crate::presets::PresetStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let use_mock = std::env::args().any(|a| a == "--mock");
    let engine: Box<dyn AudioEngine> = if use_mock {
        Box::new(MockAudioBackend::new())
    } else {
        Box::new(HybridWasapiEngine::new(default_config_path()))
    };
    let hub = engine.telemetry_hub();
    let state = AppState {
        engine: Mutex::new(engine),
        presets: PresetStore::new(PresetStore::default_dir()),
        hub,
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::list_audio_devices,
            commands::get_engine_state,
            commands::start_engine,
            commands::stop_engine,
            commands::set_audio_config,
            commands::set_param,
            commands::set_bool_param,
            commands::toggle_bypass,
            commands::set_amp_model,
            commands::set_oversampling,
            commands::set_vocal_params,
            commands::load_cab_ir,
            commands::mixer_add_line,
            commands::mixer_remove_line,
            commands::mixer_set_channel,
            commands::mixer_set_bus_master,
            commands::backing_load,
            commands::backing_transport,
            commands::backing_set_loop,
            commands::backing_set_speed,
            commands::recorder_toggle,
            commands::preset_list,
            commands::preset_load,
            commands::preset_save,
            commands::preset_delete,
            commands::reset_clip_xrun_counters,
            commands::dismiss_direct_monitor_hint,
            commands::subscribe_telemetry,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AmpliTerminal");
}
