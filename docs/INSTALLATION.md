# Panduan Instalasi dan Penggunaan AmpliTerminal

Panduan ini menjelaskan cara menjalankan AmpliTerminal di Windows 10 maupun Windows 11, mematikan direct monitoring bawaan Realtek agar suara gitar bersih tidak bocor dobel, serta menyambungkan Bus B ke Discord, OBS, atau YouTube lewat kabel virtual.

## 1. Prasyarat Sistem

- **Sistem Operasi:** Windows 10 (64-bit, Build 19045 ke atas) atau Windows 11.
- **Runtime UI:** Microsoft Edge WebView2 (sudah terpasang otomatis di Windows 11 dan mayoritas Windows 10 terbaru).
- **Perangkat Keras:** Audio onboard Realtek (misalnya ALC897) dengan port `Line In` biru atau mic combo, tanpa perlu soundcard eksternal, interface USB, atau ASIO4ALL.
- **Opsional untuk Build dari Source:**
  - Rust toolchain (`rustc` + `cargo` terbaru)
  - Node.js 20+ dan `npm`

## 2. Cara Instalasi

### Opsi A: Menjalankan Binary Rilis (`ampli-terminal.exe`)

1. Unduh atau ambil berkas `ampli-terminal.exe` hasil build di `target/release/ampli-terminal.exe`.
2. Letakkan di folder pilihan Anda (misalnya `C:\Apps\AmpliTerminal\`).
3. Jalankan `ampli-terminal.exe` langsung sebagai aplikasi portabel.
4. Pada pemakaian pertama, aplikasi akan masuk ke status `IDLE` karena `%APPDATA%\AmpliTerminal\config.json` belum ada. Anda bebas memilih endpoint dulu sebelum menekan `START AUDIO`.

### Opsi B: Build dari Source

```powershell
git clone https://github.com/Thaaan184/AmpliTerminal.git
cd AmpliTerminal
npm --prefix ui install
.\ui\node_modules\.bin\tauri.cmd build
```

Binary rilis akan tersedia di `target\release\ampli-terminal.exe`.

## 3. Mematikan Direct Monitoring Realtek (Wajib Dicek)

Banyak pengguna Realtek `Line In` merasa gitar clean sudah terdengar langsung dari speaker Windows sebelum aplikasi amp menyala. Jika fitur ini dibiarkan aktif, suara gitar mentah akan bercampur dengan suara ampli DSP dan terdengar dobel.

1. Buka **Control Panel -> Hardware and Sound -> Sound -> Recording**.
2. Klik kanan **Line In (Realtek(R) Audio)** lalu pilih **Properties**.
3. Buka tab **Listen**, lalu pastikan kotak **Listen to this device** tidak dicentang.
4. Buka **Realtek Audio Console** (jika terpasang), lalu pastikan volume playback **Line In** di bagian output dalam keadaan **Mute**.
5. Di dalam AmpliTerminal, setelah mengecek langkah ini, klik **Dismiss** pada banner kuning *Direct Monitor Check*.

## 4. Pengaturan Mode Audio: Exclusive vs Multi-App Shared

### Mode WASAPI Exclusive (Latensi Terendah)

Gunakan mode ini saat latihan serius atau rekaman gitar solo:

- **Bus A (Speakers)** dan **CH 1 Guitar (Line In)** dibuka dalam mode Exclusive (`144` frame / `3.00 ms` pada `48 kHz`), sehingga melewati Windows Audio Engine (`audiodg.exe`) dan menghasilkan estimasi RTL sekitar `9.0 ms` (`Tight 0.5x`) atau `10.5 ms` (`Safe 1.0x`).
- **CH 2 Mic** (USB Mic) dan **Bus B** (Voicemeeter VAIO / VB-Cable) tetap berjalan bersamaan melalui Shared Low-Latency `IAudioClient3` dan `AsrcRingBuffer`.
- Strip **System Loopback** dijeda otomatis (`PAUSED (EXCL)`) karena speaker utama sedang dikunci eksklusif.

### Mode Multi-App Shared (Main Bareng YouTube / Discord)

Gunakan mode ini jika Anda ingin memutar backing track dari browser di speaker utama secara bersamaan:

- **Bus A** dan seluruh input berbagi endpoint dengan Windows Mixer.
- Perlu dicatat bahwa beberapa driver OEM Realtek menambah latensi internal saat mode Shared aktif.
- Jika ingin suara gitar bersih masuk ke Discord atau OBS saat memakai mode Exclusive di speaker, aktifkan **Bus B** lalu arahkan ke **Voicemeeter Input (VB-Audio Voicemeeter VAIO)** atau **VB-Cable**, kemudian pilih perangkat virtual tersebut sebagai input mic di Discord/OBS.

## 5. Mengatasi Error `AUDCLNT_E_DEVICE_IN_USE`

Jika muncul banner kesalahan `AUDCLNT_E_DEVICE_IN_USE` saat menekan `START AUDIO` di mode `WASAPI Exclusive`:

1. Periksa aplikasi lain yang sedang mengunci speaker dalam mode Exclusive (misalnya Voicemeeter, DAW lain, atau browser dengan exclusive audio).
2. Tutup aplikasi tersebut atau arahkan **Bus A** ke endpoint yang bebas, lalu tekan **Retry Start** di banner error atau tombol **START AUDIO**.
3. Sebagai alternatif cepat, pindah ke mode **Multi-App** dari Top Bar.
