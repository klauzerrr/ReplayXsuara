# ReplayXsuara
Instant voice replay (5s–60s RAM buffer) & low-latency soundboard for Windows with Virtual Microphone routing and global hotkeys. Built with Rust, Tauri 2, and React.

## ReplayX v0.1.0 — Instant Voice Replay & Soundboard for Windows

ReplayX adalah aplikasi desktop Windows ringan untuk merekam suara mikrofon ke RAM secara real-time, menyimpan klip replay instan, dan memutarnya kembali lewat speaker atau **Virtual Microphone** (Discord, Roblox Voice Chat, TikTok LIVE).

### Fitur Utama
- **Instant Replay Buffer** — Durasi bisa diatur (`5s`, `10s`, `15s`, `20s`, `30s`, atau slider `3s–60s`), tersimpan di RAM sampai kamu tekan Save.
- **Smart Soundboard** — Play / Stop / Loop, Rename, Delete, Search, Volume per klip, dan Import file `WAV`, `MP3`, `OGG`.
- **Virtual Microphone Routing** — Deteksi otomatis perangkat virtual audio (VB-Cable, Voicemeeter, dll.) + **Local Audio Monitoring**.
- **Global Hotkeys** — Tetap aktif saat diminimalkan / main game (`F8` Save Replay, `F9` Play Last, `F10` Stop, plus shortcut kustom per klip).
- **Ringan & Cepat** — Dibangun dengan Rust + Tauri 2 (installer hanya ~1.8 MB).

### Instalasi
1. Download **`ReplayX_0.1.0_x64-setup.exe`** di bawah.
2. Jalankan installer (jika muncul Windows SmartScreen, klik **More info → Run anyway**).
3. Untuk Discord / Roblox Voice Chat, install [VB-Cable](https://vb-audio.com/Cable/) lalu pilih **`CABLE Input`** sebagai Output di menu **Audio Devices**.
