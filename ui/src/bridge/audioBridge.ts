import { MockBrowserBridge } from "./mockBridge";
import { TauriBridge } from "./tauriBridge";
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

export interface AudioBridge {
  listAudioDevices(): Promise<DeviceCatalog>;
  getEngineState(): Promise<EngineStateSnapshot>;
  startEngine(): Promise<EngineStateSnapshot>;
  stopEngine(): Promise<EngineStateSnapshot>;
  setAudioConfig(config: AudioConfig): Promise<EngineStateSnapshot>;
  setParam(target: ParamTarget, value: number): Promise<void>;
  setBoolParam(target: ParamTarget, value: boolean): Promise<void>;
  toggleBypass(module: ModuleId, bypassed: boolean): Promise<void>;
  setAmpModel(model: AmpModel): Promise<void>;
  setOversampling(factor: OversamplingFactor): Promise<void>;
  setVocalParams(params: VocalParams): Promise<void>;
  loadCabIr(source: { kind: "BuiltIn" | "CustomWav"; value: string }): Promise<void>;
  mixerAddLine(kind: DynamicLineKind, deviceId: string): Promise<number>;
  mixerRemoveLine(lineId: number): Promise<void>;
  mixerSetChannel(strip: StripId, routing: StripRouting): Promise<void>;
  mixerSetBusMaster(bus: BusId, gainDb: number, mute: boolean): Promise<void>;
  backingLoad(path: string): Promise<BackingStateDto>;
  backingTransport(cmd: { cmd: "Play" | "Pause" | "Seek"; arg?: number }): Promise<BackingStateDto>;
  backingSetLoop(aSec: number | null, bSec: number | null): Promise<BackingStateDto>;
  backingSetSpeed(rate: number): Promise<BackingStateDto>;
  recorderToggle(bus: BusId | null): Promise<boolean>;
  presetList(): Promise<RigPreset[]>;
  presetLoad(id: string): Promise<RigPreset>;
  presetSave(preset: RigPreset): Promise<void>;
  presetDelete(id: string): Promise<void>;
  resetClipXrunCounters(): Promise<void>;
  dismissDirectMonitorHint(): Promise<void>;
  subscribeTelemetry(onFrame: (buf: ArrayBuffer) => void): Promise<void>;
}

export function createAudioBridge(): AudioBridge {
  const isMockUrl =
    typeof window !== "undefined" && new URLSearchParams(window.location.search).get("mock") === "1";
  const hasTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  if (isMockUrl || !hasTauri) {
    return new MockBrowserBridge();
  }
  return new TauriBridge();
}
