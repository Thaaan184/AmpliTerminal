use std::time::Duration;

use ampli_audio::config::{AudioConfig, AudioMode, BusId, SafetyRing};
use ampli_audio::devices::enumerate_audio_devices;
use ampli_audio::engine::{AudioEngine, EngineStatus, HybridWasapiEngine};
use ampli_audio::wasapi_io::open_exclusive_stream;

fn main() {
    let catalog = enumerate_audio_devices().expect("enumerate audio devices");
    let bus_a = catalog
        .render
        .iter()
        .find(|d| d.name.contains("Realtek") && d.name.contains("Speaker"))
        .or_else(|| catalog.render.first())
        .expect("no render device");
    let guitar = catalog
        .capture
        .iter()
        .find(|d| d.name.contains("Line In") && d.name.contains("Realtek"))
        .or_else(|| catalog.capture.iter().find(|d| d.is_line_in));
    let bus_b = catalog.render.iter().find(|d| d.is_virtual_bus);
    let mic = catalog
        .capture
        .iter()
        .find(|d| !d.is_line_in && !d.is_virtual_bus && d.name.contains("USB"));

    println!("=== AmpliTerminal Phase 2 Hardware Smoke ===");
    println!("Bus A (Monitor): {} | excl_min={}ms", bus_a.name, bus_a.excl_min_ms);
    if let Some(g) = guitar {
        println!("Guitar (Line In): {} | excl_min={}ms", g.name, g.excl_min_ms);
        match open_exclusive_stream(&g.id) {
            Ok(s) => println!(
                "  -> Line In Exclusive probe OK: {}Hz {}ch {}f ({:.2}ms)",
                s.format.sample_rate, s.format.channels, s.format.period_frames, s.format.period_ms
            ),
            Err(e) => println!("  -> Line In Exclusive probe busy/unavailable: {} ({})", e.code, e.message),
        }
    }
    if let Some(b) = bus_b {
        println!("Bus B (Virtual): {} | shared_min={}f", b.name, b.shared_raw_min_frames.unwrap_or(b.shared_min_frames));
    }
    if let Some(m) = mic {
        println!("Mic (USB): {}", m.name);
    }

    let tmp_cfg = std::env::temp_dir().join("ampliterminal_smoke_cfg.json");
    let _ = std::fs::remove_file(&tmp_cfg);
    let mut eng = HybridWasapiEngine::new(tmp_cfg.clone());

    let mut cfg = AudioConfig {
        mode: AudioMode::WasapiExclusive,
        safety_ring: SafetyRing::Tight,
        bus_a_device_id: Some(bus_a.id.clone()),
        bus_b_device_id: bus_b.map(|b| b.id.clone()),
        guitar_device_id: guitar.map(|g| g.id.clone()),
        mic_device_id: mic.map(|m| m.id.clone()),
        ..Default::default()
    };

    eng.apply_config(cfg.clone()).expect("apply_config");
    let st = match eng.start() {
        Ok(s) => {
            println!("Started in WASAPI Exclusive mode!");
            s
        }
        Err(msg) => {
            println!("Speakers busy ({msg}); verifying graceful Fault -> MultiAppShared / alternate render fallback");
            assert_eq!(eng.state().status, EngineStatus::Fault);
            cfg.mode = AudioMode::MultiAppShared;
            if let Some(vb) = bus_b {
                cfg.bus_a_device_id = Some(vb.id.clone());
                cfg.bus_b_device_id = None;
            }
            eng.apply_config(cfg).expect("apply MultiAppShared fallback config");
            eng.start().expect("start HybridWasapiEngine in MultiAppShared fallback")
        }
    };

    eng.set_bus_master(BusId::BusA, -60.0, true).expect("mute bus A");
    assert_eq!(st.status, EngineStatus::Running);

    std::thread::sleep(Duration::from_secs(2));
    let hub = eng.telemetry_hub();
    let pkt = hub.snapshot();
    println!(
        "LIVE TELEMETRY: status={} mode={} sr={}Hz frames={}f rtl={:.2}ms cpu={:.2}% xruns={} bus_b_active={}",
        pkt.header.engine_status,
        pkt.header.mode,
        pkt.header.sample_rate,
        pkt.header.buffer_frames,
        pkt.header.estimated_rtl_ms,
        pkt.header.cpu_dsp_pct,
        pkt.header.xrun_count,
        st.bus_b_active
    );
    for m in &pkt.meters {
        println!(
            "  meter hash={} peakL={:.1}dB rmsL={:.1}dB asrc_ppm={:+.1} flags=0x{:X}",
            m.strip_id_hash, m.peak_l_db, m.rms_l_db, m.asrc_ppm, m.status_flags
        );
    }

    let _ = eng.stop();
    let _ = std::fs::remove_file(&tmp_cfg);
    assert!(pkt.header.xrun_count <= 2, "too many XRuns during smoke run: {}", pkt.header.xrun_count);
    println!("HARDWARE SMOKE PASSED!");
}
