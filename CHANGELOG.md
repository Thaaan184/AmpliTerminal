# Changelog

Semua perubahan penting pada proyek AmpliTerminal dicatat dalam berkas ini dengan format Conventional Commits.

## [0.1.0] - 2026-11-28

### Added
- **DSP Engine (`crates/ampli-dsp`):**
  - Rantai sinyal gitar lengkap: `InputHiZ` (Gain, Bright EQ, Phase Invert), `YIN` chromatic tuner, `NoiseGate` dengan hysteresis, `Compressor`, `Overdrive`, `Distortion`, `AmpHead` (Clean/Crunch/HighGain) dengan minimum-phase IIR oversampling (`1x`, `2x`, `4x`), `ZeroLatencyConvolver` Cab IR dengan crossfade 10 ms bebas klik, `Chorus`, `Delay` dengan Tap Tempo 4 ketukan, dan `Reverb`.
  - `VocalStrip` (80 Hz HPF, Gate, 3-band EQ, Compressor) untuk `CH 2 Mic`.
  - `AsrcRingBuffer` (Hermite cubic + kendali PI drift) serta `MixerGraph` dengan guard anti feedback-loop dan soft limiter `-0.3 dBFS`.
- **Windows Audio Kernel (`crates/ampli-audio`):**
  - Integrasi langsung Win32 COM WASAPI (`windows` 0.58) dengan matriks Hybrid `WASAPI Exclusive` + `Multi-App Shared`, penjadwalan `AVRT/MMCSS Pro Audio`, dan estimasi Honest RTL.
  - Enumerator perangkat aktif, `BackingPlayer` 24-bit WAV dengan speed (`0.75x`/`0.85x`/`1.0x`) & A-B loop, `WavRecorder` lock-free 24-bit, serta persistensi konfigurasi JSON.
- **Tauri Backend (`src-tauri`):**
  - 5 factory preset (`Clean Sparkle`, `Edge of Breakup`, `Classic Crunch`, `Modern High-Gain`, `Ambient Lead`) plus CRUD preset pengguna.
  - Perintah IPC lengkap dan streaming telemetri biner 60 Hz via `Channel<Response>`.
- **Desktop UI (`ui/`):**
  - Workspace ganda (Signal Chain Deck + Multi-Line Mixer Deck), kontrol taktil `RotaryKnob` (`44x44px`), `ChannelFader`, `FootswitchButton`, serta Canvas 2D meter & tuner yang terisolasi dari re-render React.
  - Drawer `Presets & Cab IR` dan `Audio Settings`, shortcut keyboard (`T`, `Space`, `M`, `R`, `D`, `1-5`, `Esc`), serta suite E2E Playwright.
- **Documentation & Verification:**
  - Audit rilis `target/release/ampli-terminal.exe`, screenshot UI real, video walkthrough, panduan instalasi, dan dokumentasi arsitektur.
