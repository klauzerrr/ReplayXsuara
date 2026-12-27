# ReplayX — Instant Voice Replay & Soundboard for Windows

ReplayX is a lightweight, low-latency Windows desktop application built with **Rust**, **Tauri 2**, **React**, **TypeScript**, and **Tailwind CSS**.

It captures your microphone into a **fixed 15-second circular RAM buffer** (only when you explicitly enable it), lets you save the last 15 seconds as a WAV clip instantly, and plays replays or imported audio (`WAV`, `MP3`, `OGG`) through your speakers or a **Virtual Microphone** (such as VB-Cable or Voicemeeter) for Discord, Roblox Voice Chat, and TikTok LIVE.

---

## Features

- **Instant Replay (15s RAM Ring Buffer)**
  - Real-time microphone capture using `cpal` on a dedicated background thread.
  - Zero heap allocation inside the audio callback; fixed memory ceiling (~2.8–5.5 MB for 15s of `f32` audio).
  - Live waveform visualization, input level meter, and 0–15 second buffer timer.
  - Audio stays strictly in RAM until you click **SAVE LAST 15S** or press `F8`.
- **Smart Soundboard**
  - Saved replays are added automatically to the soundboard.
  - **Play / Stop / Loop**, inline **Rename**, **Delete**, per-clip **Volume**, instant **Search**.
  - Import external **WAV, MP3, and OGG** files.
  - Assign custom **global shortcuts** per sound clip.
- **Virtual Microphone Routing**
  - Automatically detects virtual audio devices (`VB-Audio`, `CABLE`, `Voicemeeter`, `SteelSeries Sonar`, etc.).
  - Simultaneous **Local Audio Monitoring** so you can hear clips in your headphones while routing them to Discord or Roblox Voice Chat.
  - Never changes your Windows default microphone automatically.
- **Global Hotkeys (Works While Minimized or In-Game)**
  - `F8` — Save Last 15 Seconds
  - `F9` — Play Last Recording
  - `F10` — Stop Playback
  - Rebindable in **Settings**.
- **Audio Settings**
  - Select microphone and output device.
  - `44.1 kHz` / `48 kHz` sample rate selection.
  - Real-time Microphone Gain and Master Playback Volume.
  - Stream reconnect & device refresh controls.

---

## Virtual Microphone Setup (Discord / Roblox Voice Chat)

1. Install a virtual audio driver such as **VB-Cable** (`https://vb-audio.com/Cable/`).
2. Open ReplayX → **Audio Devices**.
3. Set **Primary Playback Output Device** to **`CABLE Input (VB-Audio Virtual Cable)`**.
4. Enable **Local Audio Monitoring** and select your real headphones/speakers so you can hear playback too.
5. In **Discord** or **Roblox Voice Chat**, set your **Input Device** to **`CABLE Output (VB-Audio Virtual Cable)`**.

---

## Project Structure

```text
replayx/
├── src/
│   ├── components/       # Sidebar, Waveform canvas, Toast notifications
│   ├── pages/            # Dashboard, Soundboard, Recordings, AudioDevices, Settings
│   ├── hooks/            # Tauri event listeners & bootstrap hook
│   ├── stores/           # Zustand store connected to real Tauri commands
│   └── App.tsx
├── src-tauri/
│   ├── src/
│   │   ├── audio/
│   │   │   ├── buffer.rs     # Fixed 15-second circular ring buffer + tests
│   │   │   ├── capture.rs    # CPAL mic capture & device enumeration
│   │   │   ├── export.rs     # WAV encoding (hound) & audio probing + tests
│   │   │   └── playback.rs   # Multi-device Rodio playback engine (loop, monitor)
│   │   ├── soundboard/
│   │   │   └── mod.rs        # Clip metadata & settings JSON persistence
│   │   ├── hotkeys.rs        # Global shortcuts (F8/F9/F10 + per-clip)
│   │   └── lib.rs            # Tauri commands & app state wiring
│   └── Cargo.toml
├── recordings/
├── package.json
└── README.md
```

---

## Development & Build Commands

### Prerequisites
- Node.js 18+
- Rust (`x86_64-pc-windows-msvc`)
- Visual Studio C++ Build Tools (Desktop development with C++)
- WebView2 Runtime (pre-installed on Windows 11)

### Run in Development Mode
```powershell
npm install
npm run tauri dev
```

### Run Rust Unit Tests
```powershell
cd src-tauri
cargo test
```

### Build Windows Installer (`.exe` / `.msi`)
```powershell
npm run tauri build
```

Output installers will be generated under:
- `src-tauri/target/release/bundle/nsis/ReplayX_0.1.0_x64-setup.exe`
- `src-tauri/target/release/bundle/msi/ReplayX_0.1.0_x64_en-US.msi`
