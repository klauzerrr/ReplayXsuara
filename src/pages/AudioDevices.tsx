import {
  AppWindow,
  Cable,
  Ear,
  ExternalLink,
  Headphones,
  Mic,
  MonitorSpeaker,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Volume2,
} from "lucide-react";
import { useReplayXStore } from "../stores/useReplayXStore";

export function AudioDevices() {
  const devices = useReplayXStore((s) => s.devices);
  const settings = useReplayXStore((s) => s.settings);
  const telemetry = useReplayXStore((s) => s.telemetry);
  const updateSettings = useReplayXStore((s) => s.updateSettings);
  const refreshDevices = useReplayXStore((s) => s.refreshDevices);
  const reconnectAudio = useReplayXStore((s) => s.reconnectAudio);
  const openWindowsAppVolume = useReplayXStore((s) => s.openWindowsAppVolume);

  const virtualOutputs = devices.outputs.filter((d) => d.is_virtual);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Audio Devices</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Desktop/Stereo Mix hanya untuk rekam soundboard; External Mic hanya
            untuk dengar suara sendiri (Hear Myself)
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={refreshDevices}
            className="flex items-center gap-2 px-3.5 py-2 rounded-xl bg-[#171B25] hover:bg-[#1E2330] border border-[#232838] text-xs font-medium text-gray-200 transition-colors"
          >
            <RefreshCw className="w-3.5 h-3.5 text-blue-400" />
            Refresh
          </button>
          <button
            onClick={reconnectAudio}
            className="flex items-center gap-2 px-3.5 py-2 rounded-xl bg-violet-600/20 hover:bg-violet-600/35 border border-violet-500/40 text-xs font-semibold text-violet-200 transition-colors"
          >
            Reconnect Stream
          </button>
        </div>
      </div>

      {/* Main Devices Grid */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
        {/* Column 1: Dual Inputs (Separated) */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-5">
          {/* SOURCE 1: Desktop / Stereo Mix -> Replay Buffer / Soundboard */}
          <div className="p-4 rounded-xl bg-[#0B0D12]/80 border border-blue-500/30 space-y-3.5">
            <div className="flex items-center gap-2.5">
              <div className="w-8 h-8 rounded-lg bg-blue-500/15 border border-blue-500/30 flex items-center justify-center shrink-0">
                <MonitorSpeaker className="w-4 h-4 text-blue-400" />
              </div>
              <div>
                <h2 className="text-sm font-semibold text-white">
                  Replay Source — Desktop / Stereo Mix
                </h2>
                <p className="text-[11px] text-gray-400">
                  Merekam suara orang (Roblox / Discord / PC) langsung jadi
                  soundboard. <span className="text-emerald-400">Mic kamu tidak ikut kerekam.</span>
                </p>
              </div>
            </div>

            <select
              value={settings.secondary_input_device ?? "loopback:"}
              onChange={(e) =>
                updateSettings({
                  secondary_input_device: e.target.value,
                })
              }
              className="w-full px-3 py-2.5 rounded-xl bg-[#171B25] border border-[#232838] text-xs text-white focus:border-blue-500 focus:outline-none"
            >
              <option value="loopback:">
                Default Desktop Audio (WASAPI Loopback)
              </option>
              {devices.outputs.map((d) => (
                <option key={`lb-${d.id}`} value={`loopback:${d.id}`}>
                  [Desktop] {d.name}
                </option>
              ))}
              {devices.inputs.map((d) => (
                <option key={`in-${d.id}`} value={`input:${d.id}`}>
                  [Stereo Mix / Input] {d.name}
                </option>
              ))}
            </select>

            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-xs">
                <span className="text-gray-400">Desktop / Stereo Gain</span>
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
                  updateSettings({
                    secondary_gain: parseFloat(e.target.value),
                  })
                }
                className="rx-slider w-full"
              />
            </div>

            {/* Live Replay Level Meter */}
            <div>
              <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1">
                <span>Live Desktop / Stereo Level</span>
                <span className="font-mono">
                  {telemetry.is_capturing
                    ? `${Math.round(telemetry.level * 100)}%`
                    : "Standby"}
                </span>
              </div>
              <div className="h-2 rounded-full bg-[#171B25] border border-[#232838] overflow-hidden">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-blue-500 via-cyan-400 to-violet-500 transition-[width] duration-75"
                  style={{
                    width: `${
                      telemetry.is_capturing
                        ? Math.min(100, telemetry.level * 100)
                        : 0
                    }%`,
                  }}
                />
              </div>
            </div>

            {telemetry.error && (
              <div className="text-[11px] text-red-300 bg-red-500/10 border border-red-500/30 rounded-lg px-2.5 py-2">
                {telemetry.error}
              </div>
            )}

            {/* Optional 2nd App Audio Source */}
            <div className="pt-3 border-t border-[#232838] space-y-2.5">
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <AppWindow className="w-3.5 h-3.5 text-cyan-400" />
                  <div>
                    <div className="text-xs font-semibold text-gray-200">
                      Audio Aplikasi Tambahan (Opsional)
                    </div>
                    <div className="text-[10px] text-gray-500">
                      Rekam sumber audio app kedua (mis. rute app via VB-Cable)
                    </div>
                  </div>
                </div>
                <button
                  onClick={() =>
                    updateSettings({
                      app_audio_enabled: !settings.app_audio_enabled,
                    })
                  }
                  className={`w-10 h-5 rounded-full transition-colors p-0.5 shrink-0 ${
                    settings.app_audio_enabled ? "bg-cyan-600" : "bg-gray-700"
                  }`}
                >
                  <div
                    className={`w-4 h-4 rounded-full bg-white transition-transform ${
                      settings.app_audio_enabled
                        ? "translate-x-5"
                        : "translate-x-0"
                    }`}
                  />
                </button>
              </div>

              {settings.app_audio_enabled && (
                <div className="space-y-2">
                  <select
                    value={settings.app_audio_device ?? "loopback:"}
                    onChange={(e) =>
                      updateSettings({ app_audio_device: e.target.value })
                    }
                    className="w-full px-3 py-2 rounded-lg bg-[#171B25] border border-[#232838] text-xs text-white focus:border-cyan-500 focus:outline-none"
                  >
                    <option value="loopback:">
                      Default Desktop Output (Loopback)
                    </option>
                    {devices.outputs.map((d) => (
                      <option key={`app-lb-${d.id}`} value={`loopback:${d.id}`}>
                        [App Output] {d.name}
                      </option>
                    ))}
                    {devices.inputs.map((d) => (
                      <option key={`app-in-${d.id}`} value={`input:${d.id}`}>
                        [Virtual / Input] {d.name}
                      </option>
                    ))}
                  </select>

                  <div className="flex items-center gap-2">
                    <span className="text-[11px] text-gray-400">Gain</span>
                    <input
                      type="range"
                      min={0}
                      max={3}
                      step={0.05}
                      value={settings.app_audio_gain}
                      onChange={(e) =>
                        updateSettings({
                          app_audio_gain: parseFloat(e.target.value),
                        })
                      }
                      className="rx-slider flex-1"
                    />
                    <span className="text-[11px] font-mono text-cyan-300 w-9 text-right">
                      {Math.round(settings.app_audio_gain * 100)}%
                    </span>
                  </div>
                </div>
              )}

              <button
                onClick={openWindowsAppVolume}
                className="w-full flex items-center justify-center gap-1.5 py-2 rounded-lg bg-[#171B25] hover:bg-[#1E2330] border border-[#232838] text-[11px] font-medium text-cyan-300 transition-colors"
              >
                <ExternalLink className="w-3 h-3" />
                Atur Output Per-Aplikasi di Windows
              </button>
            </div>
          </div>

          {/* SOURCE 2: External Microphone -> Hear Myself ONLY */}
          <div className="p-4 rounded-xl bg-[#0B0D12]/80 border border-violet-500/30 space-y-3.5">
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2.5">
                <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/30 flex items-center justify-center shrink-0">
                  <Mic className="w-4 h-4 text-violet-400" />
                </div>
                <div>
                  <h2 className="text-sm font-semibold text-white">
                    External Mic — Hear Myself
                  </h2>
                  <p className="text-[11px] text-gray-400">
                    Dengar suara sendiri langsung (seperti Voicemod).{" "}
                    <span className="text-violet-300">Tidak masuk rekaman.</span>
                  </p>
                </div>
              </div>
              <button
                onClick={() =>
                  updateSettings({
                    hear_myself_enabled: !settings.hear_myself_enabled,
                  })
                }
                className={`w-11 h-6 rounded-full transition-colors p-0.5 shrink-0 ${
                  settings.hear_myself_enabled ? "bg-violet-600" : "bg-gray-700"
                }`}
              >
                <div
                  className={`w-5 h-5 rounded-full bg-white transition-transform ${
                    settings.hear_myself_enabled
                      ? "translate-x-5"
                      : "translate-x-0"
                  }`}
                />
              </button>
            </div>

            <div className="space-y-1.5">
              <label className="text-xs text-gray-400">
                Select External Microphone
              </label>
              <select
                value={settings.input_device ?? ""}
                onChange={(e) =>
                  updateSettings({
                    input_device: e.target.value ? e.target.value : null,
                  })
                }
                className="w-full px-3 py-2.5 rounded-xl bg-[#171B25] border border-[#232838] text-xs text-white focus:border-violet-500 focus:outline-none"
              >
                <option value="">System Default Microphone</option>
                {devices.inputs.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                    {d.is_default ? " (Default)" : ""}
                    {d.is_virtual ? " [Virtual]" : ""}
                  </option>
                ))}
              </select>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div className="space-y-1">
                <div className="flex items-center justify-between text-[11px]">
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
                <div className="flex items-center justify-between text-[11px]">
                  <span className="text-gray-400 flex items-center gap-1">
                    <Ear className="w-3 h-3" />
                    Monitor Vol
                  </span>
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

            {/* Live Hear Myself Meter */}
            <div>
              <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1">
                <span>Live External Mic Meter</span>
                <span className="font-mono">
                  {telemetry.hear_myself_active
                    ? `${Math.round(telemetry.hear_myself_level * 100)}%`
                    : "Off"}
                </span>
              </div>
              <div className="h-2 rounded-full bg-[#171B25] border border-[#232838] overflow-hidden">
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

            {telemetry.hear_myself_error && (
              <div className="text-[11px] text-red-300 bg-red-500/10 border border-red-500/30 rounded-lg px-2.5 py-2">
                {telemetry.hear_myself_error}
              </div>
            )}

            <p className="text-[11px] text-amber-300/80">
              Gunakan <strong>headset</strong> saat mengaktifkan Hear Myself
              agar tidak terjadi suara dengung/echo dari speaker.
            </p>
          </div>
        </div>

        {/* Column 2: Output / Virtual Microphone */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-5">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-blue-500/15 border border-blue-500/30 flex items-center justify-center">
              <Headphones className="w-4 h-4 text-blue-400" />
            </div>
            <div>
              <h2 className="text-sm font-semibold">
                Output & Virtual Microphone
              </h2>
              <p className="text-[11px] text-gray-500">
                Route soundboard clips to VB-Cable / Voicemeeter or speakers
              </p>
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="text-xs text-gray-400">
              Primary Playback Output Device (Soundboard → Discord/Roblox)
            </label>
            <select
              value={settings.output_device ?? ""}
              onChange={(e) =>
                updateSettings({
                  output_device: e.target.value ? e.target.value : null,
                })
              }
              className="w-full px-3 py-2.5 rounded-xl bg-[#0B0D12] border border-[#232838] text-sm text-white focus:border-blue-500 focus:outline-none"
            >
              <option value="">System Default Speakers / Headphones</option>
              {devices.outputs.map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                  {d.is_virtual ? " [Virtual Mic Input]" : ""}
                  {d.is_default ? " (Default)" : ""}
                </option>
              ))}
            </select>
            {virtualOutputs.length > 0 ? (
              <p className="text-[11px] text-emerald-400 flex items-center gap-1.5 mt-1">
                <Cable className="w-3.5 h-3.5" />
                Detected {virtualOutputs.length} virtual audio device(s). Select
                it above to feed Discord or Roblox Voice Chat.
              </p>
            ) : (
              <p className="text-[11px] text-gray-500 mt-1">
                Tip: Install VB-Cable or Voicemeeter to send soundboard clips
                into Discord / Roblox Voice Chat.
              </p>
            )}
          </div>

          {/* Local Monitor (for Soundboard + Hear Myself output) */}
          <div className="p-3.5 rounded-xl bg-[#0B0D12]/80 border border-[#232838] space-y-3">
            <div className="flex items-center justify-between">
              <div>
                <div className="text-xs font-semibold text-gray-200">
                  Local Headphones / Monitor Output
                </div>
                <div className="text-[11px] text-gray-500">
                  Dipakai untuk mendengar Soundboard &amp; Hear Myself
                </div>
              </div>
              <button
                onClick={() =>
                  updateSettings({
                    monitor_enabled: !settings.monitor_enabled,
                  })
                }
                className={`w-10 h-5 rounded-full transition-colors p-0.5 ${
                  settings.monitor_enabled ? "bg-violet-600" : "bg-gray-700"
                }`}
              >
                <div
                  className={`w-4 h-4 rounded-full bg-white transition-transform ${
                    settings.monitor_enabled ? "translate-x-5" : "translate-x-0"
                  }`}
                />
              </button>
            </div>

            <select
              value={settings.monitor_device ?? ""}
              onChange={(e) =>
                updateSettings({
                  monitor_device: e.target.value ? e.target.value : null,
                })
              }
              className="w-full px-3 py-2 rounded-lg bg-[#171B25] border border-[#232838] text-xs text-white focus:border-violet-500 focus:outline-none"
            >
              <option value="">System Default Headphones / Speakers</option>
              {devices.outputs
                .filter((d) => !d.is_virtual)
                .map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                  </option>
                ))}
            </select>
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between text-xs">
              <span className="text-gray-400 flex items-center gap-1.5">
                <Volume2 className="w-3.5 h-3.5" />
                Master Soundboard Volume
              </span>
              <span className="font-mono text-blue-300">
                {Math.round(settings.playback_volume * 100)}%
              </span>
            </div>
            <input
              type="range"
              min={0}
              max={2}
              step={0.05}
              value={settings.playback_volume}
              onChange={(e) =>
                updateSettings({ playback_volume: parseFloat(e.target.value) })
              }
              className="rx-slider w-full"
            />
          </div>

          {/* Noise Suppression & Noise Gate DSP */}
          <div className="p-4 rounded-xl bg-[#0B0D12]/80 border border-emerald-500/25 space-y-3.5">
            <div className="flex items-center gap-2">
              <Sparkles className="w-4 h-4 text-emerald-400" />
              <div>
                <div className="text-xs font-semibold text-white">
                  Noise Suppression &amp; Noise Gate
                </div>
                <div className="text-[11px] text-gray-500">
                  Redam suara kipas / dengung &amp; potong noise latar belakang
                </div>
              </div>
            </div>

            {/* Noise Suppression */}
            <div className="space-y-2 pt-1">
              <div className="flex items-center justify-between">
                <span className="text-xs text-gray-300 font-medium">
                  Noise Suppression
                </span>
                <button
                  onClick={() =>
                    updateSettings({
                      noise_suppression_enabled:
                        !settings.noise_suppression_enabled,
                    })
                  }
                  className={`w-10 h-5 rounded-full transition-colors p-0.5 ${
                    settings.noise_suppression_enabled
                      ? "bg-emerald-600"
                      : "bg-gray-700"
                  }`}
                >
                  <div
                    className={`w-4 h-4 rounded-full bg-white transition-transform ${
                      settings.noise_suppression_enabled
                        ? "translate-x-5"
                        : "translate-x-0"
                    }`}
                  />
                </button>
              </div>
              {settings.noise_suppression_enabled && (
                <div className="flex items-center gap-2.5">
                  <span className="text-[11px] text-gray-400">Kekuatan</span>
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
                    className="rx-slider flex-1"
                  />
                  <span className="text-[11px] font-mono text-emerald-300 w-9 text-right">
                    {Math.round(settings.noise_suppression_level * 100)}%
                  </span>
                </div>
              )}
            </div>

            {/* Noise Gate */}
            <div className="space-y-2 pt-2 border-t border-[#232838]">
              <div className="flex items-center justify-between">
                <span className="text-xs text-gray-300 font-medium">
                  Noise Gate
                </span>
                <button
                  onClick={() =>
                    updateSettings({
                      noise_gate_enabled: !settings.noise_gate_enabled,
                    })
                  }
                  className={`w-10 h-5 rounded-full transition-colors p-0.5 ${
                    settings.noise_gate_enabled
                      ? "bg-emerald-600"
                      : "bg-gray-700"
                  }`}
                >
                  <div
                    className={`w-4 h-4 rounded-full bg-white transition-transform ${
                      settings.noise_gate_enabled
                        ? "translate-x-5"
                        : "translate-x-0"
                    }`}
                  />
                </button>
              </div>
              {settings.noise_gate_enabled && (
                <div className="flex items-center gap-2.5">
                  <span className="text-[11px] text-gray-400">Threshold</span>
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
                    className="rx-slider flex-1"
                  />
                  <span className="text-[11px] font-mono text-emerald-300 w-12 text-right">
                    {settings.noise_gate_threshold_db} dB
                  </span>
                </div>
              )}
            </div>

            {/* Apply to Replay option */}
            <div className="flex items-center justify-between pt-2 border-t border-[#232838]">
              <span className="text-[11px] text-gray-400">
                Terapkan juga ke rekaman Replay
              </span>
              <button
                onClick={() =>
                  updateSettings({
                    apply_dsp_to_replay: !settings.apply_dsp_to_replay,
                  })
                }
                className={`w-9 h-5 rounded-full transition-colors p-0.5 ${
                  settings.apply_dsp_to_replay ? "bg-violet-600" : "bg-gray-700"
                }`}
              >
                <div
                  className={`w-4 h-4 rounded-full bg-white transition-transform ${
                    settings.apply_dsp_to_replay
                      ? "translate-x-4"
                      : "translate-x-0"
                  }`}
                />
              </button>
            </div>
          </div>
        </div>
      </div>

      {/* Privacy & Setup Guide */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex items-start gap-3">
        <ShieldCheck className="w-5 h-5 text-emerald-400 shrink-0 mt-0.5" />
        <div className="text-xs text-gray-300 leading-relaxed space-y-1">
          <div className="font-semibold text-white">
            Alur Audio ReplayX (Terpisah &amp; Jernih)
          </div>
          <p className="text-gray-400">
            <strong className="text-blue-300">Replay / Soundboard:</strong>{" "}
            Hanya merekam <strong>Desktop / Stereo Mix</strong> (suara orang di
            Roblox / Discord / PC) tanpa suara mic kamu ikut terekam.{" "}
            <strong className="text-violet-300">Hear Myself:</strong> Menyalurkan{" "}
            <strong>External Mic</strong> langsung ke headset kamu seperti
            Voicemod secara independen.
          </p>
        </div>
      </div>
    </div>
  );
}
