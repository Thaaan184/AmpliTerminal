export const TELEMETRY_MAGIC = 0x414d_5054;
export const TELEMETRY_HEADER_BYTES = 32;
export const TELEMETRY_TUNER_BYTES = 16;
export const TELEMETRY_METER_BYTES = 24;

export const METER_FLAG_CLIPPED = 1 << 0;
export const METER_FLAG_MASTER_CLOCK = 1 << 1;
export const METER_FLAG_ASRC_LOCKED = 1 << 2;
export const METER_FLAG_ASRC_DRIFT = 1 << 3;
export const METER_FLAG_PAUSED_EXCL = 1 << 4;
export const METER_FLAG_PAUSED_FEEDBACK = 1 << 5;

export interface TelemetryHeader {
  magic: number;
  seq: number;
  mode: number;
  engineStatus: number;
  recActive: number;
  flags: number;
  sampleRate: number;
  bufferFrames: number;
  estimatedRtlMs: number;
  cpuDspPct: number;
  xrunCount: number;
}

export interface TelemetryTuner {
  freqHz: number;
  cents: number;
  midiNote: number;
  locked: number;
  recElapsedSec: number;
}

export interface MeterEntry {
  stripIdHash: number;
  peakLDb: number;
  peakRDb: number;
  rmsLDb: number;
  asrcPpm: number;
  statusFlags: number;
}

export interface TelemetryPacket {
  header: TelemetryHeader;
  tuner: TelemetryTuner;
  meters: MeterEntry[];
}

export function decodeTelemetryPacket(buffer: ArrayBuffer): TelemetryPacket {
  if (buffer.byteLength < TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES) {
    throw new Error("Telemetry packet too short");
  }
  const view = new DataView(buffer);
  const magic = view.getUint32(0, true);
  if (magic !== TELEMETRY_MAGIC) {
    throw new Error(`Invalid telemetry magic: 0x${magic.toString(16)}`);
  }

  const header: TelemetryHeader = {
    magic,
    seq: view.getUint32(4, true),
    mode: view.getUint8(8),
    engineStatus: view.getUint8(9),
    recActive: view.getUint8(10),
    flags: view.getUint8(11),
    sampleRate: view.getUint32(12, true),
    bufferFrames: view.getUint32(16, true),
    estimatedRtlMs: view.getFloat32(20, true),
    cpuDspPct: view.getFloat32(24, true),
    xrunCount: view.getUint32(28, true),
  };

  const tuner: TelemetryTuner = {
    freqHz: view.getFloat32(32, true),
    cents: view.getFloat32(36, true),
    midiNote: view.getInt16(40, true),
    locked: view.getUint8(42),
    recElapsedSec: view.getFloat32(44, true),
  };

  const meterBytes = buffer.byteLength - TELEMETRY_HEADER_BYTES - TELEMETRY_TUNER_BYTES;
  if (meterBytes % TELEMETRY_METER_BYTES !== 0) {
    throw new Error("Unaligned meter array in telemetry packet");
  }
  const meterCount = meterBytes / TELEMETRY_METER_BYTES;
  const meters: MeterEntry[] = new Array(meterCount);
  let off = TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES;
  for (let i = 0; i < meterCount; i++) {
    meters[i] = {
      stripIdHash: view.getUint32(off, true),
      peakLDb: view.getFloat32(off + 4, true),
      peakRDb: view.getFloat32(off + 8, true),
      rmsLDb: view.getFloat32(off + 12, true),
      asrcPpm: view.getFloat32(off + 16, true),
      statusFlags: view.getUint32(off + 20, true),
    };
    off += TELEMETRY_METER_BYTES;
  }

  return { header, tuner, meters };
}
