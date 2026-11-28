export type AudioMode = "MultiAppShared" | "WasapiExclusive";
export type SafetyRing = "Tight" | "Safe";
export type EngineStatus = "Idle" | "Running" | "Fault";
export type BusId = "BusA" | "BusB";
export type AmpModel = "Clean" | "Crunch" | "HighGain";
export type OversamplingFactor = "X1" | "X2" | "X4";
export type DynamicLineKind = "HardwareCapture" | "SystemLoopback";

export type ModuleId =
  | "NoiseGate"
  | "Compressor"
  | "Overdrive"
  | "Distortion"
  | "AmpHead"
  | "CabIr"
  | "Chorus"
  | "Delay"
  | "Reverb"
  | "VocalStrip";

export type ParamTarget =
  | "InputGainDb"
  | "InputBrightEq"
  | "InputPhaseInvert"
  | "GateThresholdDb"
  | "GateAttackMs"
  | "GateHoldMs"
  | "GateReleaseMs"
  | "CompThresholdDb"
  | "CompRatio"
  | "CompAttackMs"
  | "CompReleaseMs"
  | "CompMakeupDb"
  | "OdDrive"
  | "OdTone"
  | "OdLevel"
  | "DistGain"
  | "DistTone"
  | "DistLevel"
  | "AmpGain"
  | "AmpBass"
  | "AmpMid"
  | "AmpTreble"
  | "AmpPresence"
  | "AmpMaster"
  | "CabLoCutHz"
  | "CabHiCutHz"
  | "ChorusRateHz"
  | "ChorusDepth"
  | "ChorusMix"
  | "DelayTimeMs"
  | "DelayFeedback"
  | "DelayToneHz"
  | "DelayMix"
  | "ReverbSize"
  | "ReverbDamping"
  | "ReverbMix";

export interface StripRouting {
  gain_db: number;
  pan: number;
  mute: boolean;
  solo: boolean;
  send_bus_a: boolean;
  send_bus_b: boolean;
}

export interface MixerStripDto {
  id: number;
  kind: DynamicLineKind;
  device_id: string;
  label: string;
  routing: StripRouting;
  paused_exclusive: boolean;
  paused_feedback: boolean;
}

export interface EngineFault {
  code: string;
  message: string;
  recoverable: boolean;
}

export interface EngineStateSnapshot {
  status: EngineStatus;
  fault: EngineFault | null;
  mode: AudioMode;
  safety_ring: SafetyRing;
  master_clock_label: string;
  sample_rate: number;
  buffer_frames: number;
  estimated_rtl_ms: number;
  bus_a_device_id: string | null;
  bus_b_device_id: string | null;
  bus_b_active: boolean;
  guitar_device_id: string | null;
  mic_device_id: string | null;
  guitar_routing: StripRouting;
  mic_routing: StripRouting;
  backing_routing: StripRouting;
  mixer_strips: MixerStripDto[];
  recording_active: boolean;
  direct_monitor_hint_dismissed: boolean;
}

export interface DeviceInfo {
  id: string;
  name: string;
  is_render: boolean;
  is_line_in: boolean;
  is_virtual_bus: boolean;
  mix_sample_rate: number;
  mix_channels: number;
  excl_min_ms: number;
  shared_default_frames: number;
  shared_min_frames: number;
  shared_raw_min_frames: number | null;
}

export interface DeviceCatalog {
  render: DeviceInfo[];
  capture: DeviceInfo[];
}

export interface AudioConfig {
  mode: AudioMode;
  safety_ring: SafetyRing;
  bus_a_device_id: string | null;
  bus_b_device_id: string | null;
  guitar_device_id: string | null;
  mic_device_id: string | null;
  dynamic_lines: Array<{ kind: DynamicLineKind; device_id: string; label: string }>;
  recording_dir: string;
  recording_bus: BusId;
  direct_monitor_hint_dismissed: boolean;
}

export interface RigParams {
  input_gain_db: number;
  input_bright_eq: boolean;
  input_phase_invert: boolean;
  gate_bypass: boolean;
  gate_threshold_db: number;
  gate_attack_ms: number;
  gate_hold_ms: number;
  gate_release_ms: number;
  comp_bypass: boolean;
  comp_threshold_db: number;
  comp_ratio: number;
  comp_attack_ms: number;
  comp_release_ms: number;
  comp_makeup_db: number;
  od_bypass: boolean;
  od_drive: number;
  od_tone: number;
  od_level: number;
  dist_bypass: boolean;
  dist_gain: number;
  dist_tone: number;
  dist_level: number;
  amp_bypass: boolean;
  amp_model: AmpModel;
  amp_oversampling: OversamplingFactor;
  amp_gain: number;
  amp_bass: number;
  amp_mid: number;
  amp_treble: number;
  amp_presence: number;
  amp_master: number;
  cab_bypass: boolean;
  cab_ir_id: string;
  cab_lo_cut_hz: number;
  cab_hi_cut_hz: number;
  chorus_bypass: boolean;
  chorus_rate_hz: number;
  chorus_depth: number;
  chorus_mix: number;
  delay_bypass: boolean;
  delay_time_ms: number;
  delay_feedback: number;
  delay_tone_hz: number;
  delay_mix: number;
  reverb_bypass: boolean;
  reverb_size: number;
  reverb_damping: number;
  reverb_mix: number;
}

export interface VocalParams {
  bypass: boolean;
  gate_threshold_db: number;
  low_db: number;
  mid_db: number;
  high_db: number;
  comp_threshold_db: number;
  comp_ratio: number;
  reverb_send: number;
}

export interface RigPreset {
  id: string;
  name: string;
  factory: boolean;
  rig: RigParams;
}

export interface BackingStateDto {
  loaded_path: string | null;
  playing: boolean;
  position_sec: number;
  duration_sec: number;
  loop_a_sec: number | null;
  loop_b_sec: number | null;
  speed: number;
}

export type StripId = "Guitar" | "Mic" | "Backing" | { Dynamic: number };
