# Arsitektur Sistem AmpliTerminal

AmpliTerminal dibangun di atas tiga lapisan terpisah agar thread audio real-time tetap deterministik, bebas alokasi heap, dan terisolasi dari rendering antarmuka WebView2.

## 1. Alur Sinyal Audio & Hybrid WASAPI Matrix

Seluruh pemrosesan audio dijalankan pada satu thread prioritas tinggi (`AVRT / MMCSS Pro Audio`) dengan `Bus A` (`Speakers`) sebagai master clock. Input atau output sekunder yang memiliki clock berbeda disinkronkan melalui `AsrcRingBuffer` (resampling kubik Hermite + kendali PI drift).

```mermaid
flowchart LR
    G["CH 1 Guitar (Line In)<br/>Exclusive 144f @ 48 kHz"] --> DSP["ampli-dsp Rig<br/>Input -> Gate -> Comp -> OD -> Dist<br/>-> Amp (1x/2x/4x IIR) -> Cab IR -> Post FX"]
    M["CH 2 Mic (USB)<br/>Shared IAudioClient3 + ASRC"] --> VOC["Vocal Strip<br/>80Hz HPF -> Gate -> 3-Band EQ -> Comp"]
    B["CH 3 Backing Track<br/>24-bit WAV + Speed/A-B Loop"] --> MIX
    L["Dynamic Lines (4+)<br/>Capture / System Loopback + ASRC"] --> MIX

    DSP --> MIX["MixerGraph<br/>Routing A/B + Soft Limiter (-0.3 dBFS)"]
    VOC --> MIX

    MIX -->|Master Clock| BUSA["Bus A: Speakers<br/>Exclusive / Shared"]
    MIX -->|ASRC Ring| BUSB["Bus B: Voicemeeter VAIO / VB-Cable<br/>Shared IAudioClient3"]
    MIX -->|24-bit WAV| REC["WavRecorder (Lock-free Ring)"]
```

## 2. Komunikasi IPC & Telemetri Biner 60 Hz

Antarmuka React tidak pernah menyimpan level VU atau deteksi pitch di dalam state React. Mesin Rust memadatkan paket biner `48 + 24 * N` byte per frame (`magic 0x414D5054`), lalu mengirimkannya pada laju sekitar 60 Hz lewat `tauri::ipc::Channel<Response>` ke `telemetryStore`. Canvas 2D membaca langsung dari buffer tersebut lewat `requestAnimationFrame`.

```mermaid
sequenceDiagram
    participant RT as Audio RT Thread (48 kHz)
    participant HUB as Atomic TelemetryHub
    participant IPC as Tauri IPC Channel (60 Hz)
    participant UI as telemetryStore + Canvas 2D

    RT->>HUB: Atomic store peak/rms/tuner/xruns (wait-free)
    loop Every ~16 ms
        IPC->>HUB: Snapshot binary frame (48 + 24*N bytes)
        IPC->>UI: ArrayBuffer via Channel<Response>
        UI->>UI: Decode DataView -> TypedArray (0 React renders)
    end
    Note over UI: rAF paints Canvas 2D & throttles DOM ARIA attrs <= 15 Hz
```

## 3. Rumus Estimasi Honest RTL

AmpliTerminal menghindari klaim "zero latency" yang menyesatkan. Perhitungan estimasi Round-Trip Latency (RTL) mendeduplikasi nilai `IAudioClient::GetStreamLatency()` terhadap periode DMA agar buffer output tidak terhitung ganda, lalu menambahkan lantai perangkat keras `1.5 ms`:

- `Tight (0.5x Safety Ring)` pada Realtek `Line In -> Speakers` (`144` frame @ `48 kHz`, periode `3.00 ms`): estimasi RTL sekitar `9.0 ms`.
- `Safe (1.0x Safety Ring)` pada konfigurasi yang sama: estimasi RTL sekitar `10.5 ms`.

## 4. Guard Anti Feedback-Loop (Windows 10 Build 19045)

API `VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK` baru tersedia pada Windows 10 Build 20348 ke atas. Karena sistem target mencakup Windows 10 Build 19045, AmpliTerminal memakai `AUDCLNT_STREAMFLAGS_LOOPBACK` tingkat perangkat dengan dua pengaman wajib:

1. UI dan `MixerGraph` menolak atau menjeda otomatis (`PAUSED (FB)`) strip loopback yang mengarah ke endpoint `Bus A` atau `Bus B` aktif.
2. Saat berpindah ke `WASAPI Exclusive`, strip `SystemLoopback` dijeda (`PAUSED (EXCL)`) sambil mempertahankan `Bus B` dan `CH 2 Mic` tetap aktif secara paralel.
