import {
  Check,
  Disc3,
  Edit3,
  FolderOpen,
  Play,
  Square,
  Trash2,
  X,
} from "lucide-react";
import { useState } from "react";
import { useReplayXStore } from "../stores/useReplayXStore";
import type { SoundClip } from "../types";

function formatBytes(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function Recordings() {
  const clips = useReplayXStore((s) => s.clips);
  const bufferSecs = useReplayXStore((s) => s.settings.buffer_duration_secs);
  const playingIds = useReplayXStore((s) => s.playingIds);
  const playClip = useReplayXStore((s) => s.playClip);
  const stopClip = useReplayXStore((s) => s.stopClip);
  const renameClip = useReplayXStore((s) => s.renameClip);
  const deleteClip = useReplayXStore((s) => s.deleteClip);
  const openRecordingsFolder = useReplayXStore((s) => s.openRecordingsFolder);

  const [editingId, setEditingId] = useState<string | null>(null);
  const [draftName, setDraftName] = useState("");

  const startRename = (c: SoundClip) => {
    setEditingId(c.id);
    setDraftName(c.name);
  };

  const commitRename = async (id: string) => {
    if (draftName.trim()) {
      await renameClip(id, draftName.trim());
    }
    setEditingId(null);
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Recordings</h1>
          <p className="text-sm text-gray-400 mt-0.5">
            All saved {bufferSecs}-second WAV replays and imported audio clips
          </p>
        </div>

        <button
          onClick={openRecordingsFolder}
          className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-[#171B25] hover:bg-[#1E2330] border border-[#232838] text-sm font-medium text-gray-200 transition-colors"
        >
          <FolderOpen className="w-4 h-4 text-violet-400" />
          Open Folder
        </button>
      </div>

      {clips.length === 0 ? (
        <div className="py-16 text-center bg-[#171B25] border border-dashed border-[#232838] rounded-2xl">
          <Disc3 className="w-8 h-8 text-gray-600 mx-auto mb-3" />
          <p className="text-sm text-gray-400">
            No saved recordings yet. Press F8 while capturing to save the last{" "}
            {bufferSecs} seconds.
          </p>
        </div>
      ) : (
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl overflow-hidden">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-[#232838] text-left text-[11px] uppercase tracking-wider text-gray-500">
                <th className="py-3 px-4 font-semibold">Clip</th>
                <th className="py-3 px-4 font-semibold">Type</th>
                <th className="py-3 px-4 font-semibold">Duration</th>
                <th className="py-3 px-4 font-semibold">Rate</th>
                <th className="py-3 px-4 font-semibold">Size</th>
                <th className="py-3 px-4 font-semibold text-right">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#232838]/70">
              {clips.map((c) => {
                const isPlaying = playingIds.includes(c.id);
                const isEditing = editingId === c.id;
                return (
                  <tr
                    key={c.id}
                    className="hover:bg-[#1E2330]/60 transition-colors"
                  >
                    <td className="py-3 px-4">
                      {isEditing ? (
                        <div className="flex items-center gap-1.5">
                          <input
                            autoFocus
                            value={draftName}
                            onChange={(e) => setDraftName(e.target.value)}
                            onKeyDown={(e) => {
                              if (e.key === "Enter") commitRename(c.id);
                              if (e.key === "Escape") setEditingId(null);
                            }}
                            className="px-2 py-1 rounded bg-[#0B0D12] border border-violet-500 text-sm text-white focus:outline-none"
                          />
                          <button
                            onClick={() => commitRename(c.id)}
                            className="p-1 text-emerald-400"
                          >
                            <Check className="w-4 h-4" />
                          </button>
                          <button
                            onClick={() => setEditingId(null)}
                            className="p-1 text-gray-400"
                          >
                            <X className="w-4 h-4" />
                          </button>
                        </div>
                      ) : (
                        <div>
                          <div className="font-medium text-white">{c.name}</div>
                          <div className="text-[11px] text-gray-500 font-mono">
                            {c.filename}
                          </div>
                        </div>
                      )}
                    </td>
                    <td className="py-3 px-4">
                      <span
                        className={`text-[11px] px-2 py-0.5 rounded-md font-medium border ${
                          c.source === "recording"
                            ? "bg-violet-500/15 text-violet-300 border-violet-500/30"
                            : "bg-blue-500/15 text-blue-300 border-blue-500/30"
                        }`}
                      >
                        {c.source === "recording" ? "WAV Replay" : "Imported"}
                      </span>
                    </td>
                    <td className="py-3 px-4 font-mono text-gray-300">
                      {c.duration_secs.toFixed(1)}s
                    </td>
                    <td className="py-3 px-4 font-mono text-gray-400">
                      {(c.sample_rate / 1000).toFixed(1)} kHz
                    </td>
                    <td className="py-3 px-4 font-mono text-gray-400">
                      {formatBytes(c.file_size)}
                    </td>
                    <td className="py-3 px-4">
                      <div className="flex items-center justify-end gap-1.5">
                        <button
                          onClick={() =>
                            isPlaying ? stopClip(c.id) : playClip(c.id)
                          }
                          className={`p-2 rounded-lg border transition-colors ${
                            isPlaying
                              ? "bg-red-500/20 border-red-500/40 text-red-300"
                              : "bg-violet-500/15 border-violet-500/30 text-violet-300 hover:bg-violet-500/30"
                          }`}
                          title={isPlaying ? "Stop" : "Play"}
                        >
                          {isPlaying ? (
                            <Square className="w-3.5 h-3.5 fill-current" />
                          ) : (
                            <Play className="w-3.5 h-3.5 fill-current" />
                          )}
                        </button>
                        <button
                          onClick={() => startRename(c)}
                          className="p-2 rounded-lg text-gray-400 hover:text-white hover:bg-[#232838]"
                          title="Rename"
                        >
                          <Edit3 className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={() => deleteClip(c.id)}
                          className="p-2 rounded-lg text-gray-400 hover:text-red-400 hover:bg-red-500/10"
                          title="Delete"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
