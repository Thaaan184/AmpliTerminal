# AmpliTerminal

**AmpliTerminal** adalah simulator ampli gitar dan mixer multi-jalur untuk Windows 10 dan Windows 11. Aplikasi ini berjalan langsung di atas Win32 WASAPI. Anda tidak memerlukan soundcard eksternal, interface USB, ASIO4ALL, maupun driver kernel Ring-0 tambahan.

Pengguna audio onboard Realtek (misalnya Realtek ALC897 lewat port `Line In`) dapat langsung memainkan gitar dengan latensi rendah. Selain memproses gitar, AmpliTerminal juga mengolah suara mikrofon, memutar backing track, dan mengirim audio bersih ke Discord, OBS, atau rekaman WAV dalam satu jendela.

![Tampilan Utama AmpliTerminal 1280x720](docs/media/01-main-rig-1280.png)

## Video Tutorial & Walkthrough

Rekaman interaksi langsung pada aplikasi tersedia di berkas video berikut. Video ini memperlihatkan cara menyalakan mesin audio di mode `WASAPI Exclusive`, membuka tuner, mengganti oversampling `4x`, berganti preset, menambah jalur loopback, membuka drawer preset dan settings, hingga merekam WAV.

- **Video Walkthrough (WebM, 1280x720):** [Tonton atau unduh `ampliterminal-walkthrough.webm`](docs/media/ampliterminal-walkthrough.webm)

## Fitur Utama

### 1. Rantai Sinyal Gitar Real-Time (`crates/ampli-dsp`)
- **Input Hi-Z & Chromatic Tuner:** Pengaturan Gain (`-24` hingga `+24 dB`), saklar Bright EQ, Phase Invert, serta tuner YIN kromatik terintegrasi (`T`).
- **Stompboxes:** `Noise Gate` (dengan hysteresis), `Compressor`, `Overdrive`, dan `Distortion`.
- **Amp Head:** Tersedia tiga karakter ampli (`Clean`, `Crunch`, `HighGain`). Setiap model dilengkapi kontrol Gain, Bass, Mid, Treble, Presence, Master, serta pilihan minimum-phase IIR oversampling (`1x`, `2x`, `4x`).
- **Zero-Latency Cab IR:** Convolver terpartisi seragam ini membawa 5 IR bawaan (`1x12 American`, `2x12 British`, `4x12 Modern`, `4x12 Vintage`, `1x15 Bass`). Anda juga dapat memuat berkas `.wav` kustom dengan crossfade 10 ms bebas klik serta mengatur filter Lo-Cut dan Hi-Cut.
- **Post FX:** `Chorus`, `Delay` dengan tombol dan shortcut **Tap Tempo** (`D`), dan `Reverb`.

### 2. Multi-Line Mixer & Hybrid WASAPI Matrix (`crates/ampli-audio`)
- **CH 1 Guitar:** Jalur utama gitar melalui `Line In` (`WASAPI Exclusive` `144` frame @ `48 kHz` atau `Multi-App Shared`).
- **CH 2 Mic + Vocal Strip:** Input mikrofon USB atau headset berjalan paralel via Shared `IAudioClient3` dan `ASRC`. Jalur ini memiliki filter 80 Hz HPF, Gate, 3-band EQ, Compressor, dan Reverb send.
- **CH 3 Backing Track:** Pemutar WAV 24-bit ini berjalan langsung di engine. Tersedia pengatur kecepatan (`0.75x`, `0.85x`, `1.0x`) serta titik A-B loop untuk latihan.
- **Dynamic Lines (`+ Add Line`):** Anda dapat menambah jalur `Hardware Capture` atau `System Loopback` secara dinamis. Setiap jalur menampilkan indikator `ASRC`, proteksi anti feedback-loop (`PAUSED (FB)`), dan jeda otomatis saat Exclusive (`PAUSED (EXCL)`).
- **Dual Master Bus (`Bus A` & `Bus B`) + REC WAV:** `Bus A` menggerakkan speaker utama sebagai master clock, sementara `Bus B` dapat diarahkan ke **Voicemeeter VAIO** atau **VB-Cable** untuk siaran Discord atau OBS. Tersedia juga perekam WAV 24-bit lock-free dengan shortcut `R`.

## Arsitektur Singkat

```mermaid
flowchart LR
    LineIn["Realtek Line In (Guitar)"] --> Rig["Zero-Alloc DSP Rig<br/>Stomps -> Amp (1x/2x/4x) -> Cab IR -> Post FX"]
    UsbMic["USB Mic (ASRC)"] --> Vocal["Vocal Strip"]
    Backing["24-bit WAV Backing"] --> Mixer
    Rig --> Mixer["MixerGraph + -0.3 dBFS Limiter"]
    Vocal --> Mixer
    Mixer --> BusA["Bus A: Speakers (Master Clock)"]
    Mixer --> BusB["Bus B: Voicemeeter VAIO / VB-Cable"]
    Mixer --> Wav["WavRecorder (24-bit)"]
```

Detail teknis mengenai pemisahan thread `MMCSS Pro Audio`, paket telemetri biner 60 Hz tanpa re-render React, serta guard Windows 10 Build 19045 dapat dibaca di [Arsitektur Sistem](docs/ARCHITECTURE.md).

## Hasil Pengujian Empiris (Realtek Hardware & Automated Suite)

Angka di bawah ini diambil langsung dari eksekusi di perangkat uji Windows dengan Realtek Audio dan Voicemeeter terpasang:

| Pengujian | Target / Kondisi | Hasil Terukur |
| :--- | :--- | :--- |
| **Exclusive Hardware Probe** | Realtek `Line In` (`WASAPI Exclusive`) | `48000 Hz`, `2ch`, `144` frame (`3.00 ms` periode DMA) |
| **Live Engine Smoke (2 detik)** | `Voicemeeter In 3` (`Shared Low-Latency`) | `96` frame (`2.00 ms`), `xruns = 0` |
| **Estimasi Honest RTL** | Realtek `144f` + floor `1.5 ms` | `9.0 ms` (`Tight 0.5x`) / `10.5 ms` (`Safe 1.0x`) |
| **Rust Workspace Tests** | `cargo test --workspace` | `24/24` lulus (`0` error, `0` warning) |
| **UI Unit & Playwright E2E** | Vitest + Chromium (`1440`, `1280`, `1024`, `768`) | Vitest `3/3` lulus, E2E `5/5` lulus, `0` overflow, knob `>= 44x44px` |
| **Release Binary Build** | `tauri build` (`target/release/ampli-terminal.exe`) | Terkompilasi bersih (`12,540,928` byte) |

## Galeri Antarmuka

| Tampilan Desktop Lebar (`1440x900`) | Drawer Presets & Cab IR |
| :---: | :---: |
| ![Workspace 1440x900](docs/media/02-wide-1440.png) | ![Presets & Cab IR Drawer](docs/media/03-preset-ir-drawer.png) |

| Drawer Audio Settings & Direct Monitor Check | Tampilan Ringkas Mixer (`768x900`) |
| :---: | :---: |
| ![Audio Settings Drawer](docs/media/04-audio-settings.png) | ![Narrow Mixer 768x900](docs/media/05-narrow-mixer.png) |

## Shortcut Keyboard Gitaris

Semua shortcut otomatis nonaktif saat fokus berada di dalam kolom input teks agar pengetikan nama preset atau path berkas tidak terganggu.

| Tombol | Aksi |
| :--- | :--- |
| `T` | Buka atau tutup Chromatic Tuner |
| `Space` | Play atau Pause Backing Track (`CH 3`) |
| `M` | Mute atau Unmute `CH 1 Guitar` |
| `R` | Mulai atau hentikan rekaman `REC WAV` |
| `D` | Tap Tempo Delay (rata-rata 4 ketukan, reset setelah jeda 2.5 detik) |
| `1` - `5` | Pindah cepat antar 5 preset pertama |
| `Esc` | Tutup drawer atau panel tuner yang sedang terbuka |

## Instalasi & Penggunaan Cepat

1. Jalankan `target/release/ampli-terminal.exe` (atau build sendiri dengan `.\ui\node_modules\.bin\tauri.cmd build`).
2. Pastikan **Listen to this device** pada `Line In` di Windows Sound dalam posisi mati agar gitar clean mentah tidak bocor dobel.
3. Pilih mode **WASAPI Exclusive** untuk latensi terendah saat latihan, atau **Multi-App** jika ingin berbagi speaker utama dengan browser dan Discord.
4. Klik **START AUDIO** di Top Bar.

Panduan lengkap langkah demi langkah tersedia di [Panduan Instalasi dan Penggunaan](docs/INSTALLATION.md), dan catatan rilis tersedia di [Changelog](CHANGELOG.md).

---
*Catatan: Dokumentasi ini disusun menggunakan ragam bahasa Indonesia semiformal netral tanpa kalibrasi gaya penulisan pribadi.*
