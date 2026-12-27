# ReplayX — Instant Voice Replay & Soundboard for Windows

ReplayX adalah aplikasi desktop Windows ringan untuk menangkap suara mikrofon secara real-time ke RAM, menyimpan klip replay instan (bisa diatur **5s–60s**), lalu memutarnya kembali lewat speaker atau **Virtual Microphone** untuk **Discord**, **Roblox Voice Chat**, dan **TikTok LIVE**.

Dibangun menggunakan **Rust**, **Tauri 2**, **React**, **TypeScript**, dan **Tailwind CSS**.

---

## Fitur Utama

- **Instant Replay (RAM Ring Buffer)**
  - Durasi buffer dapat diatur di menu **Settings**: preset **5s, 10s, 15s, 20s, 30s** atau slider **3s–60s**.
  - Audio hanya disimpan di RAM sampai kamu menekan **SAVE LAST XS** atau `F8`.
  - Dilengkapi waveform real-time, input level meter, dan buffer timer.
- **Smart Soundboard**
  - Rekaman replay otomatis masuk ke soundboard.
  - **Play / Stop / Loop**, **Rename**, **Delete**, **Search**, dan volume per klip.
  - Import audio eksternal: **WAV**, **MP3**, dan **OGG**.
  - Custom global shortcut untuk setiap klip suara.
- **Virtual Microphone Routing**
  - Deteksi otomatis perangkat virtual audio (**VB-Cable**, **Voicemeeter**, **SteelSeries Sonar**, dll.).
  - **Local Audio Monitoring** agar kamu tetap bisa mendengar suara di headphone saat mengirim audio ke Discord / Roblox.
  - Tidak mengubah mikrofon default Windows tanpa izin pengguna.
- **Global Hotkeys (Aktif Saat Diminimalkan / In-Game)**
  - `F8` — Save Replay Buffer
  - `F9` — Play Last Recording
  - `F10` — Stop Playback
  - Semua shortcut bisa diubah di **Settings**.
- **Ringan & Hemat Resource**
  - Dirancang untuk RAM 8 GB dan CPU kelas Intel Core i3.
  - Ukuran installer Windows hanya **~1.8 MB**.

---

## Download & Instalasi

1. Buka menu **[Releases](https://github.com/klauzerrr/ReplayXsuara/releases)**.
2. Download **`ReplayX_0.1.0_x64-setup.exe`**.
3. Jalankan installer (jika muncul peringatan Windows SmartScreen, klik **More info → Run anyway**).

---

## Setup Virtual Microphone (Discord / Roblox Voice Chat)

1. Install driver virtual audio gratis seperti **[VB-Cable](https://vb-audio.com/Cable/)**.
2. Buka **ReplayX → Audio Devices**.
3. Pilih **`CABLE Input (VB-Audio Virtual Cable)`** sebagai **Primary Playback Output Device**.
4. Aktifkan **Local Audio Monitoring** dan pilih headphone/speaker kamu.
5. Di **Discord** atau **Roblox Voice Chat**, pilih **`CABLE Output (VB-Audio Virtual Cable)`** sebagai **Input Device**.

---

## Build dari Source Code

### Prasyarat
- Node.js 18+
- Rust (`x86_64-pc-windows-msvc`)
- Visual Studio C++ Build Tools

### Perintah
```powershell
git clone https://github.com/klauzerrr/ReplayXsuara.git
cd ReplayXsuara
npm install

# Mode development
npm run tauri dev

# Build installer Windows (.exe)
npm run tauri build -- --bundles nsis
```

---

## Lisensi

Proyek ini dirilis di bawah lisensi **GPL-2.0**.
