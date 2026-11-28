use std::path::PathBuf;

use ampli_dsp::params::{AmpModel, OversamplingFactor, RigParams};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigPreset {
    pub id: String,
    pub name: String,
    pub factory: bool,
    pub rig: RigParams,
}

pub fn factory_presets() -> Vec<RigPreset> {
    let clean = RigPreset {
        id: "factory-1-clean".into(),
        name: "Clean Sparkle".into(),
        factory: true,
        rig: RigParams {
            amp_model: AmpModel::Clean,
            amp_oversampling: OversamplingFactor::X2,
            amp_gain: 0.32,
            amp_bass: 0.54,
            amp_mid: 0.48,
            amp_treble: 0.64,
            amp_presence: 0.56,
            amp_master: 0.72,
            comp_bypass: false,
            od_bypass: true,
            dist_bypass: true,
            chorus_bypass: false,
            delay_bypass: true,
            reverb_bypass: false,
            reverb_mix: 0.24,
            cab_ir_id: "1x12-open-clean".into(),
            ..RigParams::default()
        },
    };

    let edge = RigPreset {
        id: "factory-2-edge".into(),
        name: "Edge of Breakup".into(),
        factory: true,
        rig: RigParams {
            amp_model: AmpModel::Clean,
            amp_oversampling: OversamplingFactor::X2,
            amp_gain: 0.58,
            amp_mid: 0.58,
            od_bypass: false,
            od_drive: 0.35,
            od_tone: 0.55,
            od_level: 0.65,
            reverb_bypass: false,
            reverb_mix: 0.20,
            cab_ir_id: "1x12-open-clean".into(),
            ..RigParams::default()
        },
    };

    let crunch = RigPreset {
        id: "factory-3-crunch".into(),
        name: "Classic Crunch".into(),
        factory: true,
        rig: RigParams {
            amp_model: AmpModel::Crunch,
            amp_oversampling: OversamplingFactor::X2,
            amp_gain: 0.62,
            amp_mid: 0.60,
            od_bypass: false,
            od_drive: 0.42,
            cab_ir_id: "4x12-vintage-british".into(),
            ..RigParams::default()
        },
    };

    let high_gain = RigPreset {
        id: "factory-4-highgain".into(),
        name: "Modern High-Gain".into(),
        factory: true,
        rig: RigParams {
            amp_model: AmpModel::HighGain,
            amp_oversampling: OversamplingFactor::X4,
            amp_gain: 0.78,
            amp_bass: 0.48,
            amp_mid: 0.52,
            amp_treble: 0.64,
            amp_presence: 0.60,
            amp_master: 0.62,
            gate_bypass: false,
            gate_threshold_db: -46.0,
            od_bypass: false,
            od_drive: 0.18,
            od_tone: 0.65,
            od_level: 0.80,
            cab_ir_id: "4x12-modern-tight".into(),
            reverb_bypass: true,
            ..RigParams::default()
        },
    };

    let ambient = RigPreset {
        id: "factory-5-ambient".into(),
        name: "Ambient Lead".into(),
        factory: true,
        rig: RigParams {
            amp_model: AmpModel::Crunch,
            amp_oversampling: OversamplingFactor::X4,
            amp_gain: 0.68,
            comp_bypass: false,
            chorus_bypass: false,
            delay_bypass: false,
            delay_time_ms: 420.0,
            delay_feedback: 0.44,
            delay_mix: 0.30,
            reverb_bypass: false,
            reverb_size: 0.68,
            reverb_mix: 0.32,
            cab_ir_id: "4x12-vintage-british".into(),
            ..RigParams::default()
        },
    };

    vec![clean, edge, crunch, high_gain, ambient]
}

pub struct PresetStore {
    dir: PathBuf,
}

impl PresetStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn default_dir() -> PathBuf {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(base).join("AmpliTerminal").join("presets")
    }

    pub fn list(&self) -> Result<Vec<RigPreset>, String> {
        let mut out = factory_presets();
        if self.dir.exists() {
            let entries = std::fs::read_dir(&self.dir).map_err(|e| e.to_string())?;
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Ok(raw) = std::fs::read_to_string(&p) {
                        if let Ok(mut preset) = serde_json::from_str::<RigPreset>(&raw) {
                            preset.factory = false;
                            out.push(preset);
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn save(&self, preset: &RigPreset) -> Result<(), String> {
        if preset.factory {
            return Err("Factory presets cannot be overwritten".into());
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let safe_id: String = preset
            .id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let path = self.dir.join(format!("{safe_id}.json"));
        let json = serde_json::to_string_pretty(preset).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        if factory_presets().iter().any(|p| p.id == id) {
            return Err("Factory presets cannot be deleted".into());
        }
        let path = self.dir.join(format!("{id}.json"));
        if path.exists() {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
