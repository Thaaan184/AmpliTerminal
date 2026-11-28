use ampli_dsp::asrc::{asrc_pair, AsrcStatus};
use ampli_dsp::mixer::{DynamicLineKind, MixerGraph, MixerInputs, StripId, StripRouting};
use ampli_dsp::params::{AmpModel, ModuleId, ParamTarget, ParamUpdate};
use ampli_dsp::rig::GuitarRig;

#[test]
fn asrc_tracks_plus_100_ppm_clock_drift_for_ten_seconds_with_zero_dropouts() {
    let (mut prod, mut cons) = asrc_pair(4096, 288.0);
    let pre = vec![0.0_f32; 288 * 2];
    prod.push_interleaved_stereo(&pre);

    let mut out_l = vec![0.0_f32; 144];
    let mut out_r = vec![0.0_f32; 144];
    let mut frac_acc = 0.0_f64;
    let mut last_tel = None;

    for _ in 0..3333 {
        frac_acc += 144.0 * 1.0001;
        let n_prod = frac_acc.floor() as usize;
        frac_acc -= n_prod as f64;
        let in_buf = vec![0.25_f32; n_prod * 2];
        prod.push_interleaved_stereo(&in_buf);
        last_tel = Some(cons.pull_resampled(&mut out_l, &mut out_r));
    }
    let tel = last_tel.unwrap();
    assert_eq!(tel.underruns, 0);
    assert_eq!(tel.overruns, 0);
    assert_eq!(tel.status, AsrcStatus::Locked);
    assert!((tel.ppm - 100.0).abs() < 35.0, "expected ~+100 ppm, got {}", tel.ppm);
}

#[test]
fn review_focus_1_nan_inf_and_plus40db_spike_strictly_limited_to_minus_0_3_dbfs() {
    let mut rig = GuitarRig::new(48_000.0);
    rig.apply_update(ParamUpdate::SetAmpModel(AmpModel::HighGain));
    rig.apply_update(ParamUpdate::SetBypass(ModuleId::Delay, false));
    rig.apply_update(ParamUpdate::SetParam(ParamTarget::DelayFeedback, 0.92));

    let mut mono = vec![100.0_f32; 144];
    mono[10] = f32::NAN;
    mono[20] = f32::INFINITY;
    mono[30] = f32::NEG_INFINITY;
    let mut g_l = vec![0.0_f32; 144];
    let mut g_r = vec![0.0_f32; 144];
    rig.process_block(&mono, &mut g_l, &mut g_r);

    let mut mixer = MixerGraph::new(48_000.0);
    let mut a_l = vec![0.0_f32; 144];
    let mut a_r = vec![0.0_f32; 144];
    let mut b_l = vec![0.0_f32; 144];
    let mut b_r = vec![0.0_f32; 144];
    let inputs = MixerInputs::guitar_only(&g_l, &g_r);
    mixer.mix_block(&inputs, (&mut a_l, &mut a_r), (&mut b_l, &mut b_r));

    for &s in a_l.iter().chain(&a_r).chain(&b_l).chain(&b_r) {
        assert!(s.is_finite(), "non-finite output sample leaked!");
        assert!(s.abs() <= 0.9665, "exceeded -0.3 dBFS safety ceiling: {s}");
    }
}

#[test]
fn review_focus_4_loopback_auto_pauses_and_blocks_send_when_bus_a_reassigned() {
    let mut mixer = MixerGraph::new(48_000.0);
    mixer.set_active_bus_devices(Some("dev-realtek-spk"), Some("dev-voicemeeter"));
    let id = mixer
        .add_dynamic_strip(DynamicLineKind::SystemLoopback, "dev-vm-aux".into(), "AUX".into())
        .unwrap();
    mixer.set_routing(StripId::Dynamic(id), StripRouting { send_bus_a: true, send_bus_b: true, ..Default::default() });
    assert!(!mixer.is_strip_paused_feedback(StripId::Dynamic(id)));

    mixer.set_active_bus_devices(Some("dev-vm-aux"), Some("dev-voicemeeter"));
    assert!(mixer.is_strip_paused_feedback(StripId::Dynamic(id)));
    assert!(!mixer.get_routing(StripId::Dynamic(id)).send_bus_a);
}
