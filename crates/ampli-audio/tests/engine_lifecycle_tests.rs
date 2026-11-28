use ampli_audio::config::{AudioConfig, AudioMode, SafetyRing};
use ampli_audio::engine::{compute_honest_rtl_ms, AudioEngine, EngineStatus};
use ampli_audio::mock::MockAudioBackend;
use ampli_dsp::mixer::DynamicLineKind;

#[test]
fn honest_rtl_deduplicates_stream_latency_and_matches_tight_vs_safe_math() {
    let tight = compute_honest_rtl_ms(3.0, 3.0, 1.5, 3.0, 3.0);
    let safe = compute_honest_rtl_ms(3.0, 3.0, 3.0, 3.0, 3.0);
    assert!((tight - 9.0).abs() < 1e-3, "expected 9.0ms tight RTL, got {tight}");
    assert!((safe - 10.5).abs() < 1e-3, "expected 10.5ms safe RTL, got {safe}");
}

#[test]
fn first_run_boots_idle_and_exclusive_keeps_bus_b_while_pausing_conflicting_loopback() {
    let mut eng = MockAudioBackend::new();
    assert_eq!(eng.state().status, EngineStatus::Idle);

    eng.start().unwrap();
    assert_eq!(eng.state().status, EngineStatus::Running);
    assert!(eng.add_line(DynamicLineKind::SystemLoopback, "mock-spk-a".into()).is_err());
    let aux_id = eng.add_line(DynamicLineKind::SystemLoopback, "mock-vm-aux".into()).unwrap();

    let mut cfg = AudioConfig::default();
    cfg.mode = AudioMode::WasapiExclusive;
    cfg.safety_ring = SafetyRing::Tight;
    cfg.bus_a_device_id = Some("mock-spk-a".into());
    cfg.bus_b_device_id = Some("mock-vm-vaio".into());
    eng.apply_config(cfg).unwrap();
    let st = eng.state();
    assert_eq!(st.mode, AudioMode::WasapiExclusive);
    assert!(st.bus_b_active);
    assert!(st.mixer_strips.iter().any(|s| s.id == aux_id && !s.paused_exclusive));
}

#[test]
fn review_focus_3_device_in_use_or_unplug_transitions_cleanly_to_recoverable_fault() {
    let mut eng = MockAudioBackend::new();
    eng.start().unwrap();
    eng.inject_fault("AUDCLNT_E_DEVICE_INVALIDATED", "USB PnP Audio Device disconnected");
    let st = eng.state();
    assert_eq!(st.status, EngineStatus::Fault);
    let fault = st.fault.expect("expected fault details");
    assert_eq!(fault.code, "AUDCLNT_E_DEVICE_INVALIDATED");
    assert!(fault.recoverable);
    eng.start().unwrap();
    assert_eq!(eng.state().status, EngineStatus::Running);
}
