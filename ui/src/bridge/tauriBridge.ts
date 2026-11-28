import { Channel, invoke } from "@tauri-apps/api/core";
import type { AudioBridge } from "./audioBridge";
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
  RigPreset,
  StripId,
  StripRouting,
  VocalParams,
} from "./types";

export class TauriBridge implements AudioBridge {
  listAudioDevices(): Promise<DeviceCatalog> {
    return invoke("list_audio_devices");
  }
  getEngineState(): Promise<EngineStateSnapshot> {
    return invoke("get_engine_state");
  }
  startEngine(): Promise<EngineStateSnapshot> {
    return invoke("start_engine");
  }
  stopEngine(): Promise<EngineStateSnapshot> {
    return invoke("stop_engine");
  }
  setAudioConfig(config: AudioConfig): Promise<EngineStateSnapshot> {
    return invoke("set_audio_config", { config });
  }
  setParam(target: ParamTarget, value: number): Promise<void> {
    return invoke("set_param", { target, value });
  }
  setBoolParam(target: ParamTarget, value: boolean): Promise<void> {
    return invoke("set_bool_param", { target, value });
  }
  toggleBypass(module: ModuleId, bypassed: boolean): Promise<void> {
    return invoke("toggle_bypass", { module, bypassed });
  }
  setAmpModel(model: AmpModel): Promise<void> {
    return invoke("set_amp_model", { model });
  }
  setOversampling(factor: OversamplingFactor): Promise<void> {
    return invoke("set_oversampling", { factor });
  }
  setVocalParams(params: VocalParams): Promise<void> {
    return invoke("set_vocal_params", { params });
  }
  loadCabIr(source: { kind: "BuiltIn" | "CustomWav"; value: string }): Promise<void> {
    return invoke("load_cab_ir", { source });
  }
  mixerAddLine(kind: DynamicLineKind, deviceId: string): Promise<number> {
    return invoke("mixer_add_line", { kind, deviceId });
  }
  mixerRemoveLine(lineId: number): Promise<void> {
    return invoke("mixer_remove_line", { lineId });
  }
  mixerSetChannel(strip: StripId, routing: StripRouting): Promise<void> {
    return invoke("mixer_set_channel", { strip, routing });
  }
  mixerSetBusMaster(bus: BusId, gainDb: number, mute: boolean): Promise<void> {
    return invoke("mixer_set_bus_master", { bus, gainDb, mute });
  }
  backingLoad(path: string): Promise<BackingStateDto> {
    return invoke("backing_load", { path });
  }
  backingTransport(cmd: { cmd: "Play" | "Pause" | "Seek"; arg?: number }): Promise<BackingStateDto> {
    return invoke("backing_transport", { cmd });
  }
  backingSetLoop(aSec: number | null, bSec: number | null): Promise<BackingStateDto> {
    return invoke("backing_set_loop", { aSec, bSec });
  }
  backingSetSpeed(rate: number): Promise<BackingStateDto> {
    return invoke("backing_set_speed", { rate });
  }
  recorderToggle(bus: BusId | null): Promise<boolean> {
    return invoke("recorder_toggle", { bus });
  }
  presetList(): Promise<RigPreset[]> {
    return invoke("preset_list");
  }
  presetLoad(id: string): Promise<RigPreset> {
    return invoke("preset_load", { id });
  }
  presetSave(preset: RigPreset): Promise<void> {
    return invoke("preset_save", { preset });
  }
  presetDelete(id: string): Promise<void> {
    return invoke("preset_delete", { id });
  }
  resetClipXrunCounters(): Promise<void> {
    return invoke("reset_clip_xrun_counters");
  }
  dismissDirectMonitorHint(): Promise<void> {
    return invoke("dismiss_direct_monitor_hint");
  }
  async subscribeTelemetry(onFrame: (buf: ArrayBuffer) => void): Promise<void> {
    const channel = new Channel<ArrayBuffer>();
    channel.onmessage = onFrame;
    await invoke("subscribe_telemetry", { onTelemetry: channel });
  }
}
