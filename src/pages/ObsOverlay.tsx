import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Copy,
  Gift,
  Keyboard,
  Link2,
  Play,
  Square,
  Trash2,
  Tv,
  Upload,
  Volume2,
} from "lucide-react";
import { useEffect, useState } from "react";
import { useReplayXStore } from "../stores/useReplayXStore";
import type {
  OverlayBootstrapResponse,
  OverlaySettings,
  OverlayVideo,
} from "../types";

const POSITIONS = [
  { id: "center", label: "Center" },
  { id: "fullscreen", label: "Fullscreen" },
  { id: "top-left", label: "Top Left" },
  { id: "top-right", label: "Top Right" },
  { id: "bottom-left", label: "Bottom Left" },
  { id: "bottom-right", label: "Bottom Right" },
];

function formatBytes(bytes: number) {
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function ObsOverlay() {
  const pushToast = useReplayXStore((s) => s.pushToast);

  const [videos, setVideos] = useState<OverlayVideo[]>([]);
  const [settings, setSettings] = useState<OverlaySettings>({
    port: 47890,
    max_duration_secs: 60,
    position: "center",
    layout_mode: "horizontal",
    width_pct: 70,
    muted_default: false,
    tiktok_username: "",
  });
  const [overlayUrl, setOverlayUrl] = useState("http://127.0.0.1:47890/overlay");
  const [webhookUrl, setWebhookUrl] = useState("http://127.0.0.1:47890/trigger");
  const [serverError, setServerError] = useState<string | null>(null);
  const [bindingId, setBindingId] = useState<string | null>(null);

  const loadBootstrap = async () => {
    try {
      const data = await invoke<OverlayBootstrapResponse>(
        "get_overlay_bootstrap"
      );
      setVideos(data.videos);
      setSettings(data.settings);
      setOverlayUrl(data.overlay_url);
      setWebhookUrl(data.webhook_url);
      setServerError(data.server_error);
    } catch (err) {
      pushToast("error", `Failed to load OBS overlay: ${String(err)}`);
    }
  };

  useEffect(() => {
    loadBootstrap();
  }, []);

  const copyText = async (text: string, label: string) => {
    try {
      await navigator.clipboard.writeText(text);
      pushToast("success", `${label} disalin ke clipboard`);
    } catch {
      pushToast("error", `Gagal menyalin ${label}`);
    }
  };

  const handleImportVideo = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Video Files", extensions: ["mp4", "webm", "mov"] }],
    });
    if (typeof selected !== "string") return;
    try {
      const video = await invoke<OverlayVideo>("import_overlay_video", {
        sourcePath: selected,
      });
      setVideos((prev) => [video, ...prev]);
      pushToast("success", `Video "${video.name}" ditambahkan ke OBS Overlay`);
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const updateSettings = async (patch: Partial<OverlaySettings>) => {
    const merged = { ...settings, ...patch };
    setSettings(merged);
    try {
      const saved = await invoke<OverlaySettings>("update_overlay_settings", {
        newSettings: merged,
      });
      setSettings(saved);
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const updateVideo = async (
    videoId: string,
    patch: {
      name?: string;
      volume?: number;
      max_duration_secs?: number;
      shortcut?: string | null;
      tiktok_trigger?: string | null;
    }
  ) => {
    setVideos((prev) =>
      prev.map((v) =>
        v.id === videoId
          ? {
              ...v,
              name: patch.name !== undefined ? patch.name : v.name,
              volume: patch.volume !== undefined ? patch.volume : v.volume,
              max_duration_secs:
                patch.max_duration_secs !== undefined
                  ? patch.max_duration_secs
                  : v.max_duration_secs,
              shortcut:
                patch.shortcut !== undefined ? patch.shortcut : v.shortcut,
              tiktok_trigger:
                patch.tiktok_trigger !== undefined
                  ? patch.tiktok_trigger
                  : v.tiktok_trigger,
            }
          : v
      )
    );
    try {
      const updated = await invoke<OverlayVideo>("update_overlay_video", {
        videoId,
        name: patch.name ?? null,
        volume: patch.volume ?? null,
        maxDurationSecs: patch.max_duration_secs ?? null,
        shortcut: patch.shortcut !== undefined ? patch.shortcut : null,
        tiktokTrigger:
          patch.tiktok_trigger !== undefined ? patch.tiktok_trigger : null,
      });
      setVideos((prev) => prev.map((v) => (v.id === updated.id ? updated : v)));
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handlePlay = async (videoId: string) => {
    try {
      const vid = await invoke<OverlayVideo>("play_overlay_video", { videoId });
      pushToast("info", `Memutar "${vid.name}" di OBS Overlay`);
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleStop = async () => {
    try {
      await invoke("stop_overlay_video");
      pushToast("info", "OBS Overlay dihentikan");
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleDelete = async (videoId: string) => {
    try {
      await invoke("delete_overlay_video", { videoId });
      setVideos((prev) => prev.filter((v) => v.id !== videoId));
      pushToast("info", "Video overlay dihapus");
    } catch (err) {
      pushToast("error", String(err));
    }
  };

  const handleHotkeyCapture = async (
    e: React.KeyboardEvent,
    videoId: string
  ) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      setBindingId(null);
      return;
    }
    if (e.key === "Backspace" || e.key === "Delete") {
      await updateVideo(videoId, { shortcut: null });
      setBindingId(null);
      return;
    }
    if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;

    const parts: string[] = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    await updateVideo(videoId, { shortcut: parts.join("+") });
    setBindingId(null);
    pushToast("success", `Hotkey overlay diatur ke ${parts.join("+")}`);
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold tracking-tight flex items-center gap-2.5">
            <Tv className="w-6 h-6 text-violet-400" />
            OBS Video Overlay
          </h1>
          <p className="text-sm text-gray-400 mt-0.5">
            Tampilkan video maksimal 60 detik langsung ke OBS via Browser Source
            dengan keybind atau webhook TikTok LIVE
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <button
            onClick={handleStop}
            className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-red-500/15 hover:bg-red-500/25 border border-red-500/35 text-red-300 text-sm font-semibold transition-all"
          >
            <Square className="w-4 h-4 fill-current" />
            Stop Overlay
          </button>
          <button
            onClick={handleImportVideo}
            className="flex items-center gap-2 px-4 py-2.5 rounded-xl bg-gradient-to-r from-violet-600 to-blue-600 hover:from-violet-500 hover:to-blue-500 text-white text-sm font-semibold shadow-glow transition-all"
          >
            <Upload className="w-4 h-4" />
            Import MP4 / WEBM / MOV
          </button>
        </div>
      </div>

      {serverError && (
        <div className="px-4 py-3 rounded-xl bg-red-500/10 border border-red-500/35 text-red-300 text-sm">
          {serverError}
        </div>
      )}

      {/* Top Row: OBS Browser URL + TikTok LIVE Webhook */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
        {/* OBS Link Card */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-4">
          <div className="flex items-center gap-2">
            <Link2 className="w-4 h-4 text-blue-400" />
            <h2 className="text-sm font-semibold">OBS Browser Source URL</h2>
          </div>

          <div className="flex items-center gap-2">
            <div className="flex-1 px-3 py-2.5 rounded-xl bg-[#0B0D12] border border-[#232838] text-xs font-mono text-blue-300 truncate">
              {overlayUrl}
            </div>
            <button
              onClick={() => copyText(overlayUrl, "OBS Overlay URL")}
              className="flex items-center gap-1.5 px-3.5 py-2.5 rounded-xl bg-blue-600/20 hover:bg-blue-600/35 border border-blue-500/40 text-xs font-semibold text-blue-200 transition-colors shrink-0"
            >
              <Copy className="w-3.5 h-3.5" />
              Copy
            </button>
          </div>

          <ol className="text-xs text-gray-400 space-y-1 list-decimal list-inside">
            <li>
              Di OBS klik <strong>+ → Browser</strong> → beri nama{" "}
              <em>ReplayX Overlay</em>.
            </li>
            <li>
              Paste URL di atas, set Width{" "}
              <strong>
                {settings.layout_mode === "vertical" ? "1080" : "1920"}
              </strong>
              , Height{" "}
              <strong>
                {settings.layout_mode === "vertical" ? "1920" : "1080"}
              </strong>
              .
            </li>
            <li>
              Centang <strong>Control audio via OBS</strong> jika ingin atur
              volume dari mixer OBS.
            </li>
          </ol>

          {/* Mode, Position & Max Duration */}
          <div className="pt-2 border-t border-[#232838] grid grid-cols-2 gap-3">
            <div className="space-y-1 col-span-2">
              <label className="text-[11px] text-gray-400">
                Mode Canvas OBS
              </label>
              <div className="grid grid-cols-2 gap-2">
                <button
                  onClick={() => updateSettings({ layout_mode: "horizontal" })}
                  className={`py-2 rounded-xl text-xs font-semibold border transition-all ${
                    settings.layout_mode !== "vertical"
                      ? "bg-blue-600/25 border-blue-500/60 text-white"
                      : "bg-[#0B0D12] border-[#232838] text-gray-400 hover:text-white"
                  }`}
                >
                  Horizontal (16:9 • 1920×1080)
                </button>
                <button
                  onClick={() => updateSettings({ layout_mode: "vertical" })}
                  className={`py-2 rounded-xl text-xs font-semibold border transition-all ${
                    settings.layout_mode === "vertical"
                      ? "bg-gradient-to-r from-violet-600/35 to-fuchsia-600/25 border-violet-500/70 text-white"
                      : "bg-[#0B0D12] border-[#232838] text-gray-400 hover:text-white"
                  }`}
                >
                  Vertical (9:16 • 1080×1920)
                </button>
              </div>
            </div>

            <div className="space-y-1">
              <label className="text-[11px] text-gray-400">Posisi Video</label>
              <select
                value={settings.position}
                onChange={(e) => updateSettings({ position: e.target.value })}
                className="w-full px-2.5 py-2 rounded-lg bg-[#0B0D12] border border-[#232838] text-xs text-white focus:border-violet-500 focus:outline-none"
              >
                {POSITIONS.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="space-y-1">
              <div className="flex items-center justify-between text-[11px]">
                <span className="text-gray-400">Maks Durasi Global</span>
                <span className="font-mono text-violet-300">
                  {settings.max_duration_secs}s
                </span>
              </div>
              <input
                type="range"
                min={5}
                max={60}
                step={5}
                value={settings.max_duration_secs}
                onChange={(e) =>
                  updateSettings({
                    max_duration_secs: parseInt(e.target.value, 10),
                  })
                }
                className="rx-slider w-full mt-2"
              />
            </div>

            <div className="space-y-1 col-span-2">
              <div className="flex items-center justify-between text-[11px]">
                <span className="text-gray-400">Ukuran Lebar Overlay</span>
                <span className="font-mono text-blue-300">
                  {settings.width_pct}%
                </span>
              </div>
              <input
                type="range"
                min={20}
                max={100}
                step={5}
                value={settings.width_pct}
                onChange={(e) =>
                  updateSettings({ width_pct: parseInt(e.target.value, 10) })
                }
                className="rx-slider w-full"
              />
            </div>
          </div>
        </div>

        {/* TikTok LIVE Webhook Integration */}
        <div className="bg-[#171B25] border border-[#232838] rounded-2xl p-5 space-y-4">
          <div className="flex items-center gap-2">
            <Gift className="w-4 h-4 text-fuchsia-400" />
            <h2 className="text-sm font-semibold">
              Otomatis TikTok LIVE (Webhook / TikFinity)
            </h2>
          </div>

          <div className="space-y-1.5">
            <label className="text-[11px] text-gray-400">
              Username TikTok (Catatan Profil)
            </label>
            <input
              type="text"
              value={settings.tiktok_username}
              onChange={(e) =>
                updateSettings({ tiktok_username: e.target.value })
              }
              placeholder="@username_tiktok"
              className="w-full px-3 py-2 rounded-xl bg-[#0B0D12] border border-[#232838] text-xs text-white placeholder-gray-600 focus:border-fuchsia-500 focus:outline-none"
            />
          </div>

          <div className="space-y-1.5">
            <label className="text-[11px] text-gray-400">
              Webhook Trigger URL (pasang di TikFinity / StreamToEarn)
            </label>
            <div className="flex items-center gap-2">
              <div className="flex-1 px-3 py-2 rounded-xl bg-[#0B0D12] border border-[#232838] text-[11px] font-mono text-fuchsia-300 truncate">
                {webhookUrl}?gift=Rose
              </div>
              <button
                onClick={() =>
                  copyText(`${webhookUrl}?gift=Rose`, "Webhook URL")
                }
                className="flex items-center gap-1.5 px-3 py-2 rounded-xl bg-fuchsia-600/20 hover:bg-fuchsia-600/35 border border-fuchsia-500/40 text-xs font-semibold text-fuchsia-200 transition-colors shrink-0"
              >
                <Copy className="w-3.5 h-3.5" />
                Copy
              </button>
            </div>
          </div>

          <div className="text-[11px] text-gray-400 leading-relaxed bg-[#0B0D12]/70 border border-[#232838] rounded-xl p-3 space-y-1">
            <p className="text-gray-200 font-medium">
              Cara konek otomatis ke Gift / Follow TikTok LIVE:
            </p>
            <p>
              TikTok tidak menyediakan API desktop lokal resmi, jadi gunakan
              jembatan gratis seperti <strong>TikFinity</strong> → buat{" "}
              <strong>Action → Webhook (GET/POST)</strong> ke URL di atas.
              Isi kolom <strong>Gift / Event Keyword</strong> di kartu video di
              bawah (misalnya <code>Rose</code> atau <code>follow</code>).
            </p>
          </div>
        </div>
      </div>

      {/* Video Library */}
      {videos.length === 0 ? (
        <div className="py-14 text-center bg-[#171B25] border border-dashed border-[#232838] rounded-2xl">
          <Tv className="w-8 h-8 text-gray-600 mx-auto mb-3" />
          <p className="text-sm text-gray-400">
            Belum ada video overlay. Klik{" "}
            <span className="text-violet-300 font-medium">
              Import MP4 / WEBM / MOV
            </span>{" "}
            untuk menambahkan video (maks 60 detik).
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {videos.map((v) => {
            const isBinding = bindingId === v.id;
            return (
              <div
                key={v.id}
                className="bg-[#171B25] border border-[#232838] rounded-2xl p-4 flex flex-col gap-3"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0 flex-1">
                    <div className="font-semibold text-sm text-white truncate">
                      {v.name}
                    </div>
                    <div className="text-[11px] text-gray-500 mt-0.5">
                      {formatBytes(v.file_size)} • Maks {v.max_duration_secs}s
                    </div>
                  </div>
                  <button
                    onClick={() => handleDelete(v.id)}
                    title="Hapus"
                    className="p-1.5 rounded-lg text-gray-400 hover:text-red-400 hover:bg-red-500/10"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                </div>

                {/* TikTok Gift / Event Keyword */}
                <div className="space-y-1">
                  <label className="text-[10px] uppercase tracking-wider text-gray-500">
                    TikTok Gift / Event Keyword
                  </label>
                  <input
                    type="text"
                    value={v.tiktok_trigger ?? ""}
                    onChange={(e) =>
                      updateVideo(v.id, { tiktok_trigger: e.target.value })
                    }
                    placeholder="mis: Rose, follow, like"
                    className="w-full px-2.5 py-1.5 rounded-lg bg-[#0B0D12] border border-[#232838] text-xs text-white placeholder-gray-600 focus:border-fuchsia-500 focus:outline-none"
                  />
                </div>

                {/* Volume */}
                <div className="flex items-center gap-2.5">
                  <Volume2 className="w-3.5 h-3.5 text-gray-400 shrink-0" />
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.05}
                    value={v.volume}
                    onChange={(e) =>
                      updateVideo(v.id, { volume: parseFloat(e.target.value) })
                    }
                    className="rx-slider flex-1"
                  />
                  <span className="text-[11px] font-mono text-gray-400 w-9 text-right">
                    {Math.round(v.volume * 100)}%
                  </span>
                </div>

                {/* Actions */}
                <div className="flex items-center gap-2 pt-1">
                  <button
                    onClick={() => handlePlay(v.id)}
                    className="flex-1 flex items-center justify-center gap-2 py-2 rounded-xl bg-violet-600/20 hover:bg-violet-600/35 border border-violet-500/40 text-violet-200 text-xs font-semibold transition-all"
                  >
                    <Play className="w-3.5 h-3.5 fill-current" />
                    Play di OBS
                  </button>

                  <button
                    onClick={() => setBindingId(isBinding ? null : v.id)}
                    onKeyDown={(e) =>
                      isBinding ? handleHotkeyCapture(e, v.id) : undefined
                    }
                    title="Atur global hotkey untuk memutar video di OBS"
                    className={`px-2.5 py-2 rounded-xl border text-[11px] font-mono transition-all flex items-center gap-1 ${
                      isBinding
                        ? "bg-amber-500/20 border-amber-400 text-amber-200 animate-pulse"
                        : v.shortcut
                        ? "bg-[#0B0D12] border-blue-500/40 text-blue-300"
                        : "bg-[#0B0D12] border-[#232838] text-gray-500 hover:text-gray-300"
                    }`}
                  >
                    <Keyboard className="w-3 h-3" />
                    {isBinding ? "Tekan key" : v.shortcut || "Key"}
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
