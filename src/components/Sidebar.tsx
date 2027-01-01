import {
  AudioWaveform,
  Disc3,
  Headphones,
  LayoutDashboard,
  Mic,
  MicOff,
  Settings,
  Square,
  Tv,
  Volume2,
} from "lucide-react";
import { useReplayXStore } from "../stores/useReplayXStore";
import type { PageId } from "../types";

const NAV_ITEMS: { id: PageId; label: string; icon: typeof LayoutDashboard }[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "soundboard", label: "Soundboard", icon: Volume2 },
  { id: "recordings", label: "Recordings", icon: Disc3 },
  { id: "overlay", label: "OBS Overlay", icon: Tv },
  { id: "devices", label: "Audio Devices", icon: Headphones },
  { id: "settings", label: "Settings", icon: Settings },
];

export function Sidebar() {
  const activePage = useReplayXStore((s) => s.activePage);
  const setActivePage = useReplayXStore((s) => s.setActivePage);
  const telemetry = useReplayXStore((s) => s.telemetry);
  const playingIds = useReplayXStore((s) => s.playingIds);
  const stopAll = useReplayXStore((s) => s.stopAll);
  const clipsCount = useReplayXStore((s) => s.clips.length);

  return (
    <aside className="w-60 shrink-0 h-full bg-[#11141C] border-r border-[#232838] flex flex-col select-none">
      {/* Brand */}
      <div className="px-5 py-5 flex items-center gap-3 border-b border-[#232838]/70">
        <div className="w-9 h-9 rounded-xl bg-gradient-to-br from-violet-500 to-blue-500 flex items-center justify-center shadow-glow">
          <AudioWaveform className="w-5 h-5 text-white" />
        </div>
        <div>
          <div className="text-[17px] font-bold tracking-tight leading-none">
            Replay<span className="text-violet-400">X</span>
          </div>
          <div className="text-[11px] text-gray-400 mt-1">
            Voice Replay & Soundboard
          </div>
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex-1 px-3 py-4 space-y-1">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activePage === item.id;
          return (
            <button
              key={item.id}
              onClick={() => setActivePage(item.id)}
              className={`w-full flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-medium transition-all ${
                active
                  ? "bg-gradient-to-r from-violet-600/25 to-blue-600/10 text-white border border-violet-500/40 shadow-[0_0_16px_-6px_rgba(139,92,246,0.6)]"
                  : "text-gray-400 hover:text-white hover:bg-[#171B25] border border-transparent"
              }`}
            >
              <span className="flex items-center gap-3">
                <Icon
                  className={`w-4 h-4 ${
                    active ? "text-violet-400" : "text-gray-500"
                  }`}
                />
                {item.label}
              </span>
              {item.id === "soundboard" && clipsCount > 0 && (
                <span className="text-[10px] px-1.5 py-0.5 rounded-md bg-[#232838] text-gray-300 font-semibold">
                  {clipsCount}
                </span>
              )}
            </button>
          );
        })}
      </nav>

      {/* Bottom Status */}
      <div className="p-3 space-y-2 border-t border-[#232838]/70">
        {playingIds.length > 0 && (
          <button
            onClick={stopAll}
            className="w-full flex items-center justify-center gap-2 px-3 py-2 rounded-xl bg-red-500/15 hover:bg-red-500/25 border border-red-500/35 text-red-300 text-xs font-semibold transition-all"
          >
            <Square className="w-3.5 h-3.5 fill-current" />
            Stop All ({playingIds.length})
          </button>
        )}

        <div className="px-3.5 py-3 rounded-xl bg-[#171B25] border border-[#232838]">
          <div className="flex items-center gap-2">
            <span
              className={`w-2 h-2 rounded-full ${
                telemetry.is_capturing
                  ? "bg-emerald-400 shadow-[0_0_8px_#34d399] animate-pulse"
                  : "bg-gray-500"
              }`}
            />
            {telemetry.is_capturing ? (
              <Mic className="w-3.5 h-3.5 text-emerald-400" />
            ) : (
              <MicOff className="w-3.5 h-3.5 text-gray-500" />
            )}
            <span className="text-xs font-semibold text-gray-200">
              {telemetry.is_capturing ? "Mic Live (RAM)" : "Mic Standby"}
            </span>
          </div>
          <div className="text-[11px] text-gray-500 mt-1.5 truncate">
            {telemetry.is_capturing
              ? `${(telemetry.actual_sample_rate / 1000).toFixed(1)} kHz • ${telemetry.memory_mb.toFixed(1)} MB buffer`
              : "No audio captured until enabled"}
          </div>
        </div>
      </div>
    </aside>
  );
}
