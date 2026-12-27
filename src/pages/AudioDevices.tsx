import {
  Cable,
  Headphones,
  Mic,
  RefreshCw,
  ShieldCheck,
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

  const virtualOutputs = devices.outputs.filter((d) => d.is_virtual);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Audio Devices</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Configure microphone capture, virtual audio routing, and monitoring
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
        {/* Input / Microphone */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-5">
          <div className="flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-violet-500/15 border border-violet-500/30 flex items-center justify-center">
              <Mic className="w-4 h-4 text-violet-400" />
            </div>
            <div>
              <h2 className="text-sm font-semibold">Microphone Input</h2>
              <p className="text-[11px] text-gray-500">
                Captured into RAM only when enabled
              </p>
            </div>
          </div>

          <div className="space-y-1.5">
            <label className="text-xs text-gray-400">Select Microphone</label>
            <select
              value={settings.input_device ?? ""}
              onChange={(e) =>
                updateSettings({
                  input_device: e.target.value ? e.target.value : null,
                })
              }
              className="w-full px-3 py-2.5 rounded-xl bg-[#0B0D12] border border-[#232838] text-sm text-white focus:border-violet-500 focus:outline-none"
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

          <div className="space-y-2">
            <div className="flex items-center justify-between text-xs">
              <span className="text-gray-400">Microphone Gain</span>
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

          <div className="space-y-2">
            <label className="text-xs text-gray-400">Sample Rate</label>
            <div className="grid grid-cols-2 gap-2">
              {[44100, 48000].map((sr) => (
                <button
                  key={sr}
                  onClick={() => updateSettings({ sample_rate: sr })}
                  className={`py-2 rounded-xl text-xs font-semibold border transition-all ${
                    settings.sample_rate === sr
                      ? "bg-violet-600/25 border-violet-500/60 text-white"
                      : "bg-[#0B0D12] border-[#232838] text-gray-400 hover:text-white"
                  }`}
                >
                  {(sr / 1000).toFixed(1)} kHz
                </button>
              ))}
            </div>
          </div>

          {/* Live Input Meter */}
          <div>
            <div className="flex items-center justify-between text-[11px] text-gray-400 mb-1.5">
              <span>Live Audio Input Meter</span>
              <span className="font-mono">
                {telemetry.is_capturing
                  ? `${Math.round(telemetry.level * 100)}%`
                  : "Standby"}
              </span>
            </div>
            <div className="h-2.5 rounded-full bg-[#0B0D12] border border-[#232838] overflow-hidden">
              <div
                className="h-full rounded-full bg-gradient-to-r from-emerald-400 via-violet-500 to-fuchsia-400 transition-[width] duration-75"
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
        </div>

        {/* Output / Virtual Microphone */}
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
              Primary Playback Output Device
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

          {/* Local Monitor */}
          <div className="p-3.5 rounded-xl bg-[#0B0D12]/80 border border-[#232838] space-y-3">
            <div className="flex items-center justify-between">
              <div>
                <div className="text-xs font-semibold text-gray-200">
                  Local Audio Monitoring
                </div>
                <div className="text-[11px] text-gray-500">
                  Also hear playback in your headphones while sending to Virtual
                  Mic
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

            {settings.monitor_enabled && (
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
            )}
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between text-xs">
              <span className="text-gray-400 flex items-center gap-1.5">
                <Volume2 className="w-3.5 h-3.5" />
                Master Playback Volume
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
        </div>
      </div>

      {/* Privacy & Setup Guide */}
      <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 flex items-start gap-3">
        <ShieldCheck className="w-5 h-5 text-emerald-400 shrink-0 mt-0.5" />
        <div className="text-xs text-gray-300 leading-relaxed space-y-1">
          <div className="font-semibold text-white">
            Safe Virtual Microphone Integration
          </div>
          <p className="text-gray-400">
            ReplayX never changes your Windows default microphone automatically.
            To use your soundboard in Discord or Roblox Voice Chat: select{" "}
            <span className="text-blue-300 font-medium">
              CABLE Input (VB-Audio Virtual Cable)
            </span>{" "}
            as Primary Playback Output above, enable{" "}
            <span className="text-violet-300 font-medium">
              Local Audio Monitoring
            </span>{" "}
            for your headphones, then choose{" "}
            <span className="text-blue-300 font-medium">CABLE Output</span> as
            your Input Device inside Discord or Roblox.
          </p>
        </div>
      </div>
    </div>
  );
}
