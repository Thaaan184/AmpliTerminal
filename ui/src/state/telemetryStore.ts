import { decodeTelemetryPacket, type MeterEntry, type TelemetryPacket } from "../bridge/telemetryDecoder";

type HookUpdater = (pkt: TelemetryPacket) => void;

class TelemetryStore {
  public current: TelemetryPacket | null = null;
  private domHooks = new Set<HookUpdater>();
  private lastHookFlushMs = 0;

  public updateFromBuffer(buf: ArrayBuffer): void {
    const pkt = decodeTelemetryPacket(buf);
    this.current = pkt;
    const now = performance.now();
    if (now - this.lastHookFlushMs >= 66) {
      this.lastHookFlushMs = now;
      this.flushDomHooksNow();
    }
  }

  public registerDomHook(fn: HookUpdater): () => void {
    this.domHooks.add(fn);
    return () => {
      this.domHooks.delete(fn);
    };
  }

  public flushDomHooksNow(): void {
    if (!this.current) return;
    for (const fn of this.domHooks) {
      fn(this.current);
    }
  }

  public getMeter(stripHash: number): MeterEntry | undefined {
    return this.current?.meters.find((m) => m.stripIdHash === stripHash);
  }

  /** Used by unit tests to inject synthetic peak samples without React re-renders. */
  public setMockPeak(stripHash: number, peakDb: number): void {
    if (!this.current) {
      this.current = {
        header: {
          magic: 0x414d_5054,
          seq: 1,
          mode: 1,
          engineStatus: 1,
          recActive: 0,
          flags: 1,
          sampleRate: 48000,
          bufferFrames: 144,
          estimatedRtlMs: 9.0,
          cpuDspPct: 5.0,
          xrunCount: 0,
        },
        tuner: { freqHz: 82.41, cents: 0, midiNote: 40, locked: 1, recElapsedSec: 0 },
        meters: [
          {
            stripIdHash: stripHash,
            peakLDb: peakDb,
            peakRDb: peakDb,
            rmsLDb: peakDb - 6,
            asrcPpm: 0,
            statusFlags: 2,
          },
        ],
      };
      return;
    }
    const existing = this.current.meters.find((m) => m.stripIdHash === stripHash);
    if (existing) {
      existing.peakLDb = peakDb;
      existing.peakRDb = peakDb;
      existing.rmsLDb = peakDb - 6;
    } else {
      this.current.meters.push({
        stripIdHash: stripHash,
        peakLDb: peakDb,
        peakRDb: peakDb,
        rmsLDb: peakDb - 6,
        asrcPpm: 0,
        statusFlags: 2,
      });
    }
  }
}

export const telemetryStore = new TelemetryStore();
