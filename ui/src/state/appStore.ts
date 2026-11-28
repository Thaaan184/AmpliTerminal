import { create } from "zustand";
import { createAudioBridge, type AudioBridge } from "../bridge/audioBridge";
import type {
  AmpModel,
  AudioConfig,
  BackingStateDto,
  BusId,
  DeviceCatalog,
  DynamicLineKind,
  EngineStateSnapshot,
  ModuleId,
  OversamplingFactor,
  ParamTarget,
  RigParams,
  RigPreset,
  StripId,
  StripRouting,
  VocalParams,
} from "../bridge/types";
import { telemetryStore } from "./telemetryStore";

export const bridge: AudioBridge = createAudioBridge();

const INITIAL_RIG: RigParams = {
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

interface AppStoreState {
  initialized: boolean;
  engine: EngineStateSnapshot | null;
  devices: DeviceCatalog;
  rig: RigParams;
  vocal: VocalParams;
  presets: RigPreset[];
  activePresetId: string;
  backing: BackingStateDto;
  busAGainDb: number;
  busAMute: boolean;
  busBGainDb: number;
  busBMute: boolean;
  tunerOpen: boolean;
  activeDrawer: "none" | "presets" | "settings";
  narrowDeck: "rig" | "mixer";
  statusError: string | null;
  init: () => Promise<void>;
  togglePower: () => Promise<void>;
  applyAudioConfig: (cfg: AudioConfig) => Promise<void>;
  setRigParam: (field: keyof RigParams, target: ParamTarget, value: number) => void;
  setRigBool: (field: keyof RigParams, target: ParamTarget, value: boolean) => void;
  toggleModuleBypass: (field: keyof RigParams, module: ModuleId) => void;
  setAmpModel: (model: AmpModel) => void;
  setOversampling: (factor: OversamplingFactor) => void;
  loadCabIr: (kind: "BuiltIn" | "CustomWav", value: string) => Promise<void>;
  setVocal: (next: VocalParams) => void;
  setRouting: (strip: StripId, routing: StripRouting) => void;
  setBusMaster: (bus: BusId, gainDb: number, mute: boolean) => void;
  addLine: (kind: DynamicLineKind, deviceId: string) => Promise<void>;
  removeLine: (lineId: number) => Promise<void>;
  loadPreset: (id: string) => Promise<void>;
  savePreset: (name: string) => Promise<void>;
  deletePreset: (id: string) => Promise<void>;
  toggleRecord: () => Promise<void>;
  backingLoad: (path: string) => Promise<void>;
  backingTogglePlay: () => Promise<void>;
  backingSetSpeed: (rate: number) => Promise<void>;
  backingSetLoop: (a: number | null, b: number | null) => Promise<void>;
  resetCounters: () => Promise<void>;
  dismissDirectMonitorHint: () => Promise<void>;
  setTunerOpen: (open: boolean) => void;
  setDrawer: (d: "none" | "presets" | "settings") => void;
  setNarrowDeck: (d: "rig" | "mixer") => void;
}

export const useAppStore = create<AppStoreState>((set, get) => ({
  initialized: false,
  engine: null,
  devices: { render: [], capture: [] },
  rig: INITIAL_RIG,
  vocal: {
    bypass: false,
    gate_threshold_db: -52,
    low_db: 0,
    mid_db: 1,
    high_db: 2,
    comp_threshold_db: -18,
    comp_ratio: 2.8,
    reverb_send: 0.14,
  },
  presets: [],
  activePresetId: "factory-3-crunch",
  backing: {
    loaded_path: null,
    playing: false,
    position_sec: 0,
    duration_sec: 0,
    loop_a_sec: null,
    loop_b_sec: null,
    speed: 1,
  },
  busAGainDb: 0,
  busAMute: false,
  busBGainDb: 0,
  busBMute: false,
  tunerOpen: false,
  activeDrawer: "none",
  narrowDeck: "rig",
  statusError: null,

  init: async () => {
    if (get().initialized) return;
    try {
      const [engine, devices, presets] = await Promise.all([
        bridge.getEngineState(),
        bridge.listAudioDevices(),
        bridge.presetList(),
      ]);
      set({ initialized: true, engine, devices, presets, statusError: null });
      await bridge.subscribeTelemetry((buf) => telemetryStore.updateFromBuffer(buf));
    } catch (e) {
      set({ initialized: true, statusError: String(e) });
    }
  },

  togglePower: async () => {
    const cur = get().engine;
    try {
      const next =
        cur?.status === "Running" ? await bridge.stopEngine() : await bridge.startEngine();
      set({ engine: next, statusError: null });
    } catch (e) {
      const refreshed = await bridge.getEngineState().catch(() => cur);
      set({ engine: refreshed ?? null, statusError: String(e) });
    }
  },

  applyAudioConfig: async (cfg) => {
    try {
      const next = await bridge.setAudioConfig(cfg);
      set({ engine: next, statusError: null });
    } catch (e) {
      set({ statusError: String(e) });
    }
  },

  setRigParam: (field, target, value) => {
    set((s) => ({ rig: { ...s.rig, [field]: value } }));
    void bridge.setParam(target, value);
  },

  setRigBool: (field, target, value) => {
    set((s) => ({ rig: { ...s.rig, [field]: value } }));
    void bridge.setBoolParam(target, value);
  },

  toggleModuleBypass: (field, module) => {
    const cur = Boolean(get().rig[field]);
    const next = !cur;
    set((s) => ({ rig: { ...s.rig, [field]: next } }));
    void bridge.toggleBypass(module, next);
  },

  setAmpModel: (model) => {
    set((s) => ({ rig: { ...s.rig, amp_model: model } }));
    void bridge.setAmpModel(model);
  },

  setOversampling: (factor) => {
    set((s) => ({ rig: { ...s.rig, amp_oversampling: factor } }));
    void bridge.setOversampling(factor);
  },

  loadCabIr: async (kind, value) => {
    await bridge.loadCabIr({ kind, value });
    set((s) => ({ rig: { ...s.rig, cab_ir_id: value } }));
  },

  setVocal: (next) => {
    set({ vocal: next });
    void bridge.setVocalParams(next);
  },

  setRouting: (strip, routing) => {
    set((s) => {
      if (!s.engine) return s;
      const eng = { ...s.engine };
      if (strip === "Guitar") eng.guitar_routing = routing;
      else if (strip === "Mic") eng.mic_routing = routing;
      else if (strip === "Backing") eng.backing_routing = routing;
      else {
        eng.mixer_strips = eng.mixer_strips.map((st) =>
          st.id === strip.Dynamic ? { ...st, routing } : st
        );
      }
      return { engine: eng };
    });
    void bridge.mixerSetChannel(strip, routing);
  },

  setBusMaster: (bus, gainDb, mute) => {
    if (bus === "BusA") set({ busAGainDb: gainDb, busAMute: mute });
    else set({ busBGainDb: gainDb, busBMute: mute });
    void bridge.mixerSetBusMaster(bus, gainDb, mute);
  },

  addLine: async (kind, deviceId) => {
    await bridge.mixerAddLine(kind, deviceId);
    const engine = await bridge.getEngineState();
    set({ engine, statusError: null });
  },

  removeLine: async (lineId) => {
    await bridge.mixerRemoveLine(lineId);
    const engine = await bridge.getEngineState();
    set({ engine });
  },

  loadPreset: async (id) => {
    const preset = await bridge.presetLoad(id);
    set({ activePresetId: preset.id, rig: preset.rig });
  },

  savePreset: async (name) => {
    const trimmed = name.trim();
    if (!trimmed) return;
    const id = `user-${Date.now()}`;
    const preset: RigPreset = {
      id,
      name: trimmed,
      factory: false,
      rig: get().rig,
    };
    await bridge.presetSave(preset);
    const presets = await bridge.presetList();
    set({ presets, activePresetId: id });
  },

  deletePreset: async (id) => {
    await bridge.presetDelete(id);
    const presets = await bridge.presetList();
    set({ presets });
  },

  toggleRecord: async () => {
    const active = await bridge.recorderToggle("BusA");
    set((s) => (s.engine ? { engine: { ...s.engine, recording_active: active } } : s));
  },

  backingLoad: async (path) => {
    const backing = await bridge.backingLoad(path);
    set({ backing });
  },

  backingTogglePlay: async () => {
    const playing = get().backing.playing;
    const backing = await bridge.backingTransport({ cmd: playing ? "Pause" : "Play" });
    set({ backing });
  },

  backingSetSpeed: async (rate) => {
    const backing = await bridge.backingSetSpeed(rate);
    set({ backing });
  },

  backingSetLoop: async (a, b) => {
    const backing = await bridge.backingSetLoop(a, b);
    set({ backing });
  },

  resetCounters: async () => {
    await bridge.resetClipXrunCounters();
  },

  dismissDirectMonitorHint: async () => {
    await bridge.dismissDirectMonitorHint();
    set((s) =>
      s.engine ? { engine: { ...s.engine, direct_monitor_hint_dismissed: true } } : s
    );
  },

  setTunerOpen: (open) => set({ tunerOpen: open }),
  setDrawer: (d) => set({ activeDrawer: d }),
  setNarrowDeck: (d) => set({ narrowDeck: d }),
}));
