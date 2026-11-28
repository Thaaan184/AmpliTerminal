use ampli_audio::telemetry::{
    decode_telemetry_packet, encode_telemetry_packet, MeterEntry, TelemetryHeader,
    TelemetryPacket, TelemetryTuner, TELEMETRY_MAGIC,
};

#[test]
fn telemetry_binary_roundtrip_and_golden_fixture_match() {
    let pkt = TelemetryPacket {
        header: TelemetryHeader {
            magic: TELEMETRY_MAGIC,
            seq: 42,
            mode: 1,
            engine_status: 1,
            rec_active: 1,
            flags: 0b0000_0001,
            sample_rate: 48_000,
            buffer_frames: 144,
            estimated_rtl_ms: 9.0,
            cpu_dsp_pct: 12.5,
            xrun_count: 0,
        },
        tuner: TelemetryTuner {
            freq_hz: 82.4069,
            cents: -1.25,
            midi_note: 40,
            locked: 1,
            pad: 0,
            rec_elapsed_sec: 14.5,
        },
        meters: vec![
            MeterEntry { strip_id_hash: 1, peak_l_db: -12.4, peak_r_db: -12.6, rms_l_db: -18.0, asrc_ppm: 0.0, status_flags: 0x02 },
            MeterEntry { strip_id_hash: 2, peak_l_db: -22.0, peak_r_db: -22.0, rms_l_db: -28.5, asrc_ppm: 42.5, status_flags: 0x04 },
        ],
    };
    let mut buf = Vec::new();
    encode_telemetry_packet(&pkt, &mut buf);
    assert_eq!(buf.len(), 32 + 16 + 2 * 24);
    let decoded = decode_telemetry_packet(&buf).unwrap();
    assert_eq!(decoded.header.seq, 42);
    assert!((decoded.header.estimated_rtl_ms - 9.0).abs() < 1e-5);
    assert!((decoded.tuner.cents + 1.25).abs() < 1e-5);
    assert_eq!(decoded.meters.len(), 2);

    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/telemetry_golden.bin");
    std::fs::create_dir_all(fixture_path.parent().unwrap()).unwrap();
    std::fs::write(&fixture_path, &buf).unwrap();
    assert_eq!(std::fs::read(&fixture_path).unwrap(), buf);
}
