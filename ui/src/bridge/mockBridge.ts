import type { AudioBridge } from "./audioBridge";
import {
  METER_FLAG_ASRC_LOCKED,
  METER_FLAG_MASTER_CLOCK,
  TELEMETRY_HEADER_BYTES,
  TELEMETRY_MAGIC,
  TELEMETRY_METER_BYTES,
  TELEMETRY_TUNER_BYTES,
} from "./telemetryDecoder";
import type {
  AudioConfig,
  BackingStateDto,
  DeviceCatalog,
  DynamicLineKind,
  EngineStateSnapshot,
  RigParams,
  RigPreset,
  StripId,
  StripRouting,
} from "./types";

const DEFAULT_RIG: RigParams = {
  input_gain_db: 0,
  input_bright_eq: true,
  input_phase_invert: false,
  gate_bypass: false,
  gate_threshold_db: -55,
  gate_attack_ms: 1.5,
  gate_hold_ms: 45,
  gate_release_ms: 120,
  comp_bypass: true,
  comp_threshold_db: -18,
  comp_ratio: 3,
  comp_attack_ms: 8,
  comp_release_ms: 90,
  comp_makeup_db: 2,
  od_bypass: true,
  od_drive: 0.45,
  od_tone: 0.55,
  od_level: 0.65,
  dist_bypass: true,
  dist_gain: 0.6,
  dist_tone: 0.5,
  dist_level: 0.55,
  amp_bypass: false,
  amp_model: "Crunch",
  amp_oversampling: "X2",
  amp_gain: 0.48,
  amp_bass: 0.52,
  amp_mid: 0.56,
  amp_treble: 0.58,
  amp_presence: 0.5,
  amp_master: 0.65,
  cab_bypass: false,
  cab_ir_id: "4x12-vintage-british",
  cab_lo_cut_hz: 75,
  cab_hi_cut_hz: 8500,
  chorus_bypass: true,
  chorus_rate_hz: 1.1,
  chorus_depth: 0.35,
  chorus_mix: 0.3,
  delay_bypass: true,
  delay_time_ms: 360,
  delay_feedback: 0.32,
  delay_tone_hz: 4500,
  delay_mix: 0.24,
  reverb_bypass: false,
  reverb_size: 0.42,
  reverb_damping: 0.45,
  reverb_mix: 0.18,
};

export class MockBrowserBridge implements AudioBridge {
  private state: EngineStateSnapshot = {
    status: "Idle",
    fault: null,
    mode: "WasapiExclusive",
    safety_ring: "Tight",
    master_clock_label: "--",
    sample_rate: 48000,
    buffer_frames: 0,
    estimated_rtl_ms: 0,
    bus_a_device_id: "mock-realtek-spk",
    bus_b_device_id: "mock-vm-vaio",
    bus_b_active: false,
    guitar_device_id: "mock-realtek-linein",
    mic_device_id: "mock-usb-mic",
    guitar_routing: { gain_db: 0, pan: 0, mute: false, solo: false, send_bus_a: true, send_bus_b: true },
    mic_routing: { gain_db: 0, pan: 0, mute: false, solo: false, send_bus_a: false, send_bus_b: true },
    backing_routing: { gain_db: -3, pan: 0, mute: false, solo: false, send_bus_a: true, send_bus_b: true },
    mixer_strips: [],
    recording_active: false,
    direct_monitor_hint_dismissed: false,
  };

  private presets: RigPreset[] = [
    { id: "factory-1-clean", name: "Clean Sparkle", factory: true, rig: { ...DEFAULT_RIG, amp_model: "Clean", amp_gain: 0.32, cab_ir_id: "1x12-open-clean" } },
    { id: "factory-2-edge", name: "Edge of Breakup", factory: true, rig: { ...DEFAULT_RIG, amp_model: "Clean", amp_gain: 0.58, od_bypass: false } },
    { id: "factory-3-crunch", name: "Classic Crunch", factory: true, rig: { ...DEFAULT_RIG, amp_model: "Crunch", amp_gain: 0.62, od_bypass: false } },
    { id: "factory-4-highgain", name: "Modern High-Gain", factory: true, rig: { ...DEFAULT_RIG, amp_model: "HighGain", amp_oversampling: "X4", amp_gain: 0.78, od_bypass: false, cab_ir_id: "4x12-modern-tight" } },
    { id: "factory-5-ambient", name: "Ambient Lead", factory: true, rig: { ...DEFAULT_RIG, amp_model: "Crunch", amp_oversampling: "X4", delay_bypass: false, chorus_bypass: false } },
  ];

  private seq = 0;
  private nextDynId = 1;
  private timer: number | null = null;
  private recStartMs = 0;
  private backingState: BackingStateDto = {
    loaded_path: null,
    playing: false,
    position_sec: 0,
    duration_sec: 185,
    loop_a_sec: null,
    loop_b_sec: null,
    speed: 1,
  };

  async listAudioDevices(): Promise<DeviceCatalog> {
    return {
      render: [
        { id: "mock-realtek-spk", name: "Speakers (Realtek(R) Audio)", is_render: true, is_line_in: false, is_virtual_bus: false, mix_sample_rate: 48000, mix_channels: 2, excl_min_ms: 3.0, shared_default_frames: 480, shared_min_frames: 480, shared_raw_min_frames: 480 },
        { id: "mock-vm-vaio", name: "Voicemeeter Input (VB-Audio Voicemeeter VAIO)", is_render: true, is_line_in: false, is_virtual_bus: true, mix_sample_rate: 48000, mix_channels: 2, excl_min_ms: 2.0, shared_default_frames: 480, shared_min_frames: 128, shared_raw_min_frames: 96 },
        { id: "mock-vm-aux", name: "Voicemeeter AUX Input (VB-Audio Voicemeeter VAIO)", is_render: true, is_line_in: false, is_virtual_bus: true, mix_sample_rate: 48000, mix_channels: 2, excl_min_ms: 2.0, shared_default_frames: 480, shared_min_frames: 128, shared_raw_min_frames: 96 },
      ],
      capture: [
        { id: "mock-realtek-linein", name: "Line In (Realtek(R) Audio)", is_render: false, is_line_in: true, is_virtual_bus: false, mix_sample_rate: 48000, mix_channels: 2, excl_min_ms: 3.0, shared_default_frames: 480, shared_min_frames: 480, shared_raw_min_frames: 480 },
        { id: "mock-usb-mic", name: "Microphone (USB PnP Audio Device)", is_render: false, is_line_in: false, is_virtual_bus: false, mix_sample_rate: 48000, mix_channels: 1, excl_min_ms: 3.0, shared_default_frames: 480, shared_min_frames: 480, shared_raw_min_frames: 480 },
      ],
    };
  }

  async getEngineState(): Promise<EngineStateSnapshot> {
    return { ...this.state };
  }

  private recomputeMetrics() {
    this.state.mixer_strips = this.state.mixer_strips.map((s) => ({
      ...s,
      paused_exclusive: this.state.mode === "WasapiExclusive" && s.kind === "SystemLoopback",
      paused_feedback:
        s.kind === "SystemLoopback" &&
        (s.device_id === this.state.bus_a_device_id || s.device_id === this.state.bus_b_device_id),
    }));
    if (this.state.status !== "Running") {
      this.state.buffer_frames = 0;
      this.state.estimated_rtl_ms = 0;
      this.state.master_clock_label = "--";
      this.state.bus_b_active = false;
      return;
    }
    this.state.master_clock_label = "Realtek 48 kHz";
    this.state.bus_b_active = Boolean(this.state.bus_b_device_id && this.state.bus_b_device_id !== this.state.bus_a_device_id);
    if (this.state.mode === "WasapiExclusive") {
      this.state.buffer_frames = 144;
      this.state.estimated_rtl_ms = this.state.safety_ring === "Tight" ? 9.0 : 10.5;
    } else {
      this.state.buffer_frames = 480;
      this.state.estimated_rtl_ms = 26.5;
    }
  }

  async startEngine(): Promise<EngineStateSnapshot> {
    this.state.status = "Running";
    this.state.fault = null;
    this.recomputeMetrics();
    return { ...this.state };
  }

  async stopEngine(): Promise<EngineStateSnapshot> {
    this.state.status = "Idle";
    this.state.recording_active = false;
    this.recomputeMetrics();
    return { ...this.state };
  }

  async setAudioConfig(config: AudioConfig): Promise<EngineStateSnapshot> {
    this.state.mode = config.mode;
    this.state.safety_ring = config.safety_ring;
    this.state.bus_a_device_id = config.bus_a_device_id;
    this.state.bus_b_device_id = config.bus_b_device_id;
    this.state.guitar_device_id = config.guitar_device_id;
    this.state.mic_device_id = config.mic_device_id;
    this.recomputeMetrics();
    return { ...this.state };
  }

  async setParam(): Promise<void> {}
  async setBoolParam(): Promise<void> {}
  async toggleBypass(): Promise<void> {}
  async setAmpModel(): Promise<void> {}
  async setOversampling(): Promise<void> {}
  async setVocalParams(): Promise<void> {}
  async loadCabIr(): Promise<void> {}

  async mixerAddLine(kind: DynamicLineKind, deviceId: string): Promise<number> {
    if (kind === "SystemLoopback" && (deviceId === this.state.bus_a_device_id || deviceId === this.state.bus_b_device_id)) {
      throw new Error("Cannot loopback active Bus A or Bus B device (feedback guard)");
    }
    const id = this.nextDynId++;
    this.state.mixer_strips = [
      ...this.state.mixer_strips,
      {
        id,
        kind,
        device_id: deviceId,
        label: `Line ${id}`,
        routing: { gain_db: 0, pan: 0, mute: false, solo: false, send_bus_a: kind !== "SystemLoopback", send_bus_b: true },
        paused_exclusive: false,
        paused_feedback: false,
      },
    ];
    this.recomputeMetrics();
    return id;
  }

  async mixerRemoveLine(lineId: number): Promise<void> {
    this.state.mixer_strips = this.state.mixer_strips.filter((s) => s.id !== lineId);
  }

  async mixerSetChannel(strip: StripId, routing: StripRouting): Promise<void> {
    if (strip === "Guitar") this.state.guitar_routing = routing;
    else if (strip === "Mic") this.state.mic_routing = routing;
    else if (strip === "Backing") this.state.backing_routing = routing;
    else {
      this.state.mixer_strips = this.state.mixer_strips.map((s) => (s.id === strip.Dynamic ? { ...s, routing } : s));
    }
  }

  async mixerSetBusMaster(): Promise<void> {}

  async backingLoad(path: string): Promise<BackingStateDto> {
    this.backingState = { ...this.backingState, loaded_path: path, position_sec: 0 };
    return { ...this.backingState };
  }
  async backingTransport(cmd: { cmd: "Play" | "Pause" | "Seek"; arg?: number }): Promise<BackingStateDto> {
    if (cmd.cmd === "Play") this.backingState.playing = true;
    else if (cmd.cmd === "Pause") this.backingState.playing = false;
    else if (cmd.cmd === "Seek" && cmd.arg !== undefined) this.backingState.position_sec = cmd.arg;
    return { ...this.backingState };
  }
  async backingSetLoop(aSec: number | null, bSec: number | null): Promise<BackingStateDto> {
    this.backingState.loop_a_sec = aSec;
    this.backingState.loop_b_sec = bSec;
    return { ...this.backingState };
  }
  async backingSetSpeed(rate: number): Promise<BackingStateDto> {
    this.backingState.speed = rate;
    return { ...this.backingState };
  }

  async recorderToggle(): Promise<boolean> {
    this.state.recording_active = !this.state.recording_active;
    if (this.state.recording_active) this.recStartMs = performance.now();
    return this.state.recording_active;
  }

  async presetList(): Promise<RigPreset[]> {
    return [...this.presets];
  }
  async presetLoad(id: string): Promise<RigPreset> {
    const found = this.presets.find((p) => p.id === id);
    if (!found) throw new Error(`Preset not found: ${id}`);
    return found;
  }
  async presetSave(preset: RigPreset): Promise<void> {
    const idx = this.presets.findIndex((p) => p.id === preset.id);
    if (idx >= 0) this.presets[idx] = preset;
    else this.presets.push(preset);
  }
  async presetDelete(id: string): Promise<void> {
    this.presets = this.presets.filter((p) => p.id !== id || p.factory);
  }

  async resetClipXrunCounters(): Promise<void> {}
  async dismissDirectMonitorHint(): Promise<void> {
    this.state.direct_monitor_hint_dismissed = true;
  }

  async subscribeTelemetry(onFrame: (buf: ArrayBuffer) => void): Promise<void> {
    if (this.timer !== null) window.clearInterval(this.timer);
    this.timer = window.setInterval(() => {
      const meters = 5;
      const buf = new ArrayBuffer(TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES + meters * TELEMETRY_METER_BYTES);
      const view = new DataView(buf);
      const running = this.state.status === "Running";
      const t = performance.now() * 0.001;
      const seq = ++this.seq;

      view.setUint32(0, TELEMETRY_MAGIC, true);
      view.setUint32(4, seq, true);
      view.setUint8(8, this.state.mode === "WasapiExclusive" ? 1 : 0);
      view.setUint8(9, running ? 1 : 0);
      view.setUint8(10, this.state.recording_active ? 1 : 0);
      view.setUint8(11, this.state.safety_ring === "Tight" ? 1 : 0);
      view.setUint32(12, 48000, true);
      view.setUint32(16, this.state.buffer_frames, true);
      view.setFloat32(20, this.state.estimated_rtl_ms, true);
      view.setFloat32(24, running ? 7.4 + Math.sin(t * 2) * 0.8 : 0, true);
      view.setUint32(28, 0, true);

      view.setFloat32(32, running ? 82.41 : 0, true);
      view.setFloat32(36, running ? Math.sin(t * 1.7) * 2.4 : 0, true);
      view.setInt16(40, running ? 40 : -1, true);
      view.setUint8(42, running ? 1 : 0);
      view.setUint8(43, 0);
      view.setFloat32(44, this.state.recording_active ? (performance.now() - this.recStartMs) * 0.001 : 0, true);

      const hashes = [1, 2, 3, 4, 5];
      for (let i = 0; i < hashes.length; i++) {
        const off = TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES + i * TELEMETRY_METER_BYTES;
        const pk = running ? -16 + Math.sin(t * 4 + i) * 7 : -120;
        view.setUint32(off, hashes[i], true);
        view.setFloat32(off + 4, pk, true);
        view.setFloat32(off + 8, pk - 0.5, true);
        view.setFloat32(off + 12, pk - 6, true);
        view.setFloat32(off + 16, i === 1 && running ? 12.4 : 0, true);
        view.setUint32(off + 20, i === 1 ? METER_FLAG_ASRC_LOCKED : METER_FLAG_MASTER_CLOCK, true);
      }

      onFrame(buf);
    }, 16);
  }
}
