use ampli_audio::backing::BackingPlayer;
use ampli_audio::config::{load_config, save_config, AudioConfig, AudioMode, SafetyRing};
use ampli_audio::devices::enumerate_audio_devices;
use ampli_audio::recorder::WavRecorder;

#[test]
fn config_roundtrips_and_missing_file_returns_none() {
    let dir = std::env::temp_dir().join("ampliterminal_cfg_test");
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("config.json");
    assert!(load_config(&path).is_none());

    let mut cfg = AudioConfig::default();
    cfg.mode = AudioMode::WasapiExclusive;
    cfg.safety_ring = SafetyRing::Tight;
    save_config(&path, &cfg).unwrap();
    let loaded = load_config(&path).unwrap();
    assert_eq!(loaded.mode, AudioMode::WasapiExclusive);
    assert_eq!(loaded.safety_ring, SafetyRing::Tight);
}

#[test]
fn recorder_and_backing_player_roundtrip_24bit_wav_without_dropouts() {
    let dir = std::env::temp_dir().join("ampliterminal_wav_test");
    std::fs::create_dir_all(&dir).unwrap();
    let wav_path = dir.join("test_tone.wav");

    let mut rec = WavRecorder::start(&wav_path, 48_000).unwrap();
    let block_l: Vec<f32> = (0..144)
        .map(|i| 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin())
        .collect();
    for _ in 0..40 {
        rec.push_audio(&block_l, &block_l);
    }
    let summary = rec.stop().unwrap();
    assert_eq!(summary.dropped_frames, 0);
    assert_eq!(summary.written_frames, 144 * 40);

    let mut player = BackingPlayer::new(48_000);
    player.load_file(&wav_path).unwrap();
    player.play();
    std::thread::sleep(std::time::Duration::from_millis(40));
    let mut out_l = vec![0.0_f32; 144];
    let mut out_r = vec![0.0_f32; 144];
    player.pull_audio(&mut out_l, &mut out_r);
    let peak = out_l.iter().fold(0.0_f32, |a, &b| a.max(b.abs()));
    assert!(peak > 0.3, "expected audible playback from loaded WAV, got {peak}");
}

#[test]
fn device_enumerator_finds_active_windows_endpoints() {
    let catalog = enumerate_audio_devices().unwrap();
    assert!(!catalog.render.is_empty());
    assert!(!catalog.capture.is_empty());
}
