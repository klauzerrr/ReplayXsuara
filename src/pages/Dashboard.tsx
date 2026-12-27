import {
  Disc3,
  Keyboard,
  Mic,
  MicOff,
  Play,
  RotateCcw,
  Save,
  Square,
  Volume2,
} from "lucide-react";
import { Waveform } from "../components/Waveform";
import { useReplayXStore } from "../stores/useReplayXStore";

function formatDuration(secs: number) {
  return `${secs.toFixed(1)}s`;
}

export function Dashboard() {
  const telemetry = useReplayXStore((s) => s.telemetry);
  const settings = useReplayXStore((s) => s.settings);
  const clips = useReplayXStore((s) => s.clips);
  const playingIds = useReplayXStore((s) => s.playingIds);
  const isSaving = useReplayXStore((s) => s.isSaving);

  const toggleCapture = useReplayXStore((s) => s.toggleCapture);
  const clearBuffer = useReplayXStore((s) => s.clearBuffer);
  const saveLast15s = useReplayXStore((s) => s.saveLast15s);
  const playClip = useReplayXStore((s) => s.playClip);
  const stopClip = useReplayXStore((s) => s.stopClip);
  const setActivePage = useReplayXStore((s) => s.setActivePage);

  const maxSecs = settings.buffer_duration_secs || telemetry.max_seconds || 15;
  const progressPct = Math.min(
    100,
    Math.max(0, (telemetry.buffer_seconds / maxSecs) * 100)
  );
  const ringRadius = 52;
  const ringCircumference = 2 * Math.PI * ringRadius;
  const ringOffset = ringCircumference * (1 - progressPct / 100);

  const recentClips = clips.slice(0, 5);
  const shortcutClips = clips.filter((c) => c.shortcut).slice(0, 6);

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Dashboard</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Instant {maxSecs}-second RAM voice replay & low-latency soundboard
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <button
            onClick={toggleCapture}
            className={`flex items-center gap-2 px-4 py-2.5 rounded-xl text-sm font-semibold transition-all border ${
              telemetry.is_capturing
                ? "bg-emerald-500/15 hover:bg-emerald-500/25 border-emerald-500/40 text-emerald-300"
                : "bg-[#171B25] hover:bg-[#1E2330] border-[#232838] text-gray-200"
            }`}
          >
            {telemetry.is_capturing ? (
              <>
                <Mic className="w-4 h-4 text-emerald-400 animate-pulse" />
                Stop Capture
              </>
            ) : (
              <>
                <MicOff className="w-4 h-4 text-gray-400" />
                Enable Microphone
              </>
            )}
          </button>

          <button
            onClick={saveLast15s}
            disabled={isSaving || telemetry.buffer_seconds < 0.1}
            className="flex items-center gap-2.5 px-5 py-2.5 rounded-xl text-sm font-bold text-white bg-gradient-to-r from-violet-600 to-blue-600 hover:from-violet-500 hover:to-blue-500 disabled:opacity-45 disabled:cursor-not-allowed shadow-glow transition-all active:scale-[0.98]"
          >
            <Save className="w-4 h-4" />
            {isSaving ? "Saving..." : `SAVE LAST ${maxSecs}S`}
            <span className="text-[10px] px-1.5 py-0.5 rounded bg-black/30 font-mono">
              {settings.hotkey_save}
            </span>
          </button>
        </div>
      </div>

      {/* Error banner if audio device fails */}
      {telemetry.error && (
        <div className="px-4 py-3 rounded-xl bg-red-500/10 border border-red-500/35 text-red-300 text-sm flex items-center justify-between">
          <span>{telemetry.error}</span>
          <button
            onClick={() => setActivePage("devices")}
            className="text-xs underline hover:text-white"
          >
            Audio Devices
          </button>
        </div>
      )}

      {/* Main Hero: Waveform + 15s Ring Timer */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-5">
        {/* Waveform Card */}
        <div className="xl:col-span-2 bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex flex-col justify-between">
          <div className="flex items-center justify-between mb-4">
            <div className="flex items-center gap-2.5">
              <div
                className={`w-2.5 h-2.5 rounded-full ${
                  telemetry.is_capturing
                    ? "bg-violet-400 shadow-[0_0_10px_#a78bfa] animate-pulse"
                    : "bg-gray-600"
                }`}
              />
              <span className="text-sm font-semibold text-gray-100">
                Real-Time Microphone Waveform
              </span>
            </div>
            <div className="flex items-center gap-3 text-xs text-gray-400">
              <span className="truncate max-w-[200px]">
                {telemetry.device_name ||
                  settings.input_device ||
                  "Default Microphone"}
              </span>
              <span className="px-2 py-0.5 rounded-md bg-[#0B0D12] border border-[#232838] font-mono text-[11px] text-violet-300">
                {(telemetry.actual_sample_rate / 1000).toFixed(1)} kHz
              </span>
            </div>
          </div>

          <div className="bg-[#0B0D12] border border-[#232838]/80 rounded-xl p-3">
            <Waveform
              data={telemetry.waveform}
              active={telemetry.is_capturing}
              height={128}
            />
          </div>

          {/* Input level meter + linear buffer bar */}
          <div className="mt-4 grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1.5">
                <span>Input Level</span>
                <span className="font-mono text-gray-300">
                  {Math.round(telemetry.level * 100)}%
                </span>
              </div>
              <div className="h-2 rounded-full bg-[#0B0D12] overflow-hidden border border-[#232838]">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-blue-500 via-violet-500 to-fuchsia-400 transition-[width] duration-75"
                  style={{ width: `${Math.min(100, telemetry.level * 100)}%` }}
                />
              </div>
            </div>

            <div>
              <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1.5">
                <span>Rolling RAM Buffer</span>
                <span className="font-mono text-violet-300">
                  {telemetry.buffer_seconds.toFixed(1)} / {maxSecs.toFixed(0)}s
                </span>
              </div>
              <div className="h-2 rounded-full bg-[#0B0D12] overflow-hidden border border-[#232838]">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-violet-500 to-blue-500 transition-[width] duration-100"
                  style={{ width: `${progressPct}%` }}
                />
              </div>
            </div>
          </div>
        </div>

        {/* Buffer Timer Ring Card */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex flex-col items-center justify-between text-center">
          <div className="w-full flex items-center justify-between">
            <span className="text-sm font-semibold text-gray-100">
              Buffer Timer
            </span>
            <button
              onClick={clearBuffer}
              title="Clear RAM Buffer"
              className="p-1.5 rounded-lg text-gray-400 hover:text-white hover:bg-[#232838] transition-colors"
            >
              <RotateCcw className="w-3.5 h-3.5" />
            </button>
          </div>

          <div className="relative my-3 flex items-center justify-center">
            <svg className="w-36 h-36 -rotate-90" viewBox="0 0 120 120">
              <defs>
                <linearGradient id="rxRing" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" stopColor="#8B5CF6" />
                  <stop offset="100%" stopColor="#3B82F6" />
                </linearGradient>
              </defs>
              <circle
                cx="60"
                cy="60"
                r={ringRadius}
                stroke="#0B0D12"
                strokeWidth="10"
                fill="none"
              />
              <circle
                cx="60"
                cy="60"
                r={ringRadius}
                stroke="url(#rxRing)"
                strokeWidth="10"
                strokeLinecap="round"
                fill="none"
                strokeDasharray={ringCircumference}
                strokeDashoffset={ringOffset}
                className="transition-[stroke-dashoffset] duration-150"
              />
            </svg>
            <div className="absolute flex flex-col items-center">
              <span className="text-3xl font-extrabold font-mono tracking-tight text-white">
                {telemetry.buffer_seconds.toFixed(1)}
              </span>
              <span className="text-[11px] uppercase tracking-widest text-gray-400">
                of {maxSecs.toFixed(1)} sec
              </span>
            </div>
          </div>

          <p className="text-xs text-gray-400 leading-relaxed">
            Audio stays strictly in RAM until you press{" "}
            <span className="text-violet-300 font-semibold">
              SAVE LAST {maxSecs}S
            </span>{" "}
            ({settings.hotkey_save}).
          </p>
        </div>
      </div>

      {/* Bottom Grid: Recent Recordings + Shortcuts */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        {/* Recent Recordings */}
        <div className="lg:col-span-2 bg-[#171B25] border border-[#232838] rounded-2xl p-5">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-sm font-semibold flex items-center gap-2">
              <Disc3 className="w-4 h-4 text-violet-400" />
              Recent Recordings
            </h2>
            <button
              onClick={() => setActivePage("recordings")}
              className="text-xs text-violet-400 hover:text-violet-300 font-medium"
            >
              View all
            </button>
          </div>

          {recentClips.length === 0 ? (
            <div className="py-10 text-center text-sm text-gray-500 border border-dashed border-[#232838] rounded-xl">
              No recordings yet. Enable your microphone and press{" "}
              <span className="text-gray-300 font-medium">
                {settings.hotkey_save}
              </span>{" "}
              to capture the last {maxSecs} seconds.
            </div>
          ) : (
            <div className="space-y-2">
              {recentClips.map((clip) => {
                const isPlaying = playingIds.includes(clip.id);
                return (
                  <div
                    key={clip.id}
                    className="flex items-center justify-between px-3.5 py-2.5 rounded-xl bg-[#0B0D12]/70 border border-[#232838] hover:border-violet-500/35 transition-colors"
                  >
                    <div className="flex items-center gap-3 min-w-0">
                      <button
                        onClick={() =>
                          isPlaying ? stopClip(clip.id) : playClip(clip.id)
                        }
                        className={`w-8 h-8 rounded-lg flex items-center justify-center shrink-0 transition-all ${
                          isPlaying
                            ? "bg-red-500/20 text-red-400 border border-red-500/40"
                            : "bg-violet-500/15 text-violet-300 hover:bg-violet-500/30 border border-violet-500/30"
                        }`}
                      >
                        {isPlaying ? (
                          <Square className="w-3.5 h-3.5 fill-current" />
                        ) : (
                          <Play className="w-3.5 h-3.5 fill-current ml-0.5" />
                        )}
                      </button>
                      <div className="min-w-0">
                        <div className="text-sm font-medium text-white truncate">
                          {clip.name}
                        </div>
                        <div className="text-[11px] text-gray-500">
                          {formatDuration(clip.duration_secs)} •{" "}
                          {(clip.sample_rate / 1000).toFixed(1)} kHz •{" "}
                          {clip.source === "recording" ? "Replay" : "Imported"}
                        </div>
                      </div>
                    </div>

                    {clip.shortcut && (
                      <span className="text-[11px] px-2 py-0.5 rounded-md bg-[#171B25] border border-[#232838] font-mono text-blue-300 shrink-0">
                        {clip.shortcut}
                      </span>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </div>

        {/* Hotkeys Summary */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex flex-col gap-4">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold flex items-center gap-2">
              <Keyboard className="w-4 h-4 text-blue-400" />
              Global Shortcuts
            </h2>
            <button
              onClick={() => setActivePage("settings")}
              className="text-xs text-blue-400 hover:text-blue-300 font-medium"
            >
              Configure
            </button>
          </div>

          <div className="space-y-2.5 text-xs">
            <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Save Last {maxSecs}s</span>
              <kbd className="px-2 py-1 rounded-md bg-violet-500/15 border border-violet-500/35 font-mono text-violet-300 font-semibold">
                {settings.hotkey_save}
              </kbd>
            </div>
            <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Play Last Recording</span>
              <kbd className="px-2 py-1 rounded-md bg-blue-500/15 border border-blue-500/35 font-mono text-blue-300 font-semibold">
                {settings.hotkey_play_last}
              </kbd>
            </div>
            <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Stop Playback</span>
              <kbd className="px-2 py-1 rounded-md bg-red-500/15 border border-red-500/35 font-mono text-red-300 font-semibold">
                {settings.hotkey_stop}
              </kbd>
            </div>
          </div>

          {shortcutClips.length > 0 && (
            <div className="pt-2 border-t border-[#232838]">
              <div className="text-[11px] text-gray-500 mb-2 flex items-center gap-1.5">
                <Volume2 className="w-3.5 h-3.5" />
                Bound Soundboard Clips
              </div>
              <div className="space-y-1.5">
                {shortcutClips.map((c) => (
                  <div
                    key={c.id}
                    className="flex items-center justify-between text-xs"
                  >
                    <span className="text-gray-300 truncate pr-2">{c.name}</span>
                    <kbd className="px-1.5 py-0.5 rounded bg-[#0B0D12] border border-[#232838] font-mono text-[10px] text-gray-300">
                      {c.shortcut}
                    </kbd>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
