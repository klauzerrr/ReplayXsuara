import {
  Disc3,
  Ear,
  Keyboard,
  Mic,
  MicOff,
  MonitorSpeaker,
  Play,
  RotateCcw,
  Save,
  Sparkles,
  Square,
  Volume2,
} from "lucide-react";
import { useState } from "react";
import { Waveform } from "../components/Waveform";
import { useReplayXStore } from "../stores/useReplayXStore";

function formatDuration(secs: number) {
  return `${secs.toFixed(1)}s`;
}

export function Dashboard() {
  const telemetry = useReplayXStore((s) => s.telemetry);
  const settings = useReplayXStore((s) => s.settings);
  const devices = useReplayXStore((s) => s.devices);
  const clips = useReplayXStore((s) => s.clips);
  const playingIds = useReplayXStore((s) => s.playingIds);
  const isSaving = useReplayXStore((s) => s.isSaving);

  const toggleCapture = useReplayXStore((s) => s.toggleCapture);
  const clearBuffer = useReplayXStore((s) => s.clearBuffer);
  const saveLast15s = useReplayXStore((s) => s.saveLast15s);
  const playClip = useReplayXStore((s) => s.playClip);
  const stopClip = useReplayXStore((s) => s.stopClip);
  const setActivePage = useReplayXStore((s) => s.setActivePage);
  const updateSettings = useReplayXStore((s) => s.updateSettings);
  const pushToast = useReplayXStore((s) => s.pushToast);

  const [bindingGateKey, setBindingGateKey] = useState(false);

  const maxSecs = settings.buffer_duration_secs || telemetry.max_seconds || 15;
  const progressPct = Math.min(
    100,
    Math.max(0, (telemetry.buffer_seconds / maxSecs) * 100)
  );

  const recentClips = clips.slice(0, 3);
  const shortcutClips = clips.filter((c) => c.shortcut).slice(0, 4);

  const handleGateKeyCapture = async (e: React.KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      setBindingGateKey(false);
      return;
    }
    if (e.key === "Backspace" || e.key === "Delete") {
      await updateSettings({ hotkey_noise_gate: null });
      setBindingGateKey(false);
      pushToast("info", "Keybind Noise Gate dihapus");
      return;
    }
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    const combo = parts.join("+");
    await updateSettings({ hotkey_noise_gate: combo });
    setBindingGateKey(false);
    pushToast("success", `Keybind Noise Gate diatur ke ${combo}`);
  };

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Dashboard</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Instant {maxSecs}-second RAM voice replay &amp; low-latency soundboard
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <button
            onClick={() =>
              updateSettings({
                hear_myself_enabled: !settings.hear_myself_enabled,
              })
            }
            title="Hear Myself — dengar suara mic sendiri secara langsung (gunakan headset)"
            className={`flex items-center gap-2 px-3.5 py-2.5 rounded-xl text-sm font-semibold transition-all border ${
              settings.hear_myself_enabled
                ? "bg-blue-500/20 hover:bg-blue-500/30 border-blue-500/50 text-blue-200"
                : "bg-[#171B25] hover:bg-[#1E2330] border-[#232838] text-gray-300"
            }`}
          >
            <Ear className="w-4 h-4" />
            Hear Myself
          </button>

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
                Stop Replay Capture
              </>
            ) : (
              <>
                <MicOff className="w-4 h-4 text-gray-400" />
                Start Desktop Capture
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

      {/* Error banners */}
      {(telemetry.error || telemetry.hear_myself_error) && (
        <div className="px-4 py-3 rounded-xl bg-red-500/10 border border-red-500/35 text-red-300 text-sm flex items-center justify-between gap-3">
          <span>{telemetry.error || telemetry.hear_myself_error}</span>
          <button
            onClick={() => setActivePage("devices")}
            className="text-xs underline hover:text-white shrink-0"
          >
            Audio Devices
          </button>
        </div>
      )}

      {/* Waveform Full Width */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex flex-col justify-between">
        <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
          <div className="flex items-center gap-2.5">
            <div
              className={`w-2.5 h-2.5 rounded-full ${
                telemetry.is_capturing
                  ? "bg-violet-400 shadow-[0_0_10px_#a78bfa] animate-pulse"
                  : "bg-gray-600"
              }`}
            />
            <span className="text-sm font-semibold text-gray-100">
              Desktop / Stereo Mix Waveform (Soundboard Replay)
            </span>
          </div>
          <div className="flex items-center gap-2.5 text-xs text-gray-400">
            <span className="truncate max-w-[240px]">
              {telemetry.device_name || "Default Desktop Audio (Loopback)"}
            </span>
            <span className="px-2 py-0.5 rounded-md bg-[#0B0D12] border border-[#232838] font-mono text-[11px] text-violet-300">
              {(telemetry.actual_sample_rate / 1000).toFixed(1)} kHz
            </span>
            <button
              onClick={clearBuffer}
              title="Clear RAM Buffer"
              className="p-1.5 rounded-lg text-gray-400 hover:text-white hover:bg-[#232838] transition-colors"
            >
              <RotateCcw className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        <div className="bg-[#0B0D12] border border-[#232838]/80 rounded-xl p-3">
          <Waveform
            data={telemetry.waveform}
            active={telemetry.is_capturing}
            height={108}
          />
        </div>

        <div className="mt-3.5 grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1">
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
            <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1">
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

      {/* Quick Audio Controls: Replay Source + External Mic + Noise Suppression/Gate */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        {/* 1. Replay Source */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-4 space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold flex items-center gap-2">
              <MonitorSpeaker className="w-4 h-4 text-blue-400" />
              Replay Source
            </h2>
            <button
              onClick={() => setActivePage("devices")}
              className="text-[11px] text-blue-400 hover:text-blue-300 font-medium"
            >
              Semua Device
            </button>
          </div>

          <select
            value={settings.secondary_input_device ?? "loopback:"}
            onChange={(e) =>
              updateSettings({ secondary_input_device: e.target.value })
            }
            className="w-full px-3 py-2 rounded-xl bg-[#0B0D12] border border-[#232838] text-xs text-white focus:border-blue-500 focus:outline-none"
          >
            <option value="loopback:">
              Default Desktop Audio (WASAPI Loopback)
            </option>
            {devices.outputs.map((d) => (
              <option key={`dash-lb-${d.id}`} value={`loopback:${d.id}`}>
                [Desktop] {d.name}
              </option>
            ))}
            {devices.inputs.map((d) => (
              <option key={`dash-in-${d.id}`} value={`input:${d.id}`}>
                [Stereo Mix / Input] {d.name}
              </option>
            ))}
          </select>

          <div className="space-y-1">
            <div className="flex items-center justify-between text-[11px]">
              <span className="text-gray-400">Gain Replay</span>
              <span className="font-mono text-blue-300">
                {Math.round(settings.secondary_gain * 100)}%
              </span>
            </div>
            <input
              type="range"
              min={0}
              max={3}
              step={0.05}
              value={settings.secondary_gain}
              onChange={(e) =>
                updateSettings({ secondary_gain: parseFloat(e.target.value) })
              }
              className="rx-slider w-full"
            />
          </div>
        </div>

        {/* 2. External Mic (Hear Myself) */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-4 space-y-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-semibold flex items-center gap-2">
              <Mic className="w-4 h-4 text-violet-400" />
              External Mic
            </h2>
            <button
              onClick={() =>
                updateSettings({
                  hear_myself_enabled: !settings.hear_myself_enabled,
                })
              }
              className={`w-10 h-5 rounded-full transition-colors p-0.5 ${
                settings.hear_myself_enabled ? "bg-violet-600" : "bg-gray-700"
              }`}
              title="Toggle Hear Myself"
            >
              <div
                className={`w-4 h-4 rounded-full bg-white transition-transform ${
                  settings.hear_myself_enabled
                    ? "translate-x-5"
                    : "translate-x-0"
                }`}
              />
            </button>
          </div>

          <select
            value={settings.input_device ?? ""}
            onChange={(e) =>
              updateSettings({
                input_device: e.target.value ? e.target.value : null,
              })
            }
            className="w-full px-3 py-2 rounded-xl bg-[#0B0D12] border border-[#232838] text-xs text-white focus:border-violet-500 focus:outline-none"
          >
            <option value="">System Default Microphone</option>
            {devices.inputs.map((d) => (
              <option key={`dash-mic-${d.id}`} value={d.id}>
                {d.name}
                {d.is_default ? " (Default)" : ""}
                {d.is_virtual ? " [Virtual]" : ""}
              </option>
            ))}
          </select>

          <div className="grid grid-cols-2 gap-2.5">
            <div className="space-y-1">
              <div className="flex items-center justify-between text-[10px]">
                <span className="text-gray-400">Mic Gain</span>
                <span className="font-mono text-violet-300">
                  {Math.round(settings.mic_gain * 100)}%
                </span>
              </div>
              <input
                type="range"
                min={0}
                max={3}
                step={0.05}
                value={settings.mic_gain}
                onChange={(e) =>
                  updateSettings({ mic_gain: parseFloat(e.target.value) })
                }
                className="rx-slider w-full"
              />
            </div>

            <div className="space-y-1">
              <div className="flex items-center justify-between text-[10px]">
                <span className="text-gray-400">Monitor Vol</span>
                <span className="font-mono text-violet-300">
                  {Math.round(settings.hear_myself_volume * 100)}%
                </span>
              </div>
              <input
                type="range"
                min={0}
                max={2}
                step={0.05}
                value={settings.hear_myself_volume}
                onChange={(e) =>
                  updateSettings({
                    hear_myself_volume: parseFloat(e.target.value),
                  })
                }
                className="rx-slider w-full"
              />
            </div>
          </div>

          <div className="h-1.5 rounded-full bg-[#0B0D12] border border-[#232838] overflow-hidden">
            <div
              className="h-full rounded-full bg-gradient-to-r from-emerald-400 via-violet-500 to-fuchsia-400 transition-[width] duration-75"
              style={{
                width: `${
                  telemetry.hear_myself_active
                    ? Math.min(100, telemetry.hear_myself_level * 150)
                    : 0
                }%`,
              }}
            />
          </div>
        </div>

        {/* 3. Noise Suppression & Noise Gate */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-4 space-y-2.5">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-semibold flex items-center gap-2">
              <Sparkles className="w-4 h-4 text-emerald-400" />
              Noise Filter
            </h2>
            <button
              onClick={() => setBindingGateKey((v) => !v)}
              onKeyDown={(e) =>
                bindingGateKey ? handleGateKeyCapture(e) : undefined
              }
              title="Keybind toggle Noise Gate (Backspace hapus)"
              className={`px-2 py-1 rounded-lg border text-[10px] font-mono flex items-center gap-1 transition-all ${
                bindingGateKey
                  ? "bg-amber-500/20 border-amber-400 text-amber-200 animate-pulse"
                  : settings.hotkey_noise_gate
                  ? "bg-[#0B0D12] border-emerald-500/40 text-emerald-300"
                  : "bg-[#0B0D12] border-[#232838] text-gray-500 hover:text-gray-300"
              }`}
            >
              <Keyboard className="w-3 h-3" />
              {bindingGateKey
                ? "Tekan key"
                : settings.hotkey_noise_gate || "Gate Key"}
            </button>
          </div>

          {/* Noise Suppression */}
          <div className="space-y-1">
            <div className="flex items-center justify-between text-[11px]">
              <span className="text-gray-300">Noise Suppression</span>
              <div className="flex items-center gap-2">
                <span className="font-mono text-emerald-300">
                  {Math.round(settings.noise_suppression_level * 100)}%
                </span>
                <button
                  onClick={() =>
                    updateSettings({
                      noise_suppression_enabled:
                        !settings.noise_suppression_enabled,
                    })
                  }
                  className={`w-8 h-4 rounded-full transition-colors p-0.5 ${
                    settings.noise_suppression_enabled
                      ? "bg-emerald-600"
                      : "bg-gray-700"
                  }`}
                >
                  <div
                    className={`w-3 h-3 rounded-full bg-white transition-transform ${
                      settings.noise_suppression_enabled
                        ? "translate-x-4"
                        : "translate-x-0"
                    }`}
                  />
                </button>
              </div>
            </div>
            <input
              type="range"
              min={0.1}
              max={1}
              step={0.05}
              value={settings.noise_suppression_level}
              onChange={(e) =>
                updateSettings({
                  noise_suppression_level: parseFloat(e.target.value),
                })
              }
              className="rx-slider w-full"
            />
          </div>

          {/* Noise Gate */}
          <div className="space-y-1 pt-1 border-t border-[#232838]">
            <div className="flex items-center justify-between text-[11px]">
              <span className="text-gray-300">Noise Gate</span>
              <div className="flex items-center gap-2">
                <span className="font-mono text-emerald-300">
                  {settings.noise_gate_threshold_db} dB
                </span>
                <button
                  onClick={() =>
                    updateSettings({
                      noise_gate_enabled: !settings.noise_gate_enabled,
                    })
                  }
                  className={`w-8 h-4 rounded-full transition-colors p-0.5 ${
                    settings.noise_gate_enabled
                      ? "bg-emerald-600"
                      : "bg-gray-700"
                  }`}
                >
                  <div
                    className={`w-3 h-3 rounded-full bg-white transition-transform ${
                      settings.noise_gate_enabled
                        ? "translate-x-4"
                        : "translate-x-0"
                    }`}
                  />
                </button>
              </div>
            </div>
            <input
              type="range"
              min={-65}
              max={-10}
              step={1}
              value={settings.noise_gate_threshold_db}
              onChange={(e) =>
                updateSettings({
                  noise_gate_threshold_db: parseInt(e.target.value, 10),
                })
              }
              className="rx-slider w-full"
            />
          </div>

          <button
            onClick={() =>
              updateSettings({
                apply_dsp_to_replay: !settings.apply_dsp_to_replay,
              })
            }
            className={`w-full py-1 rounded-lg border text-[10px] transition-colors ${
              settings.apply_dsp_to_replay
                ? "bg-violet-500/15 border-violet-500/40 text-violet-300"
                : "bg-[#0B0D12] border-[#232838] text-gray-500 hover:text-gray-300"
            }`}
          >
            {settings.apply_dsp_to_replay
              ? "Filter Aktif di Replay & Mic"
              : "Filter Hanya di Mic (Hear Myself)"}
          </button>
        </div>
      </div>

      {/* Bottom Grid: Compact Recent Recordings + Global Shortcuts */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        <div className="lg:col-span-2 bg-[#171B25] border border-[#232838] rounded-2xl p-4">
          <div className="flex items-center justify-between mb-2.5">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-gray-400 flex items-center gap-1.5">
              <Disc3 className="w-3.5 h-3.5 text-violet-400" />
              Recent Recordings
            </h2>
            <button
              onClick={() => setActivePage("recordings")}
              className="text-[11px] text-violet-400 hover:text-violet-300 font-medium"
            >
              View all
            </button>
          </div>

          {recentClips.length === 0 ? (
            <div className="py-5 text-center text-xs text-gray-500 border border-dashed border-[#232838] rounded-xl">
              Belum ada rekaman. Aktifkan capture lalu tekan{" "}
              <span className="text-gray-300 font-medium">
                {settings.hotkey_save}
              </span>
              .
            </div>
          ) : (
            <div className="space-y-1.5">
              {recentClips.map((clip) => {
                const isPlaying = playingIds.includes(clip.id);
                return (
                  <div
                    key={clip.id}
                    className="flex items-center justify-between px-3 py-1.5 rounded-lg bg-[#0B0D12]/70 border border-[#232838] hover:border-violet-500/35 transition-colors"
                  >
                    <div className="flex items-center gap-2.5 min-w-0">
                      <button
                        onClick={() =>
                          isPlaying ? stopClip(clip.id) : playClip(clip.id)
                        }
                        className={`w-6 h-6 rounded-md flex items-center justify-center shrink-0 transition-all ${
                          isPlaying
                            ? "bg-red-500/20 text-red-400 border border-red-500/40"
                            : "bg-violet-500/15 text-violet-300 hover:bg-violet-500/30 border border-violet-500/30"
                        }`}
                      >
                        {isPlaying ? (
                          <Square className="w-3 h-3 fill-current" />
                        ) : (
                          <Play className="w-3 h-3 fill-current ml-0.5" />
                        )}
                      </button>
                      <span className="text-xs font-medium text-white truncate">
                        {clip.name}
                      </span>
                      <span className="text-[11px] text-gray-500 shrink-0">
                        {formatDuration(clip.duration_secs)}
                      </span>
                    </div>

                    {clip.shortcut && (
                      <span className="text-[10px] px-1.5 py-0.5 rounded bg-[#171B25] border border-[#232838] font-mono text-blue-300 shrink-0">
                        {clip.shortcut}
                      </span>
                    )}
                  </div>
                );
              })}
            </div>
          )}
        </div>

        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-4 flex flex-col gap-2.5">
          <div className="flex items-center justify-between">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-gray-400 flex items-center gap-1.5">
              <Keyboard className="w-3.5 h-3.5 text-blue-400" />
              Global Shortcuts
            </h2>
            <button
              onClick={() => setActivePage("settings")}
              className="text-[11px] text-blue-400 hover:text-blue-300 font-medium"
            >
              Configure
            </button>
          </div>

          <div className="space-y-1.5 text-xs">
            <div className="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Save Last {maxSecs}s</span>
              <kbd className="px-1.5 py-0.5 rounded bg-violet-500/15 border border-violet-500/35 font-mono text-[11px] text-violet-300 font-semibold">
                {settings.hotkey_save}
              </kbd>
            </div>
            <div className="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Play Last Recording</span>
              <kbd className="px-1.5 py-0.5 rounded bg-blue-500/15 border border-blue-500/35 font-mono text-[11px] text-blue-300 font-semibold">
                {settings.hotkey_play_last}
              </kbd>
            </div>
            <div className="flex items-center justify-between px-2.5 py-1.5 rounded-lg bg-[#0B0D12]/70 border border-[#232838]">
              <span className="text-gray-300">Stop Playback</span>
              <kbd className="px-1.5 py-0.5 rounded bg-red-500/15 border border-red-500/35 font-mono text-[11px] text-red-300 font-semibold">
                {settings.hotkey_stop}
              </kbd>
            </div>
          </div>

          {shortcutClips.length > 0 && (
            <div className="pt-1.5 border-t border-[#232838]">
              <div className="text-[10px] text-gray-500 mb-1 flex items-center gap-1">
                <Volume2 className="w-3 h-3" />
                Soundboard Clips
              </div>
              <div className="space-y-1">
                {shortcutClips.map((c) => (
                  <div
                    key={c.id}
                    className="flex items-center justify-between text-[11px]"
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
