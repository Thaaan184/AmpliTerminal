# AmpliTerminal Design Specification

**Date:** 2026-11-28  
**Status:** Ready for User Approval (builder-checked)  
**UI Specification:** [DESIGN.md](../../../DESIGN.md)  
**Empirical Audio Research:** `empirical-audio-kernel-research.md` (measured on target hardware: Windows 10 Pro Build 19045, Realtek ALC897 UAD driver `6.0.9998.1`, USB PnP Audio Device `VID_0C76&PID_161F`, VB-Audio Voicemeeter VAIO `3.4.1.7`).

---

## 1. Intent and the Why

Guitarists practicing or streaming on a standard Windows PC without an external audio interface face a broken choice today: either tolerate 25 to 100+ ms latency through standard Windows audio, or wrestle with fragile third-party bridges (ASIO4ALL), complex DAW routing, and separate mixer apps. On this machine, clean guitar plugged directly into Realtek `Line In` sounds instant only because Realtek's analog codec loopback bypasses the OS and CPU altogether. Adding software amp simulation and effects requires round-trip digital processing (`ADC -> DMA -> CPU DSP -> DMA -> DAC`).

Empirical research and direct COM probing on the target Realtek ALC897 proved that:
1. Moving DSP to a custom Windows Ring-0 kernel driver does not eliminate hardware DMA period latency (user-to-kernel context switching under MMCSS `"Pro Audio"` costs only 1.5 to 10 microseconds) and destroys plug-and-play usability because 64-bit Windows enforces EV + WHQL driver signing under Secure Boot.
2. Direct user-mode **WASAPI Exclusive (Event-Driven)** on the target Realtek ALC897 already opens `Line In` and `Speakers` at **3.00 ms (144 frames at 48 kHz, 24-bit)** per direction, yielding an estimated **7 to 9 ms round-trip latency (RTL)** with zero external soundcard, zero ASIO4ALL, and zero driver installation.
3. Because WASAPI Exclusive locks the physical output endpoint, a guitarist who also wants to play along with YouTube/Spotify or send a mixed guitar-and-vocal signal to OBS/Discord needs a **Hybrid** architecture: an ultra-low-latency Exclusive primary mode paired with a built-in Backing Track Player, plus a Multi-App Shared mode (`IAudioClient3` + Loopback + Bus B routing to existing virtual devices like Voicemeeter VAIO or VB-Cable).

AmpliTerminal delivers both inside one lightweight, portable, plug-and-play Windows desktop application: a zero-algorithmic-latency guitar amp and effects rig coupled with a dynamic multi-line mixer.

---

## 2. Goals, Non-Goals, and Anti-Goals

### Goals
- **Sub-10 ms PnP guitar feel on onboard audio:** Achieve ~8.5 to 9.5 ms honest RTL (`Tight 0.5x` safety ring, or ~10.5 to 11.5 ms in `Safe 1.0x`) in `WASAPI Exclusive` mode on Realtek ALC897 `Line In` -> `Speakers` (144 frames @ 48 kHz) without ASIO4ALL, external audio interfaces, or kernel driver installs.
- **Hybrid multi-mode coexistence:** Support instant switching between `WASAPI Exclusive` (Exclusive `Bus A` + `Guitar` at 3.00 ms/direction, while `USB Mic` and `Bus B` to virtual devices like Voicemeeter VAIO remain active in Shared Low-Latency alongside the built-in Backing Track Player) and `Multi-App Shared` (concurrent Windows audio on `Bus A`, `IAudioClient3` smallest supported period, and `SystemLoopback` strips).
- **Full native zero-latency guitar rig:** Input Hi-Z conditioning + Chromatic Tuner + Adaptive Noise Gate + 3 Pre-Amp Stompboxes (Compressor, Overdrive, Distortion) + 3 Amp Head models (Clean, Crunch, High-Gain with `1x/2x/4x` minimum-phase IIR oversampling) + Zero-Latency Partitioned Cab IR Loader (3 built-in IRs + custom `.wav` loading) + 3 Post FX (Chorus, Tap-Tempo Delay, Reverb) + 5 factory presets + user preset management.
- **Dynamic multi-line mixer and recording:** Fixed strips (`Guitar`, `Mic` with vocal HPF/Gate/EQ/Comp/Reverb send, `Backing Track` with MP3/WAV/FLAC playback and A-B loop) plus dynamic `+ Add Line` strips (additional hardware capture or System Loopback), dual master output buses (`Bus A Monitor`, `Bus B Stream`), clock-drift ASRC for non-master inputs, and glitch-free WAV recording to disk.
- **Guitarist-first UI and verifiable craft:** Strict conformance to [DESIGN.md](../../../DESIGN.md) (`neat.rebase.pro` dark tonal ladder, `@google/design.md` tokens, `motion/react` UI interactions strictly isolated from Canvas 2D metering, deterministic Playwright telemetry hooks).

### Non-Goals (Explicitly Out of Scope for v1)
- Custom Windows kernel-mode audio driver (`.sys`) or virtual cable driver authoring/bundling.
- External VST3 / CLAP / AU plugin hosting.
- Cross-platform macOS or Linux audio backends (workspace crates stay cleanly separated so other OS backends can be added later, but v1 targets Windows 10/11 x64 exclusively).
- MIDI footswitch hardware control and remote phone/web control over LAN (deferred to v2).
- Multi-track DAW timeline editing or stem exporting beyond stereo Bus A / Bus B WAV capture.

### Anti-Goals (Failure Conditions Even If Features Technically Work)
- **Audio glitches caused by UI rendering:** Any audio buffer underrun (XRun), click, or latency spike triggered by hovering, opening a drawer, dragging a knob, or running 60fps meters is a critical defect.
- **Dishonest latency or silent clock drift:** Reporting theoretical single-direction buffer size as RTL, hiding Realtek OEM 10 ms Shared lockouts, or letting a USB Mic drift into periodic clicks against Realtek Speakers is unacceptable.
- **Ear-damaging output spikes:** Missing NaN/Inf sanitization or missing master brickwall safety limiting during high-gain switching, IR hot-swaps, or feedback loops is unacceptable.
- **Cramped or mouse-hostile live ergonomics:** Shrinking rotary knobs below `44px x 44px` at `1280px` viewport width or blocking core mixer controls behind modal walls violates the design contract.

---

## 3. Hardware and Environment Constraints

- **Target OS:** Windows 10 (19041+) and Windows 11 x64 with WebView2 Runtime (verified `158.0.4370.45` on dev machine).
- **Verified Toolchain:** Rust `stable-x86_64-pc-windows-msvc`, Visual Studio 2022 Build Tools, Node.js + npm, Playwright `1.65.1`.
- **Empirical Target Hardware Baseline (dev machine):**
  - `Line In (Realtek(R) Audio)` & `Speakers (Realtek(R) Audio)` (Realtek ALC897, driver `6.0.9998.1`): Exclusive supports `44.1/48/96 kHz`, `16-bit PCM` and `24/32-bit WAVEFORMATEXTENSIBLE`, `MinimumDevicePeriod = 3.00 ms` (`144` frames @ `48 kHz`). Shared `IAudioClient3` is locked at `480` frames (`10.00 ms`) in both Default and RAW modes.
  - `Microphone (USB PnP Audio Device)` (`VID_0C76&PID_161F`): Exclusive `48 kHz`, mono, `16-bit PCM`, `MinimumDevicePeriod = 3.00 ms`; independent crystal clock from Realtek.
  - `Voicemeeter Input (VB-Audio Voicemeeter VAIO)` (`3.4.1.7`): Shared `IAudioClient3` supports `128` frames (`2.67 ms`) Default and `96` frames (`2.00 ms`) RAW.
- **Zero-Allocation Real-Time Rule:** The Rust audio callback thread MUST perform zero heap allocations (`Vec` resize, `Box::new`, `String`), zero mutex locks (`Mutex::lock`), zero syscalls/file I/O, and zero logging inside the audio processing loop.
- **Single-Binary Portable Packaging:** Tauri v2 desktop executable using Windows inbox WebView2; no Admin elevation required to run.

---

## 4. Architectural Approaches Considered

Three Rust + Tauri v2 backend approaches were evaluated (weak alternatives such as Ring-0 `.sys` drivers, ASIO4ALL wrapping, and Electron were ruled out by empirical findings and PnP goals):

1. **Approach A (Selected): Direct Windows WASAPI COM (`windows` crate) + Pure Rust DSP/ASRC Cargo Workspace in-process with Tauri v2.**
   - *Pros:* Full control over `IAudioClient3::InitializeSharedAudioStream`, `AUDCLNT_STREAMOPTIONS_RAW`, exact `GetDevicePeriod` Exclusive negotiation (24-bit/16-bit), MMCSS `"Pro Audio"` thread elevation, `IAudioClock::GetPosition` QPC drift tracking, and `AUDCLNT_STREAMFLAGS_LOOPBACK`. Single portable binary, zero IPC network hop, clean workspace crate boundaries (`ampli-dsp`, `ampli-audio`, `src-tauri`).
   - *Trade-off:* ~400 to 600 LOC of focused Win32 COM wrapper code in `ampli-audio`.
2. **Approach B (Rejected): `cpal` Audio Abstraction + Pure Rust DSP in Tauri v2.**
   - *Why rejected:* `cpal` abstracts away `IAudioClient3` small shared buffers, RAW stream flags, QPC clock positions, and WASAPI loopback capture; meeting our empirical requirements would force forking `cpal` or bypassing it with raw `windows` COM anyway.
3. **Approach C (Rejected for v1): Out-of-process Headless Audio Daemon + WebSocket/Named Pipe to Tauri v2.**
   - *Why rejected:* Adds dual-binary packaging, orphan process cleanup, firewall/socket complexity, and extra serialization hops for v1. Because Approach A isolates `ampli-dsp` and `ampli-audio` into standalone crates, spinning out a daemon in v2 remains straightforward if remote control is ever requested.

---

## 5. Decided System Architecture

### 5.1 Repository and Crate Layout

```text
AmpliTerminal/
├── DESIGN.md                         # Authoritative UI & token spec
├── docs/superpowers/specs/           # Design documents
├── planning.md                       # Master phased implementation plan
├── Cargo.toml                        # Rust Cargo workspace root
├── crates/
│   ├── ampli-dsp/                    # Pure Rust zero-alloc DSP, Cab IR, Tuner, Vocal, ASRC, Mixer
│   └── ampli-audio/                  # Windows WASAPI Exclusive/Shared/Loopback, MMCSS, Backing Track, WAV Rec, Mock Engine
├── src-tauri/                        # Tauri v2 shell, typed IPC commands, 60 Hz binary Channel telemetry, preset storage
└── ui/                               # React 19 + TypeScript + Tailwind v4 + motion/react + Canvas 2D meters + Playwright E2E
```

### 5.2 Audio Engine Architecture (`crates/ampli-audio`)

#### Engine Lifecycle, Persistence, and Cold Start (Decided)
- **App Config Persistence (`%APPDATA%\AmpliTerminal\config.json`):** Stores non-preset workstation state separately from presets: `audio_mode`, `safety_ring` (`Tight` | `Safe`), selected device IDs (`bus_a`, `bus_b`, `guitar_in`, `mic_in`), dynamic mixer line definitions, `recording_dir`, `recording_bus`, and dismissed UI hints (such as `direct_monitor_hint_dismissed`).
- **Cold-Start State Machine (`Idle` | `Running` | `Fault`):**
  - **First Run (no `config.json`):** Engine boots strictly in `Idle` (Topbar displays `Start Audio` button and `--` telemetry). Device picker pre-suggests `EndpointFormFactor::LineLevel` (`Line In`) for Guitar rather than Windows' default console microphone, preventing speaker hijacking or accidental mic-to-amp acoustic feedback on launch.
  - **Subsequent Runs (`config.json` present):** Auto-starts directly into the last saved configuration. If any saved device is missing, unplugged, or busy (`AUDCLNT_E_DEVICE_IN_USE` / `AUDCLNT_E_DEVICE_INVALIDATED`), the engine falls back cleanly to `Idle` or `Fault` with an actionable error message and zero audio output.
  - Explicit `start_engine()` and `stop_engine()` controls allow stopping/restarting audio at any time from the Topbar.

#### Engine Modes, Stream Matrix, and Master Clock
- **Master Clock Domain:** `Bus A (Monitor)` render endpoint drives the master audio callback tick. By default on the target hardware, `Speakers (Realtek(R) Audio)` is Bus A and `Line In (Realtek(R) Audio)` is Guitar Capture; both share the motherboard Realtek ALC897 crystal clock.
- **`WasapiExclusive` Mode (Hybrid Multi-Mode Matrix, Decided):**
  - **Exclusive endpoints (`Bus A` + `CH 1 Guitar`):** Open in `AUDCLNT_SHAREMODE_EXCLUSIVE` with `AUDCLNT_STREAMFLAGS_EVENTCALLBACK`. Query `GetDevicePeriod` and request `hnsBufferDuration = hnsPeriodicity = MinimumDevicePeriod` (`3.00 ms` / `144` frames at `48 kHz` on Realtek ALC897). Handle `AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED` using Microsoft's documented align-and-reinitialize retry sequence.
  - **Format negotiation order:** `48000 Hz, 2ch, 24-bit valid in 32-bit WAVEFORMATEXTENSIBLE` -> `48000 Hz, 2ch, 16-bit PCM` -> `44100 Hz` fallback.
  - **MMCSS elevation:** Master render and guitar capture threads elevate via `AvSetMmThreadCharacteristicsW(w!("Pro Audio"))` and `AvSetMmThreadPriority(AVRT_PRIORITY_CRITICAL)`, with RAII `Drop` cleanup (`AvRevertMmThreadCharacteristics`).
  - **Guitar capture-to-render handoff & Safety Ring (`Tight` vs `Safe`, Builder Call):** Same-clock guitar capture feeds a lock-free `rtrb` jitter ring into the master render callback. Audio Settings exposes a 2-position **Safety Ring** selector:
    - `Tight (0.5x period = 1.50 ms prefill, default for same-clock HDA)` for ~8.5 to 9.5 ms honest RTL.
    - `Safe (1.0x period = 3.00 ms prefill)` for ~10.5 to 11.5 ms honest RTL on systems with elevated DPC jitter.
    - A lightweight safety ASRC/slip guard activates automatically if the user selects a guitar capture device on a different hardware clock from Bus A.
  - **Secondary capture inputs (`CH 2 Mic` & dynamic `HardwareCapture`):** Always open in **WASAPI Shared (`IAudioClient3`)** on dedicated MMCSS capture threads decoupled via `AsrcRingBuffer`. This avoids exclusive-lock contention with Discord/OBS/Zoom and handles heterogeneous mono/16-bit USB mics reliably.
  - **Concurrent `Bus B (Stream)`:** Remains **fully operational in `WASAPI Exclusive` mode** whenever routed to a separate endpoint (such as `Voicemeeter Input` opened in Shared `IAudioClient3` Low-Latency at `2.00 ms` RAW / `2.67 ms` Default), decoupled via `AsrcRingBuffer` on its own render thread so Exclusive `Bus A` never stalls waiting on `Bus B`.
  - **Existing `SystemLoopback` strips during Exclusive mode:** Any `SystemLoopback` strip targeting the locked `Bus A` endpoint pauses dormant-in-place (settings preserved, strip shows `PAUSED (EXCL)` status badge); strips targeting a separate non-locked render endpoint (such as `Voicemeeter AUX Input`) continue running normally.
- **`MultiAppShared` Mode:**
  - Opens `Bus A`, `Bus B`, `CH 1 Guitar`, `CH 2 Mic`, and dynamic hardware captures via `IAudioClient3::GetSharedModeEnginePeriod` and `InitializeSharedAudioStream` using `minPeriodInFrames`. Attempts `AUDCLNT_STREAMOPTIONS_RAW` first when supported, falling back to default Shared mode.
  - Reports the **true negotiated engine period** in frames and milliseconds to telemetry (for example `480f / 10.00 ms` on OEM Realtek `6.0.9998.1`, `128f / 2.67 ms` on inbox `hdaudio.sys`, `96f / 2.00 ms` on Voicemeeter VAIO RAW).
- **`SystemLoopback` Anti-Feedback Architecture (Builder Call, Verified for Windows 10 Build `19045`):**
  - Because `VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK` requires Windows Build `20348+` (Windows 11/Server 2022) and the target machine runs Windows 10 Pro Build `19045`, v1 uses device-level `AUDCLNT_STREAMFLAGS_LOOPBACK` (compatible with both Windows 10 and 11) paired with a **hard anti-feedback routing guard**:
    1. Active `Bus A` and `Bus B` render endpoints are excluded from the `SystemLoopback` device picker (labeled `In-use by AmpliTerminal - blocked to prevent feedback`), with an inline hint pointing users to route desktop apps (Chrome/Spotify) through a separate endpoint such as `Voicemeeter AUX Input` or `Voicemeeter VAIO3 Input`.
    2. `MixerGraph` enforces a hard invariant in Rust: if a loopback strip's target `device_id` matches active `Bus A` or `Bus B` (for example after changing Bus A/B in Settings), that strip auto-pauses and forces conflicting sends off so infinite digital feedback or comb-filtered double-routing is structurally impossible.
- **Honest RTL Estimation Formula (Deduplicated, Builder Call):**
  - `IAudioClient::GetStreamLatency()` in WASAPI Exclusive mode frequently includes the driver's DMA buffer duration itself. To prevent double-counting, `ampli-audio` computes:
    - `buffer_rtl_ms = capture_period_ms + render_period_ms + safety_ring_ms`
    - `reported_extra_ms = max(0.0, capture_stream_latency_ms - capture_period_ms) + max(0.0, render_stream_latency_ms - render_period_ms)`
    - `hardware_floor_ms = max(reported_extra_ms, 1.5)` (accounts for HDA link FIFO + ALC897 ADC/DAC converter group delay when drivers report `0` extra latency)
    - `estimated_rtl_ms = buffer_rtl_ms + hardware_floor_ms`
  - On Realtek ALC897 Exclusive (`3.00 ms` capture + `3.00 ms` render): `Tight (1.50 ms)` yields **`9.0 ms`** honest RTL; `Safe (3.00 ms)` yields **`10.5 ms`** honest RTL.
- **Error Recovery:** Any `AUDCLNT_E_DEVICE_INVALIDATED`, `AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED`, `AUDCLNT_E_DEVICE_IN_USE`, or device-unplug error stops the affected stream cleanly, zeros output buffers, transitions engine state to `Fault { code, message, recoverable }`, and surfaces actionable recovery in the UI (never panics).
- **Testing Boundary: Rust `MockAudioBackend` vs Playwright `MockBrowserBridge` (Builder Call):**
  - `ampli-audio` provides `MockAudioBackend` implementing the `AudioEngine` trait (synthetic `E2`/`A2` guitar tone, mic sine, simulated XRun/clip/ASRC ppm) verified by Rust `cargo test` and Tauri desktop `--mock` smoke runs.
  - Because `playwright-cli` automates Chromium against an HTTP Vite URL where Tauri WebView2's `window.__TAURI_INTERNALS__` does not exist, `ui/` defines a pluggable `AudioBridge` interface (`TauriBridge` in desktop WebView2, `MockBrowserBridge` when loaded with `?mock=1` in Chromium). Both paths feed the **exact same `decodeTelemetryPacket(buffer: ArrayBuffer)` `DataView` parser**, locked against a golden binary telemetry fixture file emitted and verified by Rust `cargo test` so packet layouts can never drift.

#### Backing Track Player and WAV Recorder
- **Backing Track Player:** Dedicated background decode thread using `symphonia` (MP3, WAV, FLAC) decoding and resampling (if file sample rate != engine rate) into a lock-free stereo `rtrb` ring buffer (`4096` frames). Supports Play, Pause, Seek, A-B Loop markers, and playback speed (`0.50x` to `1.50x`, defaulting to pitch-preserving WSOLA time-stretch for guitar practice).
- **WAV Recorder:** Audio thread copies post-fader stereo frames from the selected record source (`Bus A Monitor` default, or `Bus B Stream`) into a `32768`-frame lock-free `rtrb`. Dedicated disk-writer thread drains to 24-bit PCM WAV via `hound` under `%USERPROFILE%\Music\AmpliTerminal\Recordings\AmpliTerminal_YYYYMMDD_HHMMSS.wav` (configurable path). Never blocks the audio thread; if disk stalls, increments a `rec_dropped_frames` telemetry flag and warns the user.

### 5.3 Zero-Latency DSP and Mixer Architecture (`crates/ampli-dsp`)

All audio processing operates internally in `f32` stereo/mono at the active engine sample rate (`48000 Hz` default) with denormal protection (FTZ/DAZ or tiny DC anti-denormal offset) and zero algorithmic block latency on the guitar chain:

1. **Input Hi-Z & Conditioning (`InputStage`):**
   - Input Gain (`-24` to `+24 dB`), Phase Invert (`bool`), Line-In Hi-Z Bright EQ toggle (`+4.5 dB` high-shelf @ `3.2 kHz`, Q `0.7` to compensate passive pickup treble roll-off into 10-47 kOhm Line-In).
   - **Adaptive Noise Gate:** Threshold (`-80` to `-10 dBFS`), Attack (`0.5` to `20 ms`), Hold (`10` to `200 ms`), Release (`20` to `500 ms`), 4 dB hysteresis to prevent chatter.
   - **Chromatic Tuner Tap:** Copies mono pre-FX samples into a lock-free decimation ring; background/low-priority YIN pitch estimator computes fundamental frequency (`60 Hz` to `1200 Hz`, covering drop-tuned 7-string down to high frets), nearest note name (`E2`, `A2`, etc.), and deviation in cents (`-50.0` to `+50.0`).
2. **Pre-Amp Stompboxes (`StompChain`):**
   - **Compressor:** Soft-knee VCA (`threshold`, `ratio` 1:1..10:1, `attack`, `release`, `makeup`, `bypass`).
   - **Overdrive:** Mid-focused 720 Hz pre-emphasis + soft-clipping asymmetric `tanh`/diode curve + tone low-pass (`drive`, `tone`, `level`, `bypass`).
   - **Distortion:** Tight high-pass pre-filter + hard-clipping diode waveshaper + tilt tone (`gain`, `tone`, `level`, `bypass`).
3. **Amp Head (`AmpHead`):**
   - **Models:** `Clean` (high-headroom Fender-style clean with gentle power-tube warmth), `Crunch` (British 2-stage triode breakup), `HighGain` (4-stage cascaded triode saturation with inter-stage high-pass tightening).
   - **Oversampling (`1x`, `2x`, `4x`):** Minimum-phase polyphase half-band all-pass IIR upsampler/downsampler (HIIR topology) wrapping only the nonlinear preamp/power-amp waveshaper stages, adding only ~1 to 4 samples group delay while suppressing aliasing harmonics.
   - **Tone Controls:** `Gain`, `Bass`, `Mid`, `Treble`, `Presence`, `Master` (classic 3-band biquad/TMB tone stack + high-frequency presence shelf).
4. **Cabinet IR Loader (`ZeroLatencyConvolver`):**
   - **Zero-Latency Uniformly Partitioned Convolution:** Splits the impulse response into uniform partitions of size `P = 128` samples (matching low-latency buffer granularity). Partition `0` (first 128 samples) is convolved directly in the time domain (FIR head -> **0 samples added latency**); partitions `1..N` run via `realfft` frequency-domain overlap-add using pre-allocated buffers.
   - **Minimum-Phase Conversion & Hot-Swap:** Loaded `.wav` IRs (up to `4096` samples / ~85 ms) are resampled to engine rate, peak-normalized, and converted to minimum phase via real cepstrum on a background thread. Swapping an IR sends the prepared `PreparedIr` struct over a lock-free channel and crossfades smoothly over `10 ms` inside the audio thread (old IR is sent back to a garbage-collector thread for deallocation so the audio thread NEVER calls `drop()` on heap memory!).
   - **Built-in Factory IRs:** 3 embedded minimum-phase cabinet IRs compiled directly into `ampli-dsp` (`1x12 Open Clean`, `4x12 Vintage British`, `4x12 Modern Tight`) plus Hi-Cut (`2 kHz` to `16 kHz`) and Lo-Cut (`40 Hz` to `250 Hz`) post-cab filters.
5. **Post FX (`PostFxChain`):**
   - **Chorus:** Stereo LFO-modulated fractional delay (`rate`, `depth`, `mix`, `bypass`).
   - **Tap-Tempo Delay:** Stereo/mono feedback delay (`time_ms` `20`..`2000`, `feedback` `0`..`0.92`, `tone` low-pass, `mix`, `bypass`), controlled via knob or Tap Tempo (`D` hotkey / `TAP` button).
   - **Reverb:** Stereo Schroeder/Freeverb or 4x4 Hadamard FDN (`size`, `damping`, `mix`, `bypass`).
6. **Vocal Strip (`VocalStrip`, for Mic & Extra Mic Lines):**
   - `80 Hz` 2nd-order HPF + Noise Gate + 3-Band EQ (`Low` 120 Hz, `Mid` 1.5 kHz, `High` 8 kHz) + Soft Compressor + Stereo Reverb Send (`0`..`100%`).
7. **Dynamic Multi-Line Mixer & Safety Output (`MixerGraph`):**
   - Fixed channels: `guitar` (mono in -> stereo post-FX), `mic` (mono/stereo -> vocal strip), `backing` (stereo player).
   - Dynamic channels: up to `4` user-added lines (`HardwareCapture` or `SystemLoopback`), each with source selector, Gain (`-60` to `+12 dB`), Pan, Mute, Solo, `Bus A` send toggle, `Bus B` send toggle, and `AsrcRingBuffer` telemetry.
   - Master `Bus A (Monitor)` and `Bus B (Stream)`: independent master faders, mute, NaN/Inf flush-to-zero sanitizer, and zero-latency soft-knee brickwall safety limiter capped at `-0.3 dBFS`.

### 5.4 IPC, Binary Telemetry, and Preset Persistence (`src-tauri`)

- **Control Commands (Typed Tauri v2 `#[tauri::command]`):**
  - `list_audio_devices() -> DeviceCatalog` (categorized render/capture/virtual-bus devices + probed Exclusive/Shared min periods + `EndpointFormFactor` hints).
  - `get_engine_state() -> EngineStateSnapshot`
  - `start_engine() -> Result<EngineStateSnapshot, String>` / `stop_engine() -> Result<EngineStateSnapshot, String>`
  - `set_audio_config(config: AudioConfig) -> Result<EngineStateSnapshot, String>` (switches Exclusive vs Multi-App, safety ring `Tight`/`Safe`, devices, Bus B target, persists `config.json`).
  - `set_param(target: ParamTarget, value: f32) -> Result<(), String>` (pushes lock-free `ParamUpdate` into audio command queue; never blocks).
  - `toggle_bypass(module: ModuleId, bypassed: bool)`
  - `set_amp_model(model: AmpModel)` / `set_oversampling(factor: OversamplingFactor)`
  - `load_cab_ir(source: IrSource)` (`BuiltIn(id)` or `CustomWav(path)`)
  - `mixer_add_line(kind: LineKind, device_id: String)` / `mixer_remove_line(line_id: String)` / `mixer_set_channel(...)`
  - `backing_load(path)` / `backing_transport(cmd)` / `backing_set_loop(a_sec, b_sec)` / `backing_set_speed(rate)`
  - `recorder_toggle(bus: BusId)`
  - `preset_list()` / `preset_load(id)` / `preset_save(preset)` / `preset_delete(id)` (persisted as JSON in `%APPDATA%\AmpliTerminal\presets\`, shipped with 5 factory presets).
  - `reset_clip_xrun_counters()`
- **High-Frequency Telemetry Stream (`tauri::ipc::Channel<tauri::ipc::Response>`):**
  - Pushes a fixed-layout little-endian binary packet at `<= 60 Hz` (`InvokeResponseBody::Raw` -> frontend `ArrayBuffer` decoded via `DataView`, zero JSON parsing, zero React state loop):
    - Header (`32 bytes`): `magic (u32)`, `seq (u32)`, `mode (u8)`, `engine_status (u8)`, `rec_active (u8)`, `flags (u8)`, `sample_rate (u32)`, `buffer_frames (u32)`, `estimated_rtl_ms (f32)`, `cpu_dsp_pct (f32)`, `xrun_count (u32)`
    - Tuner block (`16 bytes`): `freq_hz (f32)`, `cents (f32)`, `midi_note (i16)`, `locked (u8)`, `pad (u8)`, `rec_elapsed_sec (f32)`
    - Meter array (`N` strips + `2` buses, each `24 bytes`): `strip_id_hash (u32)`, `peak_l_db (f32)`, `peak_r_db (f32)`, `rms_l_db (f32)`, `asrc_ppm (f32)`, `status_flags (u32)` (bitflags: clipped, master_clock, asrc_locked, asrc_drift).

### 5.5 Frontend Architecture (`ui/`)

- **Stack:** React 19 + TypeScript (strict) + Vite + Tailwind CSS v4 (`@theme` generated directly from `DESIGN.md` tokens) + `motion/react` (`<MotionConfig reducedMotion="user">`).
- **Two Strict State Lanes:**
  1. **Control State (Zustand / React Context):** Presets, parameter values, bypass flags, mixer channel list, audio mode, selected devices, drawer visibility. Updates only on user interaction or discrete backend events.
  2. **Live Telemetry Lane (Non-React Mutable Ref Store):** `TelemetryStore` written directly by `Channel<ArrayBuffer>` `onmessage` handler (`DataView`), read by Canvas 2D `requestAnimationFrame` loops for VU meters and Chromatic Tuner, and mirrored to DOM `data-testid` / `aria-valuenow` / `data-peak-db` / `data-cents` attributes via `ref.current.setAttribute(...)` at `<= 15 Hz` (zero React re-renders).
- **UI Verification & Craft Gates:**
  - Every rule in [DESIGN.md](../../../DESIGN.md) applies verbatim (9-module `1024px–1440px` horizontal rack scroll with `layoutScroll` preserving `44x44px` knobs, Oversampling selector in Amp Head, Master Clock + ASRC sync labels, dismissible Realtek Direct Monitor Check hint, honest Audio Mode Switcher portal tooltip, `T`/`Space`/`M`/`R`/`D`/`1-5`/`Escape` hotkeys).
  - Automated `playwright-cli` E2E verification suite running against the UI with mock telemetry exercising: all breakpoints (`1440px`, `1280px`, `1024px`, `768px`), keyboard accessibility (`Tab`, `Enter`, `Escape`, knob arrow keys, hotkeys), knob drag/`Shift+drag`/wheel/double-click reset, footswitch clicks, drawer open/close, Audio Mode tooltip honesty, and deterministic Canvas 2D wrapper attributes (`data-peak-db`, `data-cents`, `aria-valuenow`).
  - Final pass runs `impeccable detect --json` and `antislop` Delivery Gate before declaring UI complete.

---

## 6. Phased Delivery Roadmap (Preview for `planning.md`)

Because AmpliTerminal spans three major subsystems, `planning.md` will organize work into four independently testable vertical phases, each ending in verified working software:
1. **Phase 1: `ampli-dsp` Core & Unit Verification** (Zero-alloc guitar signal chain, HIIR oversampling, zero-latency partitioned Cab IR + 3 embedded IRs, YIN tuner, vocal strip, ASRC ring buffer, mixer + safety limiter, proven with deterministic Rust DSP unit/impulse/latency/no-NaN tests).
2. **Phase 2: `ampli-audio` Windows Native Engine & Hardware Smoke Test** (Direct COM WASAPI Exclusive + `IAudioClient3` Shared + Loopback + MMCSS `"Pro Audio"`, clock-drift ASRC wiring, `symphonia` Backing Track player, `hound` WAV recorder, `MockAudioBackend`, verified via CLI smoke harness directly on Realtek ALC897 + USB Mic).
3. **Phase 3: Tauri v2 Bridge & `ui/` Studio Interface** (`DESIGN.md` token CSS, binary `Channel<Response>` telemetry, full Rig + Dynamic Multi-Line Mixer + Backing Track + Presets + Drawers + Canvas 2D meters/tuner + `motion/react` interactions, verified with `playwright-cli` across desktop/narrow breakpoints + `impeccable` detector + `antislop` Delivery Gate).
4. **Phase 4: End-to-End Hardware Integration & Latency/Glitch Audit** (Live end-to-end verification on Realtek ALC897 `Line In` -> `Speakers` in Hybrid `WASAPI Exclusive` + concurrent Voicemeeter Bus B and `Multi-App Shared` modes, measuring actual buffer period and honest RTL in `Tight` and `Safe` rings, XRun count = 0 under heavy UI interaction, WAV recording integrity, and final build packaging).

---

## 7. What's Left to the Builder

- Exact polynomial/tanh coefficients and EQ curves for the 3 amp models (`Clean`, `Crunch`, `HighGain`) and the 3 built-in synthetic cabinet IR impulse curves (provided they are minimum-phase, normalized, click-free, and audibly distinct).
- Internal Rust module file splitting inside `ampli-dsp` and `ampli-audio`, provided all public interfaces and zero-alloc audio-thread guarantees hold.
- Choice between WSOLA pitch-preserving time-stretch vs simple resampling for Backing Track speed control (`0.5x–1.5x`), provided playback remains glitch-free and never allocates on the audio thread.
- Exact SVG geometry of rotary knob dials, fader caps, and compact audio icons (must be bespoke/clean hardware marks matching `DESIGN.md` with zero generic AI sparkle/Lucide-default slop).
