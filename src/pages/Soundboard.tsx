import { open } from "@tauri-apps/plugin-dialog";
import {
  Check,
  Edit3,
  Keyboard,
  Play,
  Repeat,
  Search,
  Square,
  Trash2,
  Upload,
  Volume2,
  X,
} from "lucide-react";
import { useMemo, useState } from "react";
import { useReplayXStore } from "../stores/useReplayXStore";
import type { SoundClip } from "../types";

export function Soundboard() {
  const clips = useReplayXStore((s) => s.clips);
  const playingIds = useReplayXStore((s) => s.playingIds);
  const playClip = useReplayXStore((s) => s.playClip);
  const stopClip = useReplayXStore((s) => s.stopClip);
  const stopAll = useReplayXStore((s) => s.stopAll);
  const renameClip = useReplayXStore((s) => s.renameClip);
  const deleteClip = useReplayXStore((s) => s.deleteClip);
  const updateClip = useReplayXStore((s) => s.updateClip);
  const importFile = useReplayXStore((s) => s.importFile);

  const [query, setQuery] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draftName, setDraftName] = useState("");
  const [bindingId, setBindingId] = useState<string | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return clips;
    return clips.filter(
      (c) =>
        c.name.toLowerCase().includes(q) ||
        (c.shortcut?.toLowerCase().includes(q) ?? false)
    );
  }, [clips, query]);

  const handleImport = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Audio Files", extensions: ["wav", "mp3", "ogg"] }],
    });
    if (typeof selected === "string") {
      await importFile(selected);
    }
  };

  const startRename = (clip: SoundClip) => {
    setEditingId(clip.id);
    setDraftName(clip.name);
  };

  const commitRename = async (clipId: string) => {
    if (draftName.trim()) {
      await renameClip(clipId, draftName.trim());
    }
    setEditingId(null);
  };

  const handleHotkeyCapture = async (
    e: React.KeyboardEvent,
    clipId: string
  ) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      setBindingId(null);
      return;
    }
    if (e.key === "Backspace" || e.key === "Delete") {
      await updateClip(clipId, { shortcut: null });
      setBindingId(null);
      return;
    }
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    await updateClip(clipId, { shortcut: parts.join("+") });
    setBindingId(null);
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Soundboard</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Play, loop, bind shortcuts, and manage all your voice clips
          </p>
        </div>
        <div className="flex items-center gap-2.5">
          {playingIds.length > 0 && (
            <button
              onClick={stopAll}
              className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-red-500/15 hover:bg-red-500/25 border border-red-500/35 text-red-300 text-sm font-semibold transition-all"
            >
              <Square className="w-4 h-4 fill-current" />
              Stop All
            </button>
          )}
          <button
            onClick={handleImport}
            className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-gradient-to-r from-violet-600 to-blue-600 hover:from-violet-500 hover:to-blue-500 text-white text-sm font-semibold shadow-glow transition-all"
          >
            <Upload className="w-4 h-4" />
            Import WAV / MP3 / OGG
          </button>
        </div>
      </div>

      {/* Search */}
      <div className="relative">
        <Search className="w-4 h-4 text-gray-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search sounds by name or shortcut..."
          className="w-full pl-10 pr-4 py-2.5 rounded-xl bg-[#171B25] border border-[#232838] focus:border-violet-500/60 focus:outline-none text-sm text-white placeholder-gray-500"
        />
      </div>

      {/* Grid */}
      {filtered.length === 0 ? (
        <div className="py-16 text-center bg-[#171B25] border border-dashed border-[#232838] rounded-2xl">
          <Volume2 className="w-8 h-8 text-gray-600 mx-auto mb-3" />
          <p className="text-sm text-gray-400">
            {clips.length === 0
              ? "Your soundboard is empty. Save a 15s replay or import an audio file."
              : "No sounds match your search."}
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {filtered.map((clip) => {
            const isPlaying = playingIds.includes(clip.id);
            const isEditing = editingId === clip.id;
            const isBinding = bindingId === clip.id;

            return (
              <div
                key={clip.id}
                className={`bg-[#171B25] rounded-2xl p-4 border transition-all flex flex-col gap-3 ${
                  isPlaying
                    ? "border-violet-500/70 shadow-glow"
                    : "border-[#232838] hover:border-[#343c54]"
                }`}
              >
                {/* Top row: name + actions */}
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0 flex-1">
                    {isEditing ? (
                      <div className="flex items-center gap-1.5">
                        <input
                          autoFocus
                          value={draftName}
                          onChange={(e) => setDraftName(e.target.value)}
                          onKeyDown={(e) => {
                            if (e.key === "Enter") commitRename(clip.id);
                            if (e.key === "Escape") setEditingId(null);
                          }}
                          className="w-full px-2 py-1 rounded-lg bg-[#0B0D12] border border-violet-500 text-sm text-white focus:outline-none"
                        />
                        <button
                          onClick={() => commitRename(clip.id)}
                          className="p-1 text-emerald-400 hover:bg-emerald-500/15 rounded"
                        >
                          <Check className="w-4 h-4" />
                        </button>
                        <button
                          onClick={() => setEditingId(null)}
                          className="p-1 text-gray-400 hover:bg-gray-700/40 rounded"
                        >
                          <X className="w-4 h-4" />
                        </button>
                      </div>
                    ) : (
                      <>
                        <div className="font-semibold text-sm text-white truncate">
                          {clip.name}
                        </div>
                        <div className="text-[11px] text-gray-500 mt-0.5 flex items-center gap-2">
                          <span>{clip.duration_secs.toFixed(1)}s</span>
                          <span>•</span>
                          <span className="uppercase text-[10px]">
                            {clip.source === "recording" ? "Replay" : "Import"}
                          </span>
                        </div>
                      </>
                    )}
                  </div>

                  {!isEditing && (
                    <div className="flex items-center gap-1 shrink-0">
                      <button
                        onClick={() => startRename(clip)}
                        title="Rename"
                        className="p-1.5 rounded-lg text-gray-400 hover:text-white hover:bg-[#232838]"
                      >
                        <Edit3 className="w-3.5 h-3.5" />
                      </button>
                      <button
                        onClick={() => deleteClip(clip.id)}
                        title="Delete"
                        className="p-1.5 rounded-lg text-gray-400 hover:text-red-400 hover:bg-red-500/10"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  )}
                </div>

                {/* Volume slider */}
                <div className="flex items-center gap-2.5">
                  <Volume2 className="w-3.5 h-3.5 text-gray-400 shrink-0" />
                  <input
                    type="range"
                    min={0}
                    max={2}
                    step={0.05}
                    value={clip.volume}
                    onChange={(e) =>
                      updateClip(clip.id, { volume: parseFloat(e.target.value) })
                    }
                    className="rx-slider flex-1"
                  />
                  <span className="text-[11px] font-mono text-gray-400 w-9 text-right">
                    {Math.round(clip.volume * 100)}%
                  </span>
                </div>

                {/* Controls row */}
                <div className="flex items-center gap-2 pt-1">
                  <button
                    onClick={() =>
                      isPlaying ? stopClip(clip.id) : playClip(clip.id)
                    }
                    className={`flex-1 flex items-center justify-center gap-2 py-2 rounded-xl text-xs font-semibold transition-all ${
                      isPlaying
                        ? "bg-red-500/20 hover:bg-red-500/30 border border-red-500/40 text-red-300"
                        : "bg-violet-600/20 hover:bg-violet-600/35 border border-violet-500/35 text-violet-200"
                    }`}
                  >
                    {isPlaying ? (
                      <>
                        <Square className="w-3.5 h-3.5 fill-current" />
                        Stop
                      </>
                    ) : (
                      <>
                        <Play className="w-3.5 h-3.5 fill-current" />
                        Play
                      </>
                    )}
                  </button>

                  <button
                    onClick={() =>
                      updateClip(clip.id, { looping: !clip.looping })
                    }
                    title="Toggle Loop"
                    className={`p-2 rounded-xl border transition-all ${
                      clip.looping
                        ? "bg-blue-500/20 border-blue-500/50 text-blue-300"
                        : "bg-[#0B0D12] border-[#232838] text-gray-400 hover:text-white"
                    }`}
                  >
                    <Repeat className="w-3.5 h-3.5" />
                  </button>

                  <button
                    onClick={() => setBindingId(isBinding ? null : clip.id)}
                    onKeyDown={(e) =>
                      isBinding ? handleHotkeyCapture(e, clip.id) : undefined
                    }
                    title="Assign global shortcut (Backspace clears)"
                    className={`px-2.5 py-2 rounded-xl border text-[11px] font-mono transition-all flex items-center gap-1 ${
                      isBinding
                        ? "bg-amber-500/20 border-amber-400 text-amber-200 animate-pulse"
                        : clip.shortcut
                        ? "bg-[#0B0D12] border-blue-500/40 text-blue-300"
                        : "bg-[#0B0D12] border-[#232838] text-gray-500 hover:text-gray-300"
                    }`}
                  >
                    <Keyboard className="w-3 h-3" />
                    {isBinding ? "Press key" : clip.shortcut || "Key"}
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
