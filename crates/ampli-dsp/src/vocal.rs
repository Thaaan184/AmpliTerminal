use crate::stomps::Compressor;
use crate::util::{linear_to_db, sanitize_sample, Biquad, BiquadMode, OnePoleSmoother};

/// Vocal channel strip: 80 Hz HPF -> Noise Gate -> 3-Band EQ -> Soft Comp -> Reverb Send.
pub struct VocalStrip {
    sample_rate: f32,
    hpf: Biquad,
    low_eq: Biquad,
    mid_eq: Biquad,
    high_eq: Biquad,
    comp: Compressor,
    gate_thresh_db: f32,
    gate_env: f32,
    det_env: f32,
    att_c: f32,
    rel_c: f32,
    reverb_send: OnePoleSmoother,
    wet_mix: OnePoleSmoother,
}

impl VocalStrip {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let mut hpf = Biquad::new();
        hpf.configure(BiquadMode::HighPass { freq_hz: 80.0, q: 0.707 }, sr);
        let mut s = Self {
            sample_rate: sr,
            hpf,
            low_eq: Biquad::new(),
            mid_eq: Biquad::new(),
            high_eq: Biquad::new(),
            comp: Compressor::new(sr),
            gate_thresh_db: -52.0,
            gate_env: 1.0,
            det_env: 0.0,
            att_c: (-1.0 / (0.002 * sr)).exp(),
            rel_c: (-1.0 / (0.080 * sr)).exp(),
            reverb_send: OnePoleSmoother::new(0.14, 10.0, sr),
            wet_mix: OnePoleSmoother::new(1.0, 10.0, sr),
        };
        s.set_params(-52.0, 0.0, 1.0, 2.0, -18.0, 2.8, 0.14, false);
        s
    }

    pub fn reset(&mut self) {
        self.hpf.reset();
        self.low_eq.reset();
        self.mid_eq.reset();
        self.high_eq.reset();
        self.det_env = 0.0;
        self.gate_env = 1.0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_params(
        &mut self,
        gate_thresh_db: f32,
        low_db: f32,
        mid_db: f32,
        high_db: f32,
        comp_thresh_db: f32,
        comp_ratio: f32,
        reverb_send: f32,
        bypass: bool,
    ) {
        self.gate_thresh_db = gate_thresh_db.clamp(-80.0, -10.0);
        self.low_eq.configure(
            BiquadMode::LowShelf { freq_hz: 120.0, q: 0.7, gain_db: low_db.clamp(-12.0, 12.0) },
            self.sample_rate,
        );
        self.mid_eq.configure(
            BiquadMode::Peaking { freq_hz: 1500.0, q: 0.9, gain_db: mid_db.clamp(-12.0, 12.0) },
            self.sample_rate,
        );
        self.high_eq.configure(
            BiquadMode::HighShelf { freq_hz: 8000.0, q: 0.7, gain_db: high_db.clamp(-12.0, 12.0) },
            self.sample_rate,
        );
        self.comp.set_params(comp_thresh_db, comp_ratio, 6.0, 80.0, 1.5, false);
        self.reverb_send.set_target(reverb_send.clamp(0.0, 1.0));
        self.wet_mix.set_target(if bypass { 0.0 } else { 1.0 });
    }

    #[inline]
    pub fn process_sample(&mut self, x: f32) -> (f32, f32) {
        let x = sanitize_sample(x);
        let hp = self.hpf.process(x);

        let a = hp.abs();
        let c = if a > self.det_env { self.att_c } else { self.rel_c };
        self.det_env = a + c * (self.det_env - a);
        let gate_target = if linear_to_db(self.det_env) >= self.gate_thresh_db { 1.0 } else { 0.0 };
        let gc = if gate_target > self.gate_env { self.att_c } else { self.rel_c };
        self.gate_env = gate_target + gc * (self.gate_env - gate_target);

        let gated = hp * self.gate_env;
        let eq = self.high_eq.process(self.mid_eq.process(self.low_eq.process(gated)));
        let comped = self.comp.process_sample(eq);

        let m = self.wet_mix.next();
        let out = sanitize_sample(x * (1.0 - m) + comped * m);
        let rev_send = sanitize_sample(out * self.reverb_send.next());
        (out, rev_send)
    }
}
