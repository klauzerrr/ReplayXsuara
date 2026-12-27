import { Clock, FolderOpen, Info, Keyboard, RotateCcw } from "lucide-react";
import { useState } from "react";
import { useReplayXStore } from "../stores/useReplayXStore";

type HotkeyField = "hotkey_save" | "hotkey_play_last" | "hotkey_stop";

const HOTKEY_ROWS: {
  field: HotkeyField;
  label: string;
  description: string;
  color: string;
}[] = [
  {
    field: "hotkey_save",
    label: "Save Replay Buffer",
    description:
      "Exports the rolling RAM buffer as a WAV file and adds it to the soundboard.",
    color: "violet",
  },
  {
    field: "hotkey_play_last",
    label: "Play Last Recording",
    description: "Immediately plays your most recent saved replay clip.",
    color: "blue",
  },
  {
    field: "hotkey_stop",
    label: "Stop Playback",
    description: "Stops all active soundboard and replay playback instantly.",
    color: "red",
  },
];

export function Settings() {
  const settings = useReplayXStore((s) => s.settings);
  const recordingsDir = useReplayXStore((s) => s.recordingsDir);
  const updateSettings = useReplayXStore((s) => s.updateSettings);
  const openRecordingsFolder = useReplayXStore((s) => s.openRecordingsFolder);
  const pushToast = useReplayXStore((s) => s.pushToast);

  const [capturing, setCapturing] = useState<HotkeyField | null>(null);

  const handleKeyDown = async (e: React.KeyboardEvent, field: HotkeyField) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      setCapturing(null);
      return;
    }
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    const combo = parts.join("+");

    await updateSettings({ [field]: combo });
    setCapturing(null);
    pushToast("success", `Global hotkey updated to ${combo}`);
  };

  const resetHotkeys = async () => {
    await updateSettings({
      hotkey_save: "F8",
      hotkey_play_last: "F9",
      hotkey_stop: "F10",
    });
    pushToast("info", "Global hotkeys reset to F8 / F9 / F10");
  };

  return (
    <div className="space-y-6 max-w-4xl">
      <div>
        <h1 className="text-2xl font-bold tracking-tight">Settings</h1>
        <p className="text-sm text-gray-400 mt-0.5">
          Customize replay buffer duration, global hotkeys, and storage paths
        </p>
      </div>

      {/* Replay Buffer Duration */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Clock className="w-4 h-4 text-violet-400" />
            <h2 className="text-sm font-semibold">Replay Buffer Duration</h2>
          </div>
          <span className="px-2.5 py-1 rounded-lg bg-violet-500/15 border border-violet-500/35 font-mono text-xs font-semibold text-violet-300">
            {settings.buffer_duration_secs} seconds
          </span>
        </div>

        <p className="text-xs text-gray-400">
          Choose how many seconds of microphone audio ReplayX keeps in RAM.
          Changing this clears the current rolling buffer.
        </p>

        <div className="flex flex-wrap gap-2">
          {[5, 10, 15, 20, 30].map((sec) => (
            <button
              key={sec}
              onClick={async () => {
                await updateSettings({ buffer_duration_secs: sec });
                pushToast("success", `Replay buffer set to ${sec} seconds`);
              }}
              className={`px-3.5 py-2 rounded-xl text-xs font-semibold border transition-all ${
                settings.buffer_duration_secs === sec
                  ? "bg-gradient-to-r from-violet-600 to-blue-600 border-violet-400/60 text-white shadow-glow"
                  : "bg-[#0B0D12] border-[#232838] text-gray-300 hover:border-violet-500/50 hover:text-white"
              }`}
            >
              {sec}s
            </button>
          ))}
        </div>

        <div className="flex items-center gap-3 pt-1">
          <span className="text-[11px] font-mono text-gray-500 w-6">3s</span>
          <input
            type="range"
            min={3}
            max={60}
            step={1}
            value={settings.buffer_duration_secs}
            onChange={(e) =>
              updateSettings({
                buffer_duration_secs: parseInt(e.target.value, 10),
              })
            }
            className="rx-slider flex-1"
          />
          <span className="text-[11px] font-mono text-gray-500 w-8 text-right">
            60s
          </span>
        </div>
      </div>

      {/* Global Hotkeys */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <Keyboard className="w-4 h-4 text-violet-400" />
            <h2 className="text-sm font-semibold">Global Hotkeys</h2>
          </div>
          <button
            onClick={resetHotkeys}
            className="flex items-center gap-1.5 text-xs text-gray-400 hover:text-white transition-colors"
          >
            <RotateCcw className="w-3.5 h-3.5" />
            Reset Defaults
          </button>
        </div>

        <p className="text-xs text-gray-400">
          These shortcuts work globally even when ReplayX is minimized or while
          playing games like Roblox. Click a key badge and press your new key.
        </p>

        <div className="space-y-2.5">
          {HOTKEY_ROWS.map((row) => {
            const active = capturing === row.field;
            return (
              <div
                key={row.field}
                className="flex items-center justify-between gap-4 px-4 py-3 rounded-xl bg-[#0B0D12]/70 border border-[#232838]"
              >
                <div>
                  <div className="text-sm font-medium text-white">
                    {row.label}
                  </div>
                  <div className="text-[11px] text-gray-500 mt-0.5">
                    {row.description}
                  </div>
                </div>
                <button
                  onClick={() => setCapturing(active ? null : row.field)}
                  onKeyDown={(e) =>
                    active ? handleKeyDown(e, row.field) : undefined
                  }
                  className={`min-w-[110px] px-3 py-2 rounded-xl border font-mono text-xs font-semibold transition-all ${
                    active
                      ? "bg-amber-500/20 border-amber-400 text-amber-200 animate-pulse"
                      : "bg-[#171B25] border-[#343c54] hover:border-violet-500 text-violet-300"
                  }`}
                >
                  {active ? "Press key..." : settings[row.field]}
                </button>
              </div>
            );
          })}
        </div>
      </div>

      {/* Recordings Folder */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-3">
        <h2 className="text-sm font-semibold">Recordings Storage</h2>
        <p className="text-xs text-gray-400">
          WAV replays and imported audio clips are stored in the folder below.
        </p>
        <div className="flex flex-wrap items-center gap-3">
          <div className="flex-1 min-w-[240px] px-3 py-2.5 rounded-xl bg-[#0B0D12] border border-[#232838] text-xs font-mono text-gray-300 truncate">
            {recordingsDir || "Loading..."}
          </div>
          <button
            onClick={openRecordingsFolder}
            className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-violet-600/20 hover:bg-violet-600/35 border border-violet-500/40 text-xs font-semibold text-violet-200 transition-colors"
          >
            <FolderOpen className="w-4 h-4" />
            Open Folder
          </button>
        </div>
      </div>

      {/* About */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex items-start gap-3">
        <Info className="w-5 h-5 text-blue-400 shrink-0 mt-0.5" />
        <div className="text-xs text-gray-400 leading-relaxed">
          <div className="font-semibold text-white mb-1">
            ReplayX v0.1.0 — Windows 10/11 64-bit
          </div>
          Built with Rust, Tauri 2, CPAL, Rodio, Hound, React, TypeScript, and
          Tailwind CSS. Designed for ultra-low CPU and fixed RAM usage (~2.8–5.5
          MB for 15s rolling buffer) with zero telemetry.
        </div>
      </div>
    </div>
  );
}
