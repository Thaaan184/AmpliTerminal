use std::path::Path;

use ampli_dsp::mixer::DynamicLineKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioMode {
    MultiAppShared,
    WasapiExclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SafetyRing {
    Tight,
    Safe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BusId {
    BusA,
    BusB,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedDynamicLine {
    pub kind: DynamicLineKind,
    pub device_id: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub mode: AudioMode,
    pub safety_ring: SafetyRing,
    pub bus_a_device_id: Option<String>,
    pub bus_b_device_id: Option<String>,
    pub guitar_device_id: Option<String>,
    pub mic_device_id: Option<String>,
    pub dynamic_lines: Vec<SavedDynamicLine>,
    pub recording_dir: String,
    pub recording_bus: BusId,
    pub direct_monitor_hint_dismissed: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        let music_dir = std::env::var("USERPROFILE")
            .map(|p| format!("{p}\\Music\\AmpliTerminal\\Recordings"))
            .unwrap_or_else(|_| "Recordings".to_string());
        Self {
            mode: AudioMode::WasapiExclusive,
            safety_ring: SafetyRing::Tight,
            bus_a_device_id: None,
            bus_b_device_id: None,
            guitar_device_id: None,
            mic_device_id: None,
            dynamic_lines: Vec::new(),
            recording_dir: music_dir,
            recording_bus: BusId::BusA,
            direct_monitor_hint_dismissed: false,
        }
    }
}

pub fn default_config_path() -> std::path::PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(base).join("AmpliTerminal").join("config.json")
}

pub fn load_config(path: &Path) -> Option<AudioConfig> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_config(path: &Path, cfg: &AudioConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("serialize config failed: {e}"))?;
    std::fs::write(path, json).map_err(|e| format!("write config failed: {e}"))
}
