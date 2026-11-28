# AmpliTerminal Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build AmpliTerminal, a plug-and-play Windows desktop guitar amp simulator and dynamic multi-line mixer delivering ~8.5 to 9.5 ms honest round-trip latency on onboard Realtek HDA audio without external soundcards, ASIO4ALL, or Ring-0 kernel drivers.

**Architecture:** A Rust Cargo workspace (`ampli-dsp` pure zero-allocation DSP/mixer crate + `ampli-audio` direct Win32 COM WASAPI Exclusive/Shared/Loopback/MMCSS crate) embedded in-process inside a Tauri v2 desktop app (`src-tauri`) paired with a React 19 + TypeScript + Tailwind v4 + `motion/react` + Canvas 2D frontend (`ui/`). High-frequency metering streams over a 60 Hz raw binary Tauri `Channel<Response>` decoded via `DataView` directly into a non-React ref store so UI rendering never triggers React re-render loops or audio XRuns.

**Tech Stack:** Rust (`stable-x86_64-pc-windows-msvc`, `windows` 0.58+, `rtrb`, `realfft`, `symphonia`, `hound`, `serde`, `serde_json`), Tauri v2, React 19, TypeScript (strict), Vite, Tailwind CSS v4, Zustand, `motion/react`, Vitest, Playwright `1.65.1`.

**Spec:** [docs/superpowers/specs/2026-11-28-ampliterminal-design.md](docs/superpowers/specs/2026-11-28-ampliterminal-design.md) and [DESIGN.md](DESIGN.md).

## Global Constraints

- Target platform: Windows 10 (Build 19041+, verified on Build `19045`) and Windows 11 x64 with WebView2; single portable desktop executable with zero Admin elevation, zero custom Ring-0 `.sys` drivers, and zero ASIO4ALL dependency.
- Audio callback real-time discipline: zero heap allocations, zero mutex locks, zero file I/O, zero logging, and zero `drop()` of heap memory inside any Rust audio callback thread.
- Zero-latency guitar DSP discipline: time-domain preamp/stomps/EQ/post-FX, HIIR minimum-phase polyphase IIR oversampling (`1x/2x/4x`), and zero-latency uniformly partitioned Cab IR convolution (`P = 128` FIR head + `realfft` tail) working cleanly on non-power-of-two callbacks (`144`, `96`, `480` frames).
- Honest telemetry and safety: deduplicated `GetStreamLatency()` RTL formula (`Tight 0.5x` ~9.0 ms / `Safe 1.0x` ~10.5 ms on Realtek ALC897 144f @ 48 kHz), NaN/Inf sanitizer + `-0.3 dBFS` brickwall safety limiter on both buses, first-run `Idle` cold start, and Windows 10-safe device loopback excluding active `Bus A`/`Bus B` endpoints.
- UI and visual craft (`DESIGN.md` + `antislop` + `impeccable`): exact `neat.rebase.pro` dark tonal tokens (`#08090B`, `#101114`, `#17181C`, `#F4F4F5`, single amber accent `#F59E0B`), WCAG AA `>= 4.5:1` on all text, `44px x 44px` minimum rotary knob hit targets preserved at `1024px` to `1440px` via internal horizontal scroll rail with `layoutScroll`, `motion/react` strictly for UI interactions (`transform`/`opacity` only, `<MotionConfig reducedMotion="user">`), Canvas 2D only for real-time meters/tuner with imperative `<= 15 Hz` DOM `data-testid`/`aria-valuenow`/`data-peak-db`/`data-cents` hooks, zero em dashes, zero fabricated claims.

## Review Focus

- **Non-finite / feedback blow-up in High-Gain DSP + Delay + Mixer:** Feeding `f32::NAN`, `f32::INFINITY`, or a `+40 dBFS` spike into `HighGain` + `Delay` (`feedback = 0.92`) + `MixerGraph` must yield finite samples strictly bounded to `<= -0.3 dBFS` (`|x| <= 0.9661`) on `Bus A` and `Bus B` (pinned in Task 5).
- **Non-power-of-two callback frame sizes (`144` frames on Realtek ALC897 Exclusive) into `128`-sample Partitioned Cab IR:** Real hardware callbacks deliver `144` frames (not a multiple of `128`), so `ZeroLatencyConvolver` must handle arbitrary chunk lengths (`1`, `96`, `144`, `480`) with zero panics, zero clicks, and `0`-sample impulse delay (pinned in Task 3).
- **Exclusive device contention (`AUDCLNT_E_DEVICE_IN_USE`) or mid-session USB Mic unplug (`AUDCLNT_E_DEVICE_INVALIDATED`):** Engine must zero output buffers cleanly, never panic or deadlock worker threads, and transition to recoverable `Fault` state with actionable cause text (pinned in Task 8).
- **Dynamic `SystemLoopback` self-oscillation after changing `Bus A`/`Bus B` mid-session:** Reassigning `Bus A` or `Bus B` onto an endpoint already monitored by an active `SystemLoopback` strip must auto-pause that strip and force its conflicting bus send to `false` in `MixerGraph` (pinned in Task 5 and Task 8).
- **Guitarist keyboard hotkey leak inside text inputs and React re-render leak from 60 Hz telemetry:** Typing `t`, `r`, `d`, `m`, ` `, or `1` inside the Preset Rename `<input>` must never trigger audio hotkeys, and feeding 60 Hz binary telemetry frames must cause `0` React re-renders of meter/tuner containers while still updating `data-peak-db`/`data-cents`/`aria-valuenow` (pinned in Task 12 and Task 13).

---

## File Structure

```text
AmpliTerminal/
├── Cargo.toml                                      # Workspace root: ampli-dsp, ampli-audio, src-tauri
├── .gitignore                                      # Rust target, node_modules, dist, playwright traces
├── DESIGN.md                                       # Approved UI spec (existing)
├── planning.md                                     # This plan
├── docs/superpowers/specs/2026-11-28-ampliterminal-design.md
├── crates/
│   ├── ampli-dsp/
│   │   ├── Cargo.toml                              # realfft, rtrb
│   │   └── src/
│   │       ├── lib.rs                              # Public crate exports & DSP version/constants
│   │       ├── util.rs                             # dB helpers, flush_denormal, sanitize_finite, OnePoleSmoother, Biquad
│   │       ├── params.rs                           # ParamTarget, ModuleId, AmpModel, OversamplingFactor, RigParams
│   │       ├── input.rs                            # InputConditioner (Gain, Phase, Hi-Z Bright EQ, Adaptive Noise Gate)
│   │       ├── tuner.rs                            # YinTuner (60..1200 Hz, note, midi, cents)
│   │       ├── stomps.rs                           # Compressor, Overdrive, Distortion
│   │       ├── oversample.rs                       # PolyphaseAllpassIir2x / 4x (HIIR minimum-phase)
│   │       ├── amp.rs                              # AmpHead (Clean, Crunch, HighGain + TMB Tone Stack + Presence)
│   │       ├── cab_ir.rs                           # ZeroLatencyConvolver (P=128 FIR head + FFT tail), min-phase cepstrum, 3 built-in IRs
│   │       ├── post_fx.rs                          # Chorus, Delay, TapTempoTracker, StereoReverb
│   │       ├── vocal.rs                            # VocalStrip (80Hz HPF, Gate, 3-band EQ, Comp, Reverb Send)
│   │       ├── asrc.rs                             # AsrcRingBuffer (rtrb + cubic Hermite + PI clock-drift controller)
│   │       ├── rig.rs                              # GuitarRig full left-to-right chain + lock-free ParamUpdate application
│   │       └── mixer.rs                            # MixerGraph (3 fixed + up to 4 dynamic strips, Bus A/B, loopback guard, -0.3 dBFS limiter)
│   └── ampli-audio/
│       ├── Cargo.toml                              # ampli-dsp, windows, rtrb, symphonia, hound, serde, serde_json
│       ├── examples/
│       │   └── hardware_smoke.rs                   # Phase 2 live probe & Exclusive + Bus B smoke runner
│       ├── tests/
│       │   └── fixtures/telemetry_golden.bin       # Golden binary telemetry fixture shared with UI Vitest
│       └── src/
│           ├── lib.rs                              # Public exports
│           ├── telemetry.rs                        # Fixed-layout binary packet encode/decode + AtomicTelemetryHub
│           ├── config.rs                           # AudioConfig, SafetyRing, DeviceRole, config.json load/save
│           ├── devices.rs                          # Win32 IMMDeviceEnumerator, LineLevel & Virtual Bus detection, period probing
│           ├── backing.rs                          # BackingPlayer (symphonia decode thread -> rtrb, A-B loop, WSOLA speed)
│           ├── recorder.rs                         # WavRecorder (rtrb -> hound 24-bit stereo WAV disk thread)
│           ├── wasapi_io.rs                        # Win32 COM WASAPI Exclusive/Shared/Loopback + MMCSS Pro Audio RAII
│           ├── engine.rs                           # AudioEngine trait, HybridWasapiEngine, EngineState, deduplicated RTL math
│           └── mock.rs                             # MockAudioBackend (deterministic tones, simulated XRun/clip/ASRC/tuner)
├── src-tauri/
│   ├── Cargo.toml                                  # tauri v2, ampli-dsp, ampli-audio, serde, serde_json
│   ├── tauri.conf.json                             # Window min 960x640, default 1280x800, title AmpliTerminal
│   ├── build.rs                                    # tauri_build::build()
│   └── src/
│       ├── main.rs                                 # Desktop entrypoint (--mock flag support)
│       ├── lib.rs                                  # Tauri Builder, managed AppState, 60 Hz Channel<Response> telemetry emitter
│       ├── commands.rs                             # All typed #[tauri::command] handlers
│       └── presets.rs                              # 5 factory presets + %APPDATA%\AmpliTerminal\presets JSON CRUD
└── ui/
    ├── package.json                                # React 19, Vite, Tailwind v4, motion, zustand, vitest, @playwright/test
    ├── tsconfig.json                               # Strict TypeScript
    ├── vite.config.ts                              # Tauri dev port 1420 + Vitest config
    ├── playwright.config.ts                        # Chromium E2E against Vite ?mock=1
    ├── index.html                                  # <html lang="en">, title AmpliTerminal
    ├── e2e/
    │   └── ampliterminal.spec.ts                   # Playwright E2E across 1440/1280/1024/768 + Canvas hooks + a11y
    └── src/
        ├── main.tsx                                # React root + <MotionConfig reducedMotion="user">
        ├── styles/tokens.css                       # Tailwind v4 @theme + CSS custom properties from DESIGN.md + cursor/focus base
        ├── bridge/
        │   ├── types.ts                            # Mirrors Rust IPC DTOs and telemetry packet structs
        │   ├── telemetryDecoder.ts                 # Little-endian DataView decoder matching ampli-audio/telemetry.rs
        │   ├── audioBridge.ts                      # AudioBridge interface + factory (?mock=1 vs Tauri)
        │   ├── tauriBridge.ts                      # Real Tauri v2 invoke + Channel<ArrayBuffer>
        │   └── mockBridge.ts                       # Deterministic browser mock emitting real binary telemetry packets
        ├── state/
        │   ├── telemetryStore.ts                   # Non-React mutable ref store updated at 60 Hz
        │   └── appStore.ts                         # Zustand control state (engine, rig, mixer, presets, drawers, hints)
        ├── hooks/
        │   └── useHotkeys.ts                       # T, Space, M, R, D (Tap Tempo), 1-5, Escape (input-safe)
        └── components/
            ├── RotaryKnob.tsx                      # 44x44px, vertical drag, Shift fine-tune, wheel, dblclick reset flash, keyboard
            ├── ChannelFader.tsx                    # Vertical dB fader with 0 dB detent
            ├── FootswitchButton.tsx                # motion.button spring 600/32/0.8, 44px height, LED + ON/BYPASS label
            ├── CanvasMeter.tsx                     # Isolated Canvas 2D stereo peak/RMS meter + <=15Hz DOM Playwright hooks
            ├── CanvasTuner.tsx                     # Isolated Canvas 2D chromatic tuner + <=15Hz DOM Playwright hooks
            ├── TopTelemetryBar.tsx                 # 48px bar: Start/Stop, Mode Switcher + portal tooltip, Master Clock, RTL, Bus A/B, REC
            ├── SignalChainDeck.tsx                 # 9-module L->R chain, Amp Head Oversampling, 1024-1439px layoutScroll rail + jump tabs
            ├── MixerDeck.tsx                       # Fixed Guitar/Mic/Backing + dynamic +Add Line w/ ASRC micro-indicator + Bus A/B masters
            ├── PresetIrDrawer.tsx                  # AnimatePresence slide-over drawer for Presets & Custom WAV Cab IRs
            ├── AudioSettingsDrawer.tsx             # Device selectors, Safety Ring (Tight/Safe), Loopback guard hints, Direct Monitor Check
            └── App.tsx                             # Dual-workspace shell + <1024px Rig/Mixer switcher
```

---

## Phase 1: `ampli-dsp` Pure Rust Zero-Latency DSP & Mixer Core

### Task 1: Workspace Scaffold, Git Init, and Shared DSP Primitives

**Files:**
- Create: `.gitignore`
- Create: `Cargo.toml`
- Create: `crates/ampli-dsp/Cargo.toml`
- Create: `crates/ampli-dsp/src/lib.rs`
- Create: `crates/ampli-dsp/src/util.rs`
- Create: `crates/ampli-dsp/src/params.rs`
- Test: `crates/ampli-dsp/tests/util_tests.rs`

**Interfaces:**
- Consumes: none
- Produces:
  - `ampli_dsp::util::{db_to_linear(db: f32) -> f32, linear_to_db(lin: f32) -> f32, sanitize_sample(x: f32) -> f32, OnePoleSmoother, Biquad, BiquadMode}`
  - `ampli_dsp::params::{AmpModel, OversamplingFactor, ModuleId, ParamTarget, RigParams, VocalParams, MixerStripParams, ParamUpdate}`

- [ ] **Step 1: Initialize git repository and create workspace + `ampli-dsp` manifests**

Run: `git init` in `d:\Files\Project Iseng\AmpliTerminal`, write `.gitignore` (ignoring `target/`, `ui/node_modules/`, `ui/dist/`, `ui/test-results/`, `ui/playwright-report/`, `.playwright-cli/`), root `Cargo.toml` (`members = ["crates/ampli-dsp"]`, resolver `"2"`), and `crates/ampli-dsp/Cargo.toml` (`realfft = "3"`, `rtrb = "0.3"`, `serde = { version = "1", features = ["derive"] }`).

- [ ] **Step 2: Write the failing test in `crates/ampli-dsp/tests/util_tests.rs`**

```rust
use ampli_dsp::util::{db_to_linear, linear_to_db, sanitize_sample, Biquad, BiquadMode, OnePoleSmoother};

#[test]
fn sanitize_sample_flushes_non_finite_and_denormals() {
    assert_eq!(sanitize_sample(f32::NAN), 0.0);
    assert_eq!(sanitize_sample(f32::INFINITY), 0.0);
    assert_eq!(sanitize_sample(f32::NEG_INFINITY), 0.0);
    assert_eq!(sanitize_sample(1e-35_f32), 0.0);
    assert!((sanitize_sample(0.5) - 0.5).abs() < 1e-6);
}

#[test]
fn db_roundtrip_and_floor() {
    assert!((db_to_linear(0.0) - 1.0).abs() < 1e-6);
    assert!((db_to_linear(-6.0206) - 0.5).abs() < 1e-3);
    assert!(linear_to_db(0.0) <= -120.0);
}

#[test]
fn smoother_converges_without_overshoot() {
    let mut s = OnePoleSmoother::new(0.0, 10.0, 48_000.0);
    s.set_target(1.0);
    let mut last = 0.0;
    for _ in 0..2400 {
        let v = s.next();
        assert!(v >= last && v <= 1.0 + 1e-6);
        last = v;
    }
    assert!(last > 0.99);
}

#[test]
fn biquad_high_shelf_boosts_high_frequencies() {
    let mut f = Biquad::new();
    f.configure(BiquadMode::HighShelf { freq_hz: 3200.0, q: 0.7, gain_db: 4.5 }, 48_000.0);
    let mut low_energy = 0.0_f32;
    let mut high_energy = 0.0_f32;
    for i in 0..4800 {
        let s_low = (2.0 * std::f32::consts::PI * 200.0 * i as f32 / 48_000.0).sin();
        let y_low = f.process(s_low);
        if i > 1000 { low_energy += y_low * y_low; }
    }
    f.reset();
    for i in 0..4800 {
        let s_hi = (2.0 * std::f32::consts::PI * 8000.0 * i as f32 / 48_000.0).sin();
        let y_hi = f.process(s_hi);
        if i > 1000 { high_energy += y_hi * y_hi; }
    }
    assert!(high_energy > low_energy * 2.0);
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p ampli-dsp --test util_tests`
Expected: FAIL (unresolved imports / missing modules).

- [ ] **Step 4: Implement `util.rs`, `params.rs`, and `lib.rs` in `crates/ampli-dsp/src/`**

Implement RBJ Audio EQ Cookbook `Biquad` (`LowPass`, `HighPass`, `BandPass`, `Peaking`, `LowShelf`, `HighShelf`, transposed direct form II), `OnePoleSmoother::new(initial, time_ms, sample_rate)`, `sanitize_sample` (flushing `!is_finite()` and `abs() < 1e-20`), `db_to_linear`/`linear_to_db`, and all `serde`-serializable parameter structs and `ParamTarget`/`ParamUpdate` enums matching spec §5.3 and §5.4 (`AmpModel::{Clean, Crunch, HighGain}`, `OversamplingFactor::{X1, X2, X4}`, `ModuleId`, `RigParams::default()` with safe factory values).

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo test -p ampli-dsp --test util_tests`
Expected: PASS (4 passed, 0 failed).

- [ ] **Step 6: Commit**

```bash
git add .gitignore Cargo.toml crates/ampli-dsp DESIGN.md docs/superpowers/specs/2026-11-28-ampliterminal-design.md
git commit -m "feat(dsp): scaffold workspace and core zero-alloc dsp utilities"
```

---

### Task 2: Input Hi-Z Conditioner, Adaptive Noise Gate, YIN Chromatic Tuner, and Pre-Amp Stompboxes

**Files:**
- Create: `crates/ampli-dsp/src/input.rs`
- Create: `crates/ampli-dsp/src/tuner.rs`
- Create: `crates/ampli-dsp/src/stomps.rs`
- Modify: `crates/ampli-dsp/src/lib.rs`
- Test: `crates/ampli-dsp/tests/input_tuner_stomps_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::util::*`, `ampli_dsp::params::*`
- Produces:
  - `InputConditioner::new(sample_rate: f32)` / `process_sample(&mut self, x: f32) -> f32` / `update(&mut self, gain_db: f32, bright_eq: bool, phase_invert: bool, gate_thresh_db: f32, gate_attack_ms: f32, gate_hold_ms: f32, gate_release_ms: f32, gate_bypass: bool)`
  - `YinTuner::new(sample_rate: f32)` / `push_block(&mut self, samples: &[f32])` / `analyze(&mut self) -> TunerReading` (`freq_hz: f32, midi_note: i16, cents: f32, locked: bool`)
  - `Compressor`, `Overdrive`, `Distortion`, `StompChain` with `process_sample(&mut self, x: f32) -> f32` and click-free smoothed bypass.

- [ ] **Step 1: Write the failing tests in `crates/ampli-dsp/tests/input_tuner_stomps_tests.rs`**

```rust
use ampli_dsp::input::InputConditioner;
use ampli_dsp::stomps::{Compressor, Distortion, Overdrive};
use ampli_dsp::tuner::YinTuner;

#[test]
fn noise_gate_attenuates_below_threshold_with_hysteresis() {
    let mut cond = InputConditioner::new(48_000.0);
    cond.update(0.0, false, false, -30.0, 1.0, 10.0, 20.0, false);
    let mut quiet_out = 0.0_f32;
    for _ in 0..4800 {
        quiet_out = cond.process_sample(0.005).abs(); // ~-46 dBFS
    }
    assert!(quiet_out < 1e-4, "expected gated silence, got {quiet_out}");
    let mut loud_peak = 0.0_f32;
    for _ in 0..2400 {
        loud_peak = loud_peak.max(cond.process_sample(0.25).abs()); // ~-12 dBFS
    }
    assert!(loud_peak > 0.20, "expected open gate, got {loud_peak}");
}

#[test]
fn yin_tuner_detects_e2_and_a2_within_one_cent() {
    let sr = 48_000.0;
    for (target_hz, expected_midi) in [(82.4069_f32, 40_i16), (110.0_f32, 45_i16), (329.6276_f32, 64_i16)] {
        let mut tuner = YinTuner::new(sr);
        let buf: Vec<f32> = (0..4096)
            .map(|i| 0.5 * (2.0 * std::f32::consts::PI * target_hz * i as f32 / sr).sin())
            .collect();
        tuner.push_block(&buf);
        let r = tuner.analyze();
        assert!(r.locked, "tuner failed to lock on {target_hz} Hz");
        assert_eq!(r.midi_note, expected_midi);
        assert!(r.cents.abs() < 1.5, "cents error too large: {}", r.cents);
    }
}

#[test]
fn stompboxes_reduce_crest_or_add_harmonics_and_stay_finite() {
    let mut comp = Compressor::new(48_000.0);
    comp.set_params(-24.0, 6.0, 2.0, 60.0, 0.0, false);
    let mut od = Overdrive::new(48_000.0);
    od.set_params(0.8, 0.5, 0.7, false);
    let mut dist = Distortion::new(48_000.0);
    dist.set_params(0.85, 0.5, 0.6, false);

    let mut comp_peak = 0.0_f32;
    for i in 0..2400 {
        let s = 0.8 * (2.0 * std::f32::consts::PI * 220.0 * i as f32 / 48_000.0).sin();
        let y_c = comp.process_sample(s);
        let y_o = od.process_sample(s);
        let y_d = dist.process_sample(s);
        assert!(y_c.is_finite() && y_o.is_finite() && y_d.is_finite());
        if i > 1200 { comp_peak = comp_peak.max(y_c.abs()); }
    }
    assert!(comp_peak < 0.65, "compressor did not reduce loud peak: {comp_peak}");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-dsp --test input_tuner_stomps_tests`
Expected: FAIL (missing `input`, `tuner`, `stomps` modules).

- [ ] **Step 3: Implement `input.rs`, `tuner.rs`, and `stomps.rs`**

- `InputConditioner`: smoothed gain (`-24..+24 dB`), optional phase flip, Hi-Z Bright EQ (`+4.5 dB` HighShelf @ `3200 Hz`, Q `0.7`), and adaptive noise gate (`4 dB` open/close hysteresis, attack/hold/release envelope).
- `YinTuner`: fixed-size pre-allocated ring (`4096` samples, zero heap alloc in `push_block`) running classic YIN cumulative mean normalized difference with parabolic interpolation over `60..1200 Hz`, returning `locked = false` when RMS `< -55 dBFS` or dip > `0.15`.
- `StompChain`: VCA soft-knee `Compressor`, mid-hump `720 Hz` asymmetric soft-clip `Overdrive`, high-pass + hard-clip `Distortion`, each with smoothed wet/bypass crossfade.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-dsp --test input_tuner_stomps_tests`
Expected: PASS (3 passed).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-dsp/src/ crates/ampli-dsp/tests/input_tuner_stomps_tests.rs
git commit -m "feat(dsp): add Hi-Z input gate, YIN tuner, and preamp stompboxes"
```

---

### Task 3: Amp Head (`1x/2x/4x` Min-Phase HIIR Oversampling) & Zero-Latency Partitioned Cab IR Loader

**Files:**
- Create: `crates/ampli-dsp/src/oversample.rs`
- Create: `crates/ampli-dsp/src/amp.rs`
- Create: `crates/ampli-dsp/src/cab_ir.rs`
- Modify: `crates/ampli-dsp/src/lib.rs`
- Test: `crates/ampli-dsp/tests/amp_cab_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::util::*`, `ampli_dsp::params::{AmpModel, OversamplingFactor}`, `realfft`
- Produces:
  - `Oversampler::new()` / `process_sample<F: FnMut(f32) -> f32>(&mut self, factor: OversamplingFactor, x: f32, f: F) -> f32`
  - `AmpHead::new(sample_rate: f32)` / `set_model(&mut self, model: AmpModel)` / `set_oversampling(&mut self, factor: OversamplingFactor)` / `set_controls(&mut self, gain: f32, bass: f32, mid: f32, treble: f32, presence: f32, master: f32, bypass: bool)` / `process_sample(&mut self, x: f32) -> f32`
  - `PreparedIr::from_samples(samples: &[f32], src_rate: u32, dst_rate: u32, convert_min_phase: bool) -> PreparedIr`
  - `builtin_factory_irs(sample_rate: u32) -> [PreparedIr; 3]` (`"1x12-open-clean"`, `"4x12-vintage-british"`, `"4x12-modern-tight"`)
  - `ZeroLatencyConvolver::new(initial_ir: PreparedIr, sample_rate: f32)` / `swap_ir(&mut self, next: PreparedIr) -> Option<PreparedIr>` (returns old IR for off-thread drop, crossfades over `10 ms`) / `set_filters(&mut self, lo_cut_hz: f32, hi_cut_hz: f32, bypass: bool)` / `process_block(&mut self, input: &[f32], output: &mut [f32])`

- [ ] **Step 1: Write the failing tests in `crates/ampli-dsp/tests/amp_cab_tests.rs` (pinning Review Focus #2: `144`-frame odd chunks & zero-sample IR latency)**

```rust
use ampli_dsp::amp::AmpHead;
use ampli_dsp::cab_ir::{builtin_factory_irs, PreparedIr, ZeroLatencyConvolver};
use ampli_dsp::oversample::Oversampler;
use ampli_dsp::params::{AmpModel, OversamplingFactor};

#[test]
fn convolver_has_zero_sample_impulse_latency_across_odd_144_frame_chunks() {
    // Delta at sample 0 followed by known echo at sample 200 (spans FIR head P=128 and FFT tail)
    let mut ir = vec![0.0_f32; 512];
    ir[0] = 1.0;
    ir[200] = 0.5;
    let prepared = PreparedIr::from_samples(&ir, 48_000, 48_000, false);
    let mut conv = ZeroLatencyConvolver::new(prepared, 48_000.0);
    conv.set_filters(20.0, 20_000.0, false);

    // Feed 144-frame Realtek Exclusive blocks (NOT a multiple of 128!)
    let mut input = vec![0.0_f32; 144 * 4];
    input[0] = 1.0;
    let mut output = vec![0.0_f32; input.len()];
    for chunk_idx in 0..4 {
        let s = chunk_idx * 144;
        conv.process_block(&input[s..s + 144], &mut output[s..s + 144]);
    }
    assert!((output[0] - 1.0).abs() < 0.05, "expected 0-sample impulse at index 0, got {}", output[0]);
    assert!((output[200] - 0.5).abs() < 0.05, "expected FFT tail impulse at index 200, got {}", output[200]);
}

#[test]
fn factory_irs_are_minimum_phase_and_hotswap_without_nan_or_spike() {
    let [ir0, ir1, ir2] = builtin_factory_irs(48_000);
    assert_eq!(ir0.id, "1x12-open-clean");
    assert_eq!(ir1.id, "4x12-vintage-british");
    assert_eq!(ir2.id, "4x12-modern-tight");

    let mut conv = ZeroLatencyConvolver::new(ir0, 48_000.0);
    let inp = vec![0.25_f32; 144];
    let mut out = vec![0.0_f32; 144];
    conv.process_block(&inp, &mut out);
    let old = conv.swap_ir(ir1);
    assert!(old.is_some());
    conv.process_block(&inp, &mut out);
    assert!(out.iter().all(|v| v.is_finite() && v.abs() < 4.0));
}

#[test]
fn amp_models_and_4x_oversampling_suppress_aliasing_with_low_group_delay() {
    let mut os = Oversampler::new();
    let mut impulse_peak_idx = 0usize;
    let mut impulse_peak_val = 0.0_f32;
    for i in 0..32 {
        let x = if i == 0 { 1.0 } else { 0.0 };
        let y = os.process_sample(OversamplingFactor::X4, x, |v| v);
        if y.abs() > impulse_peak_val {
            impulse_peak_val = y.abs();
            impulse_peak_idx = i;
        }
    }
    assert!(impulse_peak_idx <= 6, "min-phase 4x oversampling group delay too high: {impulse_peak_idx}");

    for model in [AmpModel::Clean, AmpModel::Crunch, AmpModel::HighGain] {
        let mut amp = AmpHead::new(48_000.0);
        amp.set_model(model);
        amp.set_oversampling(OversamplingFactor::X4);
        amp.set_controls(0.75, 0.5, 0.55, 0.6, 0.5, 0.6, false);
        for i in 0..1024 {
            let x = 0.3 * (2.0 * std::f32::consts::PI * 330.0 * i as f32 / 48_000.0).sin();
            let y = amp.process_sample(x);
            assert!(y.is_finite());
        }
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-dsp --test amp_cab_tests`
Expected: FAIL (missing modules).

- [ ] **Step 3: Implement `oversample.rs`, `amp.rs`, and `cab_ir.rs`**

- `oversample.rs`: 2-path HIIR-style polyphase half-band all-pass IIR filter (`[a0, a1, a2]` coefficients for 2x, cascaded for 4x) with zero heap allocations.
- `amp.rs`: 3 distinct preamp topologies (`Clean` smooth soft-clip, `Crunch` 2-stage triode + inter-stage HPF, `HighGain` 4-stage cascaded asymmetric saturation + DC blocker) wrapped in `Oversampler`, followed by 3-band TMB EQ + Presence shelf + Master volume.
- `cab_ir.rs`:
  - `ZeroLatencyConvolver`: Partition size `P = 128`, FFT size `256` (`realfft`). Partition `0` runs per-sample direct FIR against a 128-sample circular history so `process_block` handles ANY slice length (`1`, `96`, `144`, `480`) with strictly **0 samples** added latency; whenever `128` input samples accumulate, an FFT partition step updates the pre-allocated overlap-add tail ring buffer (`zero` allocations inside `process_block`).
  - `PreparedIr::from_samples`: resamples if `src_rate != dst_rate`, truncates/caps at `4096` samples, peak-normalizes, and when `convert_min_phase == true` applies real-cepstrum minimum-phase folding (`FFT -> log|H| -> IFFT -> causal fold -> FFT -> exp -> IFFT`).
  - `builtin_factory_irs`: deterministically synthesizes 3 distinct speaker cabinet frequency responses (1x12 open back resonant curve, 4x12 V30 mid-bite curve, 4x12 tight low-end modern curve) converted to minimum-phase IRs.
  - `swap_ir`: stores `next` into secondary slot, starts a `10 ms` linear crossfade, and returns any previous retired `PreparedIr` for the caller to drop off the audio thread.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-dsp --test amp_cab_tests`
Expected: PASS (3 passed).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-dsp/src/ crates/ampli-dsp/tests/amp_cab_tests.rs
git commit -m "feat(dsp): add HIIR oversampled amp head and zero-latency partitioned cab IR convolver"
```

---

### Task 4: Post FX (Chorus, Tap-Tempo Delay, Stereo Reverb) and Vocal Strip

**Files:**
- Create: `crates/ampli-dsp/src/post_fx.rs`
- Create: `crates/ampli-dsp/src/vocal.rs`
- Modify: `crates/ampli-dsp/src/lib.rs`
- Test: `crates/ampli-dsp/tests/post_fx_vocal_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::util::*`
- Produces:
  - `TapTempoTracker::new()` / `tap(&mut self, now_ms: u64) -> Option<f32>` (returns averaged `delay_ms` over last 4 intervals, resets if gap `> 2500 ms`, clamped `20.0..=2000.0`)
  - `Chorus`, `Delay`, `StereoReverb`, `PostFxChain` (`process_stereo(&mut self, input: f32) -> (f32, f32)`)
  - `VocalStrip::new(sample_rate: f32)` / `process_sample(&mut self, x: f32) -> (f32, f32)` (dry processed vocal, reverb send sample)

- [ ] **Step 1: Write the failing tests in `crates/ampli-dsp/tests/post_fx_vocal_tests.rs`**

```rust
use ampli_dsp::post_fx::{Delay, PostFxChain, TapTempoTracker};
use ampli_dsp::vocal::VocalStrip;

#[test]
fn tap_tempo_averages_last_four_intervals_and_resets_after_2500ms() {
    let mut tt = TapTempoTracker::new();
    assert_eq!(tt.tap(1000), None);
    assert!((tt.tap(1500).unwrap() - 500.0).abs() < 1e-3);
    assert!((tt.tap(2000).unwrap() - 500.0).abs() < 1e-3);
    assert!((tt.tap(2500).unwrap() - 500.0).abs() < 1e-3);
    // Gap > 2500ms resets history
    assert_eq!(tt.tap(6000), None);
    assert!((tt.tap(6300).unwrap() - 300.0).abs() < 1e-3);
}

#[test]
fn delay_echoes_at_configured_time_and_clamps_feedback() {
    let mut d = Delay::new(48_000.0);
    d.set_params(100.0, 0.99, 6000.0, 0.5, false); // feedback clamped <= 0.92
    let mut out = vec![0.0_f32; 9600];
    for i in 0..out.len() {
        let x = if i == 0 { 1.0 } else { 0.0 };
        out[i] = d.process_sample(x);
    }
    assert!(out[0] > 0.45);
    assert!(out[4800].abs() > 0.15, "missing 100ms echo at sample 4800");
    assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 2.0));
}

#[test]
fn vocal_strip_removes_sub_80hz_rumble() {
    let mut vs = VocalStrip::new(48_000.0);
    vs.set_params(-60.0, 0.0, 0.0, 0.0, -12.0, 2.0, 0.2, false);
    let mut e_30hz = 0.0_f32;
    let mut e_1khz = 0.0_f32;
    for i in 0..4800 {
        let (y, _) = vs.process_sample(0.5 * (2.0 * std::f32::consts::PI * 30.0 * i as f32 / 48_000.0).sin());
        if i > 1000 { e_30hz += y * y; }
    }
    vs.reset();
    for i in 0..4800 {
        let (y, _) = vs.process_sample(0.5 * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 48_000.0).sin());
        if i > 1000 { e_1khz += y * y; }
    }
    assert!(e_1khz > e_30hz * 10.0);
    let mut post = PostFxChain::new(48_000.0);
    let (l, r) = post.process_stereo(0.3);
    assert!(l.is_finite() && r.is_finite());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-dsp --test post_fx_vocal_tests`
Expected: FAIL (missing `post_fx` and `vocal` modules).

- [ ] **Step 3: Implement `post_fx.rs` and `vocal.rs`**

- Pre-allocate `Delay` circular buffer for `2.1` seconds at `sample_rate` (zero alloc during playback), clamp feedback to `0.0..=0.92`, one-pole damping filter inside feedback loop.
- `Chorus`: stereo quadrature LFO modulated fractional delay (`3..18 ms`).
- `StereoReverb`: 4-channel Hadamard Feedback Delay Network (FDN) with prime delay lengths and damping filters (smooth, metallic-free stereo tail, zero alloc).
- `VocalStrip`: 2nd-order `80 Hz` HPF, noise gate, 3-band EQ (`120 Hz` low shelf, `1.5 kHz` peak, `8 kHz` high shelf), soft-knee compressor, and stereo reverb send scalar.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-dsp --test post_fx_vocal_tests`
Expected: PASS (3 passed).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-dsp/src/ crates/ampli-dsp/tests/post_fx_vocal_tests.rs
git commit -m "feat(dsp): add chorus, tap-tempo delay, stereo reverb, and vocal strip"
```

---

### Task 5: Lock-Free `AsrcRingBuffer`, Complete `GuitarRig`, and `MixerGraph` with Safety Limiter & Anti-Feedback Guards

**Files:**
- Create: `crates/ampli-dsp/src/asrc.rs`
- Create: `crates/ampli-dsp/src/rig.rs`
- Create: `crates/ampli-dsp/src/mixer.rs`
- Modify: `crates/ampli-dsp/src/lib.rs`
- Test: `crates/ampli-dsp/tests/asrc_mixer_safety_tests.rs`

**Interfaces:**
- Consumes: all Tasks 1–4 modules, `rtrb`
- Produces:
  - `AsrcStatus::{Master, Locked, Drift}`
  - `asrc_pair(capacity_frames: usize, target_fill_frames: f32) -> (AsrcProducer, AsrcConsumer)`
  - `AsrcProducer::push_interleaved_stereo(&mut self, samples: &[f32]) -> usize`
  - `AsrcConsumer::pull_resampled(&mut self, out_l: &mut [f32], out_r: &mut [f32]) -> AsrcTelemetry` (`ppm: f32, status: AsrcStatus, underruns: u32, overruns: u32`)
  - `GuitarRig::new(sample_rate: f32)` / `apply_update(&mut self, upd: ParamUpdate)` / `swap_ir(&mut self, ir: PreparedIr) -> Option<PreparedIr>` / `process_block(&mut self, mono_in: &[f32], out_l: &mut [f32], out_r: &mut [f32])` / `tuner_reading(&mut self) -> TunerReading`
  - `MixerInputs::guitar_only<'a>(g_l: &'a [f32], g_r: &'a [f32]) -> MixerInputs<'a>`
  - `MixerGraph::new(sample_rate: f32)` / `set_active_bus_devices(&mut self, bus_a_id: Option<&str>, bus_b_id: Option<&str>)` / `add_dynamic_strip(...)` / `remove_dynamic_strip(...)` / `mix_block(&mut self, inputs: &MixerInputs, bus_a: (&mut [f32], &mut [f32]), bus_b: (&mut [f32], &mut [f32])) -> MixerBlockMeters`

- [ ] **Step 1: Write the failing tests in `crates/ampli-dsp/tests/asrc_mixer_safety_tests.rs` (pinning Review Focus #1 & #4)**

```rust
use ampli_dsp::asrc::{asrc_pair, AsrcStatus};
use ampli_dsp::mixer::{DynamicLineKind, MixerGraph, MixerInputs, StripId, StripRouting};
use ampli_dsp::params::{AmpModel, ModuleId, ParamTarget, ParamUpdate};
use ampli_dsp::rig::GuitarRig;

#[test]
fn asrc_tracks_plus_100_ppm_clock_drift_for_ten_seconds_with_zero_dropouts() {
    let (mut prod, mut cons) = asrc_pair(4096, 288.0);
    // Prefill to target
    let pre = vec![0.0_f32; 288 * 2];
    prod.push_interleaved_stereo(&pre);

    let mut out_l = vec![0.0_f32; 144];
    let mut out_r = vec![0.0_f32; 144];
    let mut frac_acc = 0.0_f64;
    let mut last_tel = None;

    // 10 seconds @ 48 kHz = ~3333 callbacks of 144 frames; producer runs +100 ppm faster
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

    let mut mono = vec![100.0_f32; 144]; // +40 dBFS spike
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

    // Now reassign Bus A onto the same device as the loopback strip
    mixer.set_active_bus_devices(Some("dev-vm-aux"), Some("dev-voicemeeter"));
    assert!(mixer.is_strip_paused_feedback(StripId::Dynamic(id)));
    assert!(!mixer.get_routing(StripId::Dynamic(id)).send_bus_a);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-dsp --test asrc_mixer_safety_tests`
Expected: FAIL (missing `asrc`, `rig`, `mixer` modules).

- [ ] **Step 3: Implement `asrc.rs`, `rig.rs`, and `mixer.rs`**

- `asrc.rs`: `rtrb::RingBuffer::<f32>` holding interleaved stereo samples; consumer maintains fractional read phase `pos` and 4-point cubic Hermite interpolation, steered by a damped PI controller (`ratio = 1.0 + kp * err + ki * integral`, clamped to `±5000 ppm`) targeting `target_fill_frames`; reports `AsrcStatus::Drift` if `|err| > 0.75 * target_fill` or underrun/overrun occurs.
- `rig.rs`: owns `InputConditioner`, `YinTuner`, `StompChain`, `AmpHead`, `ZeroLatencyConvolver`, `PostFxChain`; processes arbitrary block sizes (`<= 2048` using pre-allocated scratch buffers, zero heap allocs).
- `mixer.rs`: manages 3 fixed strips (`Guitar`, `Mic`, `Backing`) + max 4 dynamic strips, Solo-in-place logic, constant-power Pan, `set_active_bus_devices` feedback guard (auto-pausing and disabling conflicting sends on any `SystemLoopback` strip matching active `Bus A` or `Bus B`), per-strip/bus peak & RMS metering, NaN/Inf flush, and 0-sample soft-knee brickwall safety limiter capping output strictly at `-0.3 dBFS` (`0.96605`).

- [ ] **Step 4: Run entire Phase 1 DSP test suite**

Run: `cargo test -p ampli-dsp`
Expected: PASS (all Phase 1 unit & safety tests pass).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-dsp/
git commit -m "feat(dsp): complete ASRC ring buffer, guitar rig, and anti-feedback mixer graph"
```

---

## Phase 2: `ampli-audio` Native Windows WASAPI Engine, Backing Track, Recorder & Binary Telemetry

### Task 6: Binary Telemetry Packet Schema, Atomic Hub, and Golden Fixture Export

**Files:**
- Modify: `Cargo.toml` (add `"crates/ampli-audio"` to workspace members)
- Create: `crates/ampli-audio/Cargo.toml`
- Create: `crates/ampli-audio/src/lib.rs`
- Create: `crates/ampli-audio/src/telemetry.rs`
- Test: `crates/ampli-audio/tests/telemetry_packet_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::asrc::AsrcStatus`, `ampli_dsp::tuner::TunerReading`
- Produces:
  - `TELEMETRY_MAGIC: u32 = 0x414D_5054` (`"AMPT"`)
  - `TelemetryPacket { header: TelemetryHeader, tuner: TelemetryTuner, meters: Vec<MeterEntry> }`
  - `encode_telemetry_packet(pkt: &TelemetryPacket, out: &mut Vec<u8>)` (exact layout: `32`-byte header + `16`-byte tuner + `24 * meters.len()` bytes, little-endian)
  - `decode_telemetry_packet(bytes: &[u8]) -> Result<TelemetryPacket, TelemetryDecodeError>`
  - `AtomicTelemetryHub` (lock-free atomic writer for audio thread + 60 Hz snapshot reader for emitter thread)

- [ ] **Step 1: Write the failing test in `crates/ampli-audio/tests/telemetry_packet_tests.rs`**

```rust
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
            mode: 1,          // WasapiExclusive
            engine_status: 1, // Running
            rec_active: 1,
            flags: 0b0000_0001, // tight_ring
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

    // Persist deterministic golden fixture for ui/ Vitest verification
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/telemetry_golden.bin");
    std::fs::create_dir_all(fixture_path.parent().unwrap()).unwrap();
    std::fs::write(&fixture_path, &buf).unwrap();
    assert_eq!(std::fs::read(&fixture_path).unwrap(), buf);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-audio --test telemetry_packet_tests`
Expected: FAIL (missing `ampli-audio` crate / `telemetry` module).

- [ ] **Step 3: Implement `crates/ampli-audio/Cargo.toml` and `src/telemetry.rs`**

Add `windows` (`0.58`, features: `Win32_Foundation`, `Win32_System_Com`, `Win32_System_Com_StructuredStorage`, `Win32_System_Threading`, `Win32_System_Variant`, `Win32_Media_Audio`, `Win32_Media_KernelStreaming`, `Win32_Media_Multimedia`, `Win32_Devices_FunctionDiscovery`, `Win32_UI_Shell_PropertiesSystem`), `rtrb`, `symphonia` (features `mp3`, `wav`, `flac`, `pcm`), `hound`, `serde`, `serde_json`, `ampli-dsp`. Implement exact fixed-endian encoder/decoder and lock-free `AtomicTelemetryHub` using `AtomicU32` bit-packed `f32` loads/stores (`Ordering::Relaxed`).

- [ ] **Step 4: Run test to verify it passes and generates golden fixture**

Run: `cargo test -p ampli-audio --test telemetry_packet_tests`
Expected: PASS and `crates/ampli-audio/tests/fixtures/telemetry_golden.bin` written (96 bytes).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml crates/ampli-audio/
git commit -m "feat(audio): add binary telemetry packet schema, atomic hub, and golden fixture"
```

---

### Task 7: Device Enumerator, Config Persistence, Backing Track Player (`symphonia`), and WAV Recorder (`hound`)

**Files:**
- Create: `crates/ampli-audio/src/config.rs`
- Create: `crates/ampli-audio/src/devices.rs`
- Create: `crates/ampli-audio/src/backing.rs`
- Create: `crates/ampli-audio/src/recorder.rs`
- Modify: `crates/ampli-audio/src/lib.rs`
- Test: `crates/ampli-audio/tests/config_backing_recorder_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::util::*`, `rtrb`, `symphonia`, `hound`, `windows`
- Produces:
  - `AudioConfig`, `AudioMode::{WasapiExclusive, MultiAppShared}`, `SafetyRing::{Tight, Safe}`, `BusId::{BusA, BusB}`, `load_config(path) -> Option<AudioConfig>`, `save_config(path, &AudioConfig) -> Result<(), String>`
  - `DeviceInfo`, `DeviceCatalog`, `enumerate_audio_devices() -> Result<DeviceCatalog, String>` (detects `is_line_in`, `is_virtual_bus`, `excl_min_ms`, `shared_min_frames`, `shared_raw_min_frames`)
  - `BackingPlayer::new(engine_sr: u32)` / `load_file(&mut self, path: &Path)` / `play()` / `pause()` / `seek(sec: f32)` / `set_loop(a: Option<f32>, b: Option<f32>)` / `set_speed(rate: f32)` / `pull_audio(&mut self, out_l: &mut [f32], out_r: &mut [f32])`
  - `WavRecorder::start(path: &Path, sample_rate: u32)` / `push_audio(&mut self, l: &[f32], r: &[f32])` / `stop(self) -> Result<RecorderSummary, String>`

- [ ] **Step 1: Write the failing tests in `crates/ampli-audio/tests/config_backing_recorder_tests.rs`**

```rust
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
    let block_l: Vec<f32> = (0..144).map(|i| 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin()).collect();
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
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-audio --test config_backing_recorder_tests`
Expected: FAIL (missing modules).

- [ ] **Step 3: Implement `config.rs`, `devices.rs`, `backing.rs`, and `recorder.rs`**

- `devices.rs`: enumerates active `eRender` and `eCapture` endpoints via `IMMDeviceEnumerator`, queries `PKEY_Device_FriendlyName`, `PKEY_AudioEndpoint_FormFactor` (`LineLevel = 4`), detects Virtual Bus endpoints by friendly name (`Voicemeeter`, `VB-Audio`, `CABLE Input`), and probes `GetDevicePeriod` + `IAudioClient3::GetSharedModeEnginePeriod` (Default & RAW).
- `backing.rs`: decodes MP3/WAV/FLAC via `symphonia` on a worker thread, converts sample rate when needed, applies A-B loop and `0.50x..1.50x` WSOLA time-stretch, and pushes stereo frames into a `4096`-frame lock-free `rtrb`.
- `recorder.rs`: drains a `32768`-frame `rtrb` on a background disk thread writing 24-bit stereo WAV via `hound`, incrementing `AtomicU64` `dropped_frames` if ring fills rather than ever blocking `push_audio`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-audio --test config_backing_recorder_tests`
Expected: PASS (3 passed, including real Windows endpoint enumeration on this PC).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-audio/src/ crates/ampli-audio/tests/config_backing_recorder_tests.rs
git commit -m "feat(audio): add WASAPI device enumerator, config persistence, backing player, and WAV recorder"
```

---

### Task 8: Hybrid WASAPI Engine (`wasapi_io.rs`, `engine.rs`) and Deterministic `MockAudioBackend`

**Files:**
- Create: `crates/ampli-audio/src/wasapi_io.rs`
- Create: `crates/ampli-audio/src/engine.rs`
- Create: `crates/ampli-audio/src/mock.rs`
- Modify: `crates/ampli-audio/src/lib.rs`
- Test: `crates/ampli-audio/tests/engine_lifecycle_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::{GuitarRig, MixerGraph, AsrcProducer, AsrcConsumer}`, `ampli_audio::{config, devices, backing, recorder, telemetry}`
- Produces:
  - `EngineStatus::{Idle, Running, Fault}`
  - `EngineFault { code: String, message: String, recoverable: bool }`
  - `EngineStateSnapshot` (serializable DTO for Tauri IPC: status, fault, mode, safety_ring, master_clock_label, sample_rate, buffer_frames, estimated_rtl_ms, active_devices, mixer_strips, recording_active)
  - `compute_honest_rtl_ms(capture_period_ms: f32, render_period_ms: f32, safety_ring_ms: f32, cap_stream_latency_ms: f32, ren_stream_latency_ms: f32) -> f32`
  - `trait AudioEngine: Send` (`state()`, `start()`, `stop()`, `apply_config()`, `send_param()`, `load_ir()`, `add_line()`, `remove_line()`, `backing_cmd()`, `toggle_record()`, `reset_counters()`, `telemetry_hub()`)
  - `HybridWasapiEngine::new(config_path: PathBuf)`
  - `MockAudioBackend::new()` (with test helpers `inject_fault(code, msg)` and `trigger_xrun_and_clip()`)

- [ ] **Step 1: Write the failing tests in `crates/ampli-audio/tests/engine_lifecycle_tests.rs` (pinning Review Focus #3 & #4 and RTL deduplication)**

```rust
use ampli_audio::config::{AudioConfig, AudioMode, SafetyRing};
use ampli_audio::engine::{compute_honest_rtl_ms, AudioEngine, EngineStatus};
use ampli_audio::mock::MockAudioBackend;
use ampli_dsp::mixer::DynamicLineKind;

#[test]
fn honest_rtl_deduplicates_stream_latency_and_matches_tight_vs_safe_math() {
    // Realtek ALC897 Exclusive: 3.0ms cap, 3.0ms ren; driver GetStreamLatency reports 3.0ms (equal to DMA period)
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
    // Add loopback on separate endpoint + verify bus_a/bus_b conflict rejected
    assert!(eng.add_line(DynamicLineKind::SystemLoopback, "mock-spk-a".into()).is_err());
    let aux_id = eng.add_line(DynamicLineKind::SystemLoopback, "mock-vm-aux".into()).unwrap();

    // Switch to Exclusive: Bus B stays active on separate virtual device; non-conflicting AUX stays active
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
    // Recovery restart succeeds cleanly
    eng.start().unwrap();
    assert_eq!(eng.state().status, EngineStatus::Running);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-audio --test engine_lifecycle_tests`
Expected: FAIL (missing `wasapi_io`, `engine`, `mock`).

- [ ] **Step 3: Implement `wasapi_io.rs`, `engine.rs`, and `mock.rs`**

- `wasapi_io.rs`:
  - `MmcssGuard` (`AvSetMmThreadCharacteristicsW(w!("Pro Audio"))` + `AvSetMmThreadPriority(AVRT_PRIORITY_CRITICAL)` + RAII `Drop`).
  - `open_exclusive_stream`: negotiates `48 kHz 24/32-bit WAVEFORMATEXTENSIBLE` -> `48 kHz 16-bit PCM` -> `44.1 kHz`, handles `AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED` exact retry protocol, creates Win32 event handle (`CreateEventW`), calls `SetEventHandle`.
  - `open_shared_low_latency_stream`: `IAudioClient3::GetSharedModeEnginePeriod` -> tries `AUDCLNT_STREAMOPTIONS_RAW` -> `InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, min_period, ...)`.
  - `open_loopback_stream`: `AUDCLNT_STREAMFLAGS_LOOPBACK` on a non-Bus-A/non-Bus-B render endpoint.
- `engine.rs`:
  - `HybridWasapiEngine`: implements the exact Hybrid Multi-Mode matrix (Exclusive `Bus A` + `Guitar` at `MinimumDevicePeriod` with `Tight 0.5x` / `Safe 1.0x` prefill ring; concurrent Shared `IAudioClient3` `USB Mic` and `Bus B` decoupled via `AsrcRingBuffer`; `MultiAppShared` mode; off-thread GC channel dropping retired `PreparedIr` structs so the audio thread never calls `drop()`; catch `AUDCLNT_E_DEVICE_IN_USE` / `AUDCLNT_E_DEVICE_INVALIDATED` -> zero buffers + `EngineStatus::Fault`).
  - `compute_honest_rtl_ms`: deduplicates `GetStreamLatency()` against DMA period and adds `1.5 ms` hardware floor.
- `mock.rs`: deterministic timer thread running `GuitarRig` + `MixerGraph` + `AtomicTelemetryHub` with synthetic `E2`/`A2` guitar signal, mic sine, and fault/XRun injectors.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-audio --test engine_lifecycle_tests`
Expected: PASS (3 passed).

- [ ] **Step 5: Commit**

```bash
git add crates/ampli-audio/src/ crates/ampli-audio/tests/engine_lifecycle_tests.rs
git commit -m "feat(audio): implement hybrid WASAPI engine, MMCSS, deduplicated RTL, and mock backend"
```

---

### Task 9: Phase 2 Live Hardware Smoke Harness (Realtek ALC897 + USB Mic + Voicemeeter Bus B)

**Files:**
- Create: `crates/ampli-audio/examples/hardware_smoke.rs`

**Interfaces:**
- Consumes: `ampli_audio::{devices::enumerate_audio_devices, engine::HybridWasapiEngine, config::{AudioConfig, AudioMode, SafetyRing}}`
- Produces: runnable smoke binary printing actual negotiated Exclusive/Shared periods, Master Clock, honest RTL (`Tight` & `Safe`), 2-second live run XRun count, and USB Mic ASRC ppm.

- [ ] **Step 1: Write `crates/ampli-audio/examples/hardware_smoke.rs`**

CLI example that enumerates real Windows endpoints, selects Realtek `Line In` + Realtek `Speakers` + `USB PnP` Mic + `Voicemeeter Input` (when present), starts `HybridWasapiEngine` for `2 seconds` in `WasapiExclusive` (`Tight 0.5x`) with guitar output muted/safe-gain (`-60 dB` monitor during automated check so it never emits loud noise), prints actual negotiated `sample_rate`, `buffer_frames`, `estimated_rtl_ms`, `cpu_dsp_pct`, `xrun_count`, and `asrc_ppm`, then stops cleanly and exits non-zero if `status != Running` or `xrun_count > 2`.

- [ ] **Step 2: Run the live hardware smoke test on this machine**

Run: `cargo run -p ampli-audio --example hardware_smoke`
Expected: PASS (exit code `0`, prints `Line In` + `Speakers` negotiated at `48000 Hz / 144f`, `estimated_rtl_ms ~ 9.0 ms`, `xrun_count = 0`, clean stop).

- [ ] **Step 3: Commit**

```bash
git add crates/ampli-audio/examples/hardware_smoke.rs
git commit -m "test(audio): add live Windows WASAPI hardware smoke verification harness"
```

---

## Phase 3: Tauri v2 Bridge & `ui/` Studio Interface

### Task 10: Tauri v2 Shell, Typed IPC Commands, 60 Hz Binary `Channel<Response>`, and Preset Persistence

**Files:**
- Modify: `Cargo.toml` (add `"src-tauri"` to workspace members)
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/presets.rs`
- Create: `src-tauri/src/commands.rs`
- Test: `src-tauri/tests/presets_and_ipc_tests.rs`

**Interfaces:**
- Consumes: `ampli_dsp::*`, `ampli_audio::*`, `tauri` v2 (`tauri::ipc::{Channel, Response}`)
- Produces:
  - `src-tauri/Cargo.toml` package `name = "ampli-terminal"` with `[lib] name = "ampli_terminal_lib"`
  - 5 built-in factory presets (`1: Clean Sparkle`, `2: Edge of Breakup`, `3: Classic Crunch`, `4: Modern High-Gain`, `5: Ambient Lead`) + JSON CRUD in `%APPDATA%\AmpliTerminal\presets\`
  - Tauri IPC commands: `list_audio_devices`, `get_engine_state`, `start_engine`, `stop_engine`, `set_audio_config`, `set_param`, `toggle_bypass`, `set_amp_model`, `set_oversampling`, `load_cab_ir`, `mixer_add_line`, `mixer_remove_line`, `mixer_set_channel`, `backing_load`, `backing_transport`, `backing_set_loop`, `backing_set_speed`, `recorder_toggle`, `preset_list`, `preset_load`, `preset_save`, `preset_delete`, `reset_clip_xrun_counters`, `subscribe_telemetry(on_telemetry: Channel<Response>)`

- [ ] **Step 1: Write the failing test in `src-tauri/tests/presets_and_ipc_tests.rs`**

```rust
use ampli_terminal_lib::presets::{factory_presets, PresetStore};

#[test]
fn factory_presets_ship_five_distinct_rigs_and_user_crud_persists() {
    let factories = factory_presets();
    assert_eq!(factories.len(), 5);
    assert_eq!(factories[0].name, "Clean Sparkle");
    assert_eq!(factories[3].name, "Modern High-Gain");

    let dir = std::env::temp_dir().join("ampliterminal_presets_test");
    let _ = std::fs::remove_dir_all(&dir);
    let store = PresetStore::new(dir);
    let mut custom = factories[2].clone();
    custom.id = "user-test-1".into();
    custom.name = "My Crunch".into();
    custom.factory = false;
    store.save(&custom).unwrap();
    let all = store.list().unwrap();
    assert_eq!(all.len(), 6);
    store.delete("user-test-1").unwrap();
    assert_eq!(store.list().unwrap().len(), 5);
    // Factory preset cannot be deleted
    assert!(store.delete(&factories[0].id).is_err());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p ampli-terminal --test presets_and_ipc_tests`
Expected: FAIL (missing `src-tauri` crate).

- [ ] **Step 3: Implement `src-tauri/` crate, presets, commands, and 60 Hz binary `Channel<Response>` emitter**

- `subscribe_telemetry` spawns an async task ticking every `16 ms` (~60 Hz), snapshotting `AtomicTelemetryHub`, encoding via `encode_telemetry_packet` into a reused `Vec<u8>` buffer, and pushing `tauri::ipc::Response::new(packet)` over `Channel<Response>` (exiting cleanly on channel close; zero `serde_json` on hot telemetry).
- `tauri.conf.json`: `devUrl: "http://localhost:1420"`, `frontendDist: "../ui/dist"`, window `width: 1280, height: 800, minWidth: 960, minHeight: 640`, dark background `#08090B` to prevent white flash on launch.
- `main.rs`: supports `--mock` flag selecting `MockAudioBackend` instead of `HybridWasapiEngine`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p ampli-terminal --test presets_and_ipc_tests && cargo check --workspace`
Expected: PASS (all workspace crates compile cleanly on `x86_64-pc-windows-msvc`).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml src-tauri/
git commit -m "feat(tauri): add Tauri v2 IPC commands, 60Hz binary telemetry channel, and preset store"
```

---

### Task 11: Frontend Scaffold (`ui/`), `DESIGN.md` Tokens, `AudioBridge`, and Binary `DataView` `TelemetryStore`

**Files:**
- Create: `ui/package.json`
- Create: `ui/tsconfig.json`
- Create: `ui/vite.config.ts`
- Create: `ui/index.html`
- Create: `ui/src/styles/tokens.css`
- Create: `ui/src/bridge/types.ts`
- Create: `ui/src/bridge/telemetryDecoder.ts`
- Create: `ui/src/bridge/audioBridge.ts`
- Create: `ui/src/bridge/tauriBridge.ts`
- Create: `ui/src/bridge/mockBridge.ts`
- Create: `ui/src/state/telemetryStore.ts`
- Create: `ui/src/state/appStore.ts`
- Test: `ui/src/bridge/__tests__/telemetryDecoder.test.ts`

**Interfaces:**
- Consumes: `crates/ampli-audio/tests/fixtures/telemetry_golden.bin`, `DESIGN.md` tokens, `@tauri-apps/api/core` (`invoke`, `Channel`)
- Produces:
  - `decodeTelemetryPacket(buffer: ArrayBuffer): TelemetryPacket`
  - `AudioBridge` interface + `createAudioBridge(): AudioBridge` (`?mock=1` or non-Tauri browser -> `MockBrowserBridge`, desktop WebView2 -> `TauriBridge`)
  - `telemetryStore` (mutable non-React ref store with `updateFromBuffer(buf: ArrayBuffer)` and `current: TelemetryPacket | null`)
  - `useAppStore` (Zustand control state for engine, rig, mixer, presets, drawers, hints)

- [ ] **Step 1: Scaffold `ui/` dependencies (`package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`) and write `ui/src/styles/tokens.css`**

Install `react`, `react-dom`, `motion`, `zustand`, `@tauri-apps/api`, `tailwindcss` v4, `@tailwindcss/vite`, `typescript`, `vitest`, `@testing-library/react`, `jsdom`. Populate `ui/src/styles/tokens.css` with exact `@theme` tokens copied verbatim from `DESIGN.md` (`#08090B`, `#101114`, `#17181C`, `#1F2127`, `#282A30`, `#3A3D46`, `#F4F4F5`, `#A1A3AB`, `#8B8E98`, `#F59E0B`, `#34D399`, `#F87171`), base `cursor: pointer` on enabled interactive elements, `cursor: not-allowed` on disabled controls, `:focus-visible { outline: 2px solid var(--color-primary); outline-offset: 2px; }`, and `.tabular-nums { font-variant-numeric: tabular-nums; }`.

- [ ] **Step 2: Write the failing Vitest test in `ui/src/bridge/__tests__/telemetryDecoder.test.ts`**

```typescript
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
```

- [ ] **Step 3: Run Vitest to verify it fails**

Run: `npm --prefix ui test -- --run`
Expected: FAIL (missing `telemetryDecoder.ts`).

- [ ] **Step 4: Implement `bridge/*` and `state/*` modules**

Implement `telemetryDecoder.ts` (`DataView` little-endian parser matching `crates/ampli-audio/src/telemetry.rs`), `tauriBridge.ts` (`Channel<ArrayBuffer>`), `mockBridge.ts` (emits real binary packets matching exact Rust layout at 60 Hz with toggleable Exclusive/Multi-App, realistic Realtek 144f / 480f behavior, loopback guard enforcement, and simulated E2 tuner + VU levels), `telemetryStore.ts` (plain JS object + subscriber-free ref access so meters never trigger React renders), and `appStore.ts`.

- [ ] **Step 5: Run Vitest to verify it passes**

Run: `npm --prefix ui test -- --run`
Expected: PASS (Rust-to-TS binary telemetry golden lock verified).

- [ ] **Step 6: Commit**

```bash
git add ui/
git commit -m "feat(ui): scaffold React/Tailwind v4 tokens, AudioBridge, and binary telemetry decoder"
```

---

### Task 12: Tactile Hardware Controls, Isolated Canvas 2D Meters/Tuner, and Persistent Top Telemetry Bar

**Files:**
- Create: `ui/src/components/RotaryKnob.tsx`
- Create: `ui/src/components/ChannelFader.tsx`
- Create: `ui/src/components/FootswitchButton.tsx`
- Create: `ui/src/components/CanvasMeter.tsx`
- Create: `ui/src/components/CanvasTuner.tsx`
- Create: `ui/src/components/TopTelemetryBar.tsx`
- Test: `ui/src/components/__tests__/controls_and_metering.test.tsx`

**Interfaces:**
- Consumes: `ui/src/state/telemetryStore.ts`, `ui/src/state/appStore.ts`, `motion/react`, `DESIGN.md` tokens
- Produces:
  - `RotaryKnob` (`min`, `max`, `value`, `defaultValue`, `step`, `unit`, `label`, `onChange`, `disabled`): min `44x44px`, vertical drag (`150px` full sweep, `Shift+drag` `750px`), wheel, double-click reset w/ `250ms` in-situ flash, keyboard `Arrow/Home/End/Enter`, `role="slider"`
  - `ChannelFader` (`valueDb`, `onChange`): vertical `-60..+12 dB`, `0 dB` detent, double-click reset to `0.0 dB`
  - `FootswitchButton` (`active`, `label`, `onToggle`): `motion.button`, `whileTap={{ scale: 0.96, y: 1 }}`, spring `stiffness: 600, damping: 32, mass: 0.8`, `propagate={{ tap: false }}`, min `44px` height, solid LED + explicit `ON`/`BYPASS` text
  - `CanvasMeter` (`channelId`, `stripHash`, `label`): isolated `<canvas>` 2D + imperative `ref.current.setAttribute` (`<= 15 Hz`) setting `data-testid="meter-<channelId>"`, `role="meter"`, `aria-valuenow`, `data-peak-db`, `data-rms-db`, `data-clipped`
  - `CanvasTuner`: isolated `<canvas>` 2D + imperative `data-testid="tuner-display"`, `role="status"`, `aria-valuenow`, `data-note`, `data-cents`, `data-freq-hz`
  - `TopTelemetryBar`: fixed `48px`, Start/Stop Audio, Preset trigger, Tuner (`T`), `WASAPI Exclusive` vs `Multi-App` `<LayoutGroup>` `layoutId` pill (`visualDuration: 0.18, bounce: 0.08`) + portal-anchored honest `role="tooltip"`, Master Clock, Sample Rate/Buffer, RTL (`ms`), CPU (`%`), clickable Clip/XRun counter, Bus A/B indicators, `REC WAV` (`R`), Settings trigger

- [ ] **Step 1: Write the failing component tests in `ui/src/components/__tests__/controls_and_metering.test.tsx` (pinning Review Focus #5: zero React re-renders during telemetry)**

```tsx
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CanvasMeter } from "../CanvasMeter";
import { RotaryKnob } from "../RotaryKnob";
import { telemetryStore } from "../../state/telemetryStore";

describe("RotaryKnob ergonomics and CanvasMeter isolation", () => {
  it("supports Shift+drag fine-tune, wheel, keyboard arrows, and double-click reset", () => {
    const onChange = vi.fn();
    render(<RotaryKnob label="Gain" min={0} max={10} defaultValue={5} value={5} step={0.5} onChange={onChange} />);
    const slider = screen.getByRole("slider", { name: "Gain" });
    fireEvent.keyDown(slider, { key: "ArrowUp" });
    expect(onChange).toHaveBeenLastCalledWith(5.5);
    fireEvent.doubleClick(slider);
    expect(onChange).toHaveBeenLastCalledWith(5);
  });

  it("updates CanvasMeter DOM attributes imperatively with zero React re-renders", () => {
    let renders = 0;
    function Harness() {
      renders += 1;
      return <CanvasMeter channelId="guitar" stripHash={1} label="Guitar Meter" />;
    }
    render(<Harness />);
    expect(renders).toBe(1);
    for (let i = 0; i < 60; i++) {
      telemetryStore.setMockPeak(1, -12.4 + i * 0.05);
    }
    telemetryStore.flushDomHooksNow();
    expect(renders).toBe(1); // Strictly zero React re-renders!
    const el = screen.getByTestId("meter-guitar");
    expect(el).toHaveAttribute("role", "meter");
    expect(el).toHaveAttribute("data-peak-db", "-9.5");
  });
});
```

- [ ] **Step 2: Run Vitest to verify it fails**

Run: `npm --prefix ui test -- --run`
Expected: FAIL (missing component files).

- [ ] **Step 3: Implement all 6 components in `ui/src/components/`**

Follow `DESIGN.md` verbatim: zero glow halos, bespoke clean rotary SVG dial + tick mark (no Lucide default slop), portal-anchored `TopTelemetryBar` mode tooltip explaining Exclusive speaker lock + concurrent Bus B/USB Mic vs Multi-App OEM Realtek 480f lock, and `--` telemetry display when engine status is `Idle`.

- [ ] **Step 4: Run Vitest to verify it passes**

Run: `npm --prefix ui test -- --run`
Expected: PASS (all unit + zero-rerender tests pass).

- [ ] **Step 5: Commit**

```bash
git add ui/src/components/
git commit -m "feat(ui): build tactile hardware controls, isolated Canvas 2D meters, and top telemetry bar"
```

---

### Task 13: Dual-Workspace Rig, Dynamic Multi-Line Mixer, Drawers, Hotkeys, and Playwright E2E Suite

**Files:**
- Create: `ui/src/components/SignalChainDeck.tsx`
- Create: `ui/src/components/MixerDeck.tsx`
- Create: `ui/src/components/PresetIrDrawer.tsx`
- Create: `ui/src/components/AudioSettingsDrawer.tsx`
- Create: `ui/src/hooks/useHotkeys.ts`
- Create: `ui/src/App.tsx`
- Create: `ui/src/main.tsx`
- Create: `ui/playwright.config.ts`
- Create: `ui/e2e/ampliterminal.spec.ts`

**Interfaces:**
- Consumes: Task 11–12 modules, `motion/react` (`AnimatePresence`, `LayoutGroup`, `MotionConfig`)
- Produces: complete runnable AmpliTerminal UI matching every rule in `DESIGN.md` + deterministic Playwright E2E verification suite

- [ ] **Step 1: Implement `useHotkeys.ts`, `SignalChainDeck.tsx`, `MixerDeck.tsx`, `PresetIrDrawer.tsx`, `AudioSettingsDrawer.tsx`, `App.tsx`, and `main.tsx`**

Pin all spec and `DESIGN.md` details:
- `useHotkeys.ts`: binds `T` (Tuner), `Space` (Backing Track Play/Pause), `M` (Mic Mute), `R` (`REC WAV`), `D` (Tap Tempo Delay, averaging last 4 taps / resetting > `2500ms`), `1`..`5` (Presets 1..5), `Escape` (close drawer/popover), **strictly ignored** whenever `event.target` is `<input>`, `<textarea>`, `<select>`, or `[contenteditable="true"]`.
- `SignalChainDeck.tsx`: all 9 modules strictly left-to-right (`Input Hi-Z & Gate` with dismissible `Direct Monitor Check` hint, `Compressor`, `Overdrive`, `Distortion`, `Amp Head` with `Clean`/`Crunch`/`High-Gain` + `Oversampling 1x/2x/4x` selector + 6 knobs, `Cab IR` with built-in/custom WAV trigger + Lo-Cut/Hi-Cut, `Chorus`, `Delay` with `TAP` button, `Reverb`). At `1024px–1439px`, internal `overflow-x: auto` rack rail with `layoutScroll`, edge scroll cues, and stage-jump tabs (`Input` / `Stomp` / `Amp` / `Cab` / `Post`) enforcing `min-width: 112px` pedal / `288px` Amp Head and `>= 44px x 44px` knob hit targets.
- `MixerDeck.tsx`: fixed `Guitar`, `Mic` (inline vocal EQ/Gate/Comp popover), `Backing Track` (load/play/pause/A-B loop/speed), dynamic `+ Add Line` strips (`HardwareCapture` / `SystemLoopback`) with monospace `ASRC` status micro-indicator (`MASTER` / `ASRC OK` / `ASRC ±ppm` / `ASRC DRIFT`) and `PAUSED (EXCL)` badge, right-pinned `Bus A` & `Bus B` masters + `REC WAV` timecode.
- `PresetIrDrawer.tsx` & `AudioSettingsDrawer.tsx`: `<AnimatePresence initial={false}>` (`x`/`opacity`, `visualDuration: 0.22, bounce: 0`), `Safety Ring (Tight 0.5x / Safe 1.0x)` selector, re-openable `Direct Monitor Check`, active Bus A/B loopback exclusion labels, and honest empty/loading/error states.
- `App.tsx`: dual-workspace shell (`100vh`, zero outer scroll), `< 1024px` Rig/Mixer deck switcher.

- [ ] **Step 2: Write `ui/playwright.config.ts` and the comprehensive E2E test suite `ui/e2e/ampliterminal.spec.ts` (pinning Review Focus #5)**

```typescript
import { expect, test } from "@playwright/test";

const VIEWPORTS = [
  { name: "wide-1440", width: 1440, height: 900 },
  { name: "desktop-1280", width: 1280, height: 800 },
  { name: "compact-1024", width: 1024, height: 768 },
  { name: "narrow-768", width: 768, height: 900 },
];

for (const vp of VIEWPORTS) {
  test(`layout, overflow, and 44px knob hit targets hold at ${vp.name}`, async ({ page }) => {
    await page.setViewportSize({ width: vp.width, height: vp.height });
    await page.goto("/?mock=1");
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    expect(overflow).toBe(false);

    const knob = page.getByRole("slider", { name: "Gain" });
    const box = await knob.boundingBox();
    expect(box!.width).toBeGreaterThanOrEqual(44);
    expect(box!.height).toBeGreaterThanOrEqual(44);
  });
}

test("deterministic Canvas 2D telemetry hooks, mode honesty, and input-safe hotkeys", async ({ page }) => {
  const consoleErrors: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") consoleErrors.push(msg.text());
  });
  page.on("pageerror", (err) => consoleErrors.push(err.message));

  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/?mock=1");

  // First-run boots Idle
  await expect(page.getByTestId("engine-status-badge")).toContainText("IDLE");
  await page.getByTestId("engine-power-btn").click();
  await expect(page.getByTestId("engine-status-badge")).toContainText("EXCL");

  // Canvas 2D meter & tuner expose deterministic numeric attributes
  await page.keyboard.press("t");
  const meter = page.getByTestId("meter-guitar");
  const tuner = page.getByTestId("tuner-display");
  await expect(meter).toHaveAttribute("data-peak-db", /^-?\d+\.\d+$/);
  await expect(tuner).toHaveAttribute("data-cents", /^-?\d+\.\d+$/);

  // Mode switcher tooltip explains Exclusive lock & Multi-App Realtek trade-off
  await page.getByTestId("audio-mode-switch").hover();
  await expect(page.getByRole("tooltip")).toContainText("Realtek");

  // Review Focus #5: typing hotkeys in Preset Rename input never triggers audio actions
  await page.getByTestId("open-preset-drawer").click();
  const input = page.getByLabel("Preset name");
  await input.fill("trdm 1");
  await expect(input).toHaveValue("trdm 1");
  await expect(page.getByTestId("rec-wav-btn")).not.toHaveAttribute("aria-pressed", "true");
  expect(consoleErrors).toEqual([]);
});
```

- [ ] **Step 3: Run TypeScript typecheck, Vitest, Vite production build, and Playwright E2E**

Run: `npm --prefix ui run build && npm --prefix ui test -- --run && npx --prefix ui playwright test`
Expected: PASS (0 TypeScript errors, all Vitest tests pass, all Playwright tests pass across `1440`, `1280`, `1024`, `768` viewports with 0 console errors).

- [ ] **Step 4: Commit**

```bash
git add ui/
git commit -m "feat(ui): complete dual-workspace rig, dynamic mixer, drawers, hotkeys, and Playwright E2E"
```

---

## Phase 4: Full Desktop Packaging, Live Hardware Audit, and Quality Gates

### Task 14: Tauri Desktop Build, Live Realtek ALC897 + Voicemeeter Audit, `impeccable detect`, and `antislop` Delivery Gate

**Files:**
- Verify: entire repository (no new product files unless fixing defects surfaced by audit)
- Create: `docs/verification/2026-11-28-audit-report.md` (recorded evidence of live hardware telemetry, click-through verification, `impeccable detect`, and `antislop` Delivery Gate)

**Interfaces:**
- Consumes: Phases 1–3 complete build artifacts
- Produces: verified portable Windows Tauri v2 executable + recorded hardware/UI verification evidence

- [ ] **Step 1: Run full Rust workspace tests and build portable Tauri desktop binary**

Run: `cargo test --workspace && npm --prefix ui run tauri build`
Expected: PASS (zero warnings/errors on critical audio paths, portable `.exe` produced under `target/release/`).

- [ ] **Step 2: Run Impeccable mechanical design detector and verify all `DESIGN.md` / `antislop` rules**

Run: `C:\Users\Administrator\.gemini\config\skills\impeccable\scripts\impeccable.cmd detect --json ui/src`
Expected: zero unresolved hard-gate violations; fix any reported findings directly in source (never via patch scripts, R-33) and re-run Playwright E2E + `npm --prefix ui run build`.

- [ ] **Step 3: Run live desktop audit on target PC (Realtek ALC897 + USB Mic + Voicemeeter VAIO)**

Verify manually & programmatically with the built app:
1. Cold start with clean config -> boots `Idle` (`--` telemetry, zero speaker hijack).
2. Select `Line In (Realtek)` + `Speakers (Realtek)` + `USB PnP` Mic + `Voicemeeter Input` (Bus B) -> click `Start Audio` in `WASAPI Exclusive` (`Tight 0.5x`) -> confirm `48 kHz / 144f`, honest RTL `~9.0 ms`, `USB Mic` ASRC `LOCKED`, `Bus B` active simultaneously, `0` XRuns while dragging knobs, clicking footswitches, opening Preset/IR drawers, and tapping `D` delay tempo.
3. Switch to `Multi-App Shared` -> confirm honest `480f / 10.0 ms` OEM Realtek readout, confirm `Bus A`/`Bus B` endpoints blocked in `SystemLoopback` picker, and test loopback capture on `Voicemeeter AUX Input`.
4. Press `R` to record a 5-second stereo WAV -> verify non-empty 24-bit 48 kHz WAV saved with `0` dropped frames.
5. Record element-by-element click-through evidence and the full 4-block `antislop` PASS/FAIL Delivery Gate in `docs/verification/2026-11-28-audit-report.md`.

- [ ] **Step 4: Commit final verification report**

```bash
git add docs/verification/2026-11-28-audit-report.md
git commit -m "docs: record live hardware RTL audit, impeccable detector, and antislop delivery gate"
```
