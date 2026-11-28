import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { decodeTelemetryPacket, TELEMETRY_MAGIC } from "../telemetryDecoder";

describe("telemetryDecoder golden binary lock", () => {
  it("decodes exact Rust-emitted golden fixture byte-for-byte", () => {
    const fixture = readFileSync(
      resolve(__dirname, "../../../../crates/ampli-audio/tests/fixtures/telemetry_golden.bin")
    );
    const ab = fixture.buffer.slice(fixture.byteOffset, fixture.byteOffset + fixture.byteLength);
    const pkt = decodeTelemetryPacket(ab);
    expect(pkt.header.magic).toBe(TELEMETRY_MAGIC);
    expect(pkt.header.seq).toBe(42);
    expect(pkt.header.sampleRate).toBe(48000);
    expect(pkt.header.bufferFrames).toBe(144);
    expect(pkt.header.estimatedRtlMs).toBeCloseTo(9.0, 3);
    expect(pkt.tuner.midiNote).toBe(40);
    expect(pkt.tuner.cents).toBeCloseTo(-1.25, 3);
    expect(pkt.meters).toHaveLength(2);
    expect(pkt.meters[0].peakLDb).toBeCloseTo(-12.4, 2);
    expect(pkt.meters[1].asrcPpm).toBeCloseTo(42.5, 2);
  });
});
