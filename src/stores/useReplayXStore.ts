import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";
import type {
  AppSettings,
  AudioTelemetry,
  BootstrapResponse,
  DeviceListResponse,
  PageId,
  SoundClip,
  ToastMessage,
} from "../types";

const DEFAULT_SETTINGS: AppSettings = {
  input_device: null,
  secondary_input_device: "loopback:",
  secondary_input_enabled: true,
  secondary_gain: 1.0,
  hear_myself_enabled: false,
  hear_myself_volume: 0.7,
  app_audio_enabled: false,
  app_audio_device: null,
  app_audio_gain: 1.0,
  noise_gate_enabled: false,
  noise_gate_threshold_db: -40,
  noise_suppression_enabled: false,
  noise_suppression_level: 0.65,
  apply_dsp_to_replay: false,
  output_device: null,
  monitor_device: null,
  monitor_enabled: true,
  virtual_mic_enabled: false,
  sample_rate: 48000,
  buffer_duration_secs: 15,
  mic_gain: 1.0,
  playback_volume: 0.25,
  hotkey_save: "F8",
  hotkey_play_last: "F9",
  hotkey_stop: "F10",
  hotkey_noise_gate: null,
};

const DEFAULT_TELEMETRY: AudioTelemetry = {
  is_capturing: false,
  level: 0,
  peak: 0,
  buffer_seconds: 0,
  max_seconds: 15,
  actual_sample_rate: 48000,
  channels: 1,
  memory_mb: 0,
  waveform: Array(72).fill(0),
  device_name: "",
  secondary_active: false,
  hear_myself_active: false,
  hear_myself_level: 0,
  error: null,
  hear_myself_error: null,
};

interface ReplayXState {
  activePage: PageId;
  clips: SoundClip[];
  settings: AppSettings;
  devices: DeviceListResponse;
  telemetry: AudioTelemetry;
  playingIds: string[];
  recordingsDir: string;
  initialized: boolean;
  isSaving: boolean;
  toasts: ToastMessage[];

  setActivePage: (page: PageId) => void;
  setTelemetry: (t: AudioTelemetry) => void;
  setPlayingIds: (ids: string[]) => void;
  setSettings: (s: AppSettings) => void;
  upsertClip: (clip: SoundClip) => void;
  pushToast: (type: ToastMessage["type"], text: string) => void;
  dismissToast: (id: string) => void;

  bootstrap: () => Promise<void>;
  refreshDevices: () => Promise<void>;
  toggleCapture: () => Promise<void>;
  clearBuffer: () => Promise<void>;
  saveLast15s: () => Promise<SoundClip | null>;
  playClip: (clipId: string) => Promise<void>;
  stopClip: (clipId: string) => Promise<void>;
  stopAll: () => Promise<void>;
  renameClip: (clipId: string, newName: string) => Promise<void>;
  deleteClip: (clipId: string) => Promise<void>;
  updateClip: (
    clipId: string,
    patch: { volume?: number; looping?: boolean; shortcut?: string | null }
  ) => Promise<void>;
  importFile: (sourcePath: string) => Promise<void>;
  updateSettings: (patch: Partial<AppSettings>) => Promise<void>;
  reconnectAudio: () => Promise<void>;
  openRecordingsFolder: () => Promise<void>;
  openWindowsAppVolume: () => Promise<void>;
}

export const useReplayXStore = create<ReplayXState>((set, get) => ({
  activePage: "dashboard",
  clips: [],
  settings: DEFAULT_SETTINGS,
  devices: { inputs: [], outputs: [] },
  telemetry: DEFAULT_TELEMETRY,
  playingIds: [],
  recordingsDir: "",
  initialized: false,
  isSaving: false,
  toasts: [],

  setActivePage: (page) => set({ activePage: page }),
  setTelemetry: (telemetry) => set({ telemetry }),
  setPlayingIds: (playingIds) => set({ playingIds }),
  setSettings: (settings) => set({ settings }),

  upsertClip: (clip) =>
    set((state) => {
      const exists = state.clips.some((c) => c.id === clip.id);
      return {
        clips: exists
          ? state.clips.map((c) => (c.id === clip.id ? clip : c))
          : [clip, ...state.clips],
      };
    }),

  pushToast: (type, text) => {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    set((s) => ({ toasts: [...s.toasts.slice(-3), { id, type, text }] }));
    window.setTimeout(() => {
      get().dismissToast(id);
    }, 3400);
  },

  dismissToast: (id) =>
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

  bootstrap: async () => {
    try {
      const data = await invoke<BootstrapResponse>("get_bootstrap");
      set({
        clips: data.clips,
        settings: data.settings,
        devices: data.devices,
        telemetry: data.telemetry,
        recordingsDir: data.recordings_dir,
        initialized: true,
      });
    } catch (err) {
      get().pushToast("error", `Failed to initialize ReplayX: ${String(err)}`);
    }
  },

  refreshDevices: async () => {
    try {
      const devices = await invoke<DeviceListResponse>("list_audio_devices");
      set({ devices });
      get().pushToast("info", "Audio devices refreshed");
    } catch (err) {
      get().pushToast("error", `Could not list devices: ${String(err)}`);
    }
  },

  toggleCapture: async () => {
    const { telemetry } = get();
    try {
      if (telemetry.is_capturing) {
        await invoke("stop_capture");
      } else {
        await invoke("start_capture");
      }
    } catch (err) {
      get().pushToast("error", `Microphone error: ${String(err)}`);
    }
  },

  clearBuffer: async () => {
    try {
      await invoke("clear_buffer");
      set((s) => ({
        telemetry: {
          ...s.telemetry,
          buffer_seconds: 0,
          waveform: Array(72).fill(0),
        },
      }));
      get().pushToast("info", "Rolling buffer cleared");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  saveLast15s: async () => {
    set({ isSaving: true });
    try {
      const clip = await invoke<SoundClip>("save_last_15s");
      get().upsertClip(clip);
      get().pushToast(
        "success",
        `Saved "${clip.name}" (${clip.duration_secs.toFixed(1)}s)`
      );
      return clip;
    } catch (err) {
      get().pushToast("error", String(err));
      return null;
    } finally {
      set({ isSaving: false });
    }
  },

  playClip: async (clipId) => {
    try {
      await invoke("play_clip", { clipId });
    } catch (err) {
      get().pushToast("error", `Playback error: ${String(err)}`);
    }
  },

  stopClip: async (clipId) => {
    try {
      await invoke("stop_clip", { clipId });
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  stopAll: async () => {
    try {
      await invoke("stop_all_playback");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  renameClip: async (clipId, newName) => {
    try {
      const updated = await invoke<SoundClip>("rename_clip", {
        clipId,
        newName,
      });
      get().upsertClip(updated);
      get().pushToast("success", `Renamed to "${updated.name}"`);
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  deleteClip: async (clipId) => {
    try {
      await invoke("delete_clip", { clipId });
      set((s) => ({ clips: s.clips.filter((c) => c.id !== clipId) }));
      get().pushToast("info", "Sound clip deleted");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  updateClip: async (clipId, patch) => {
    // Optimistic update for responsive sliders/toggles
    set((s) => ({
      clips: s.clips.map((c) =>
        c.id === clipId
          ? {
              ...c,
              volume: patch.volume !== undefined ? patch.volume : c.volume,
              looping: patch.looping !== undefined ? patch.looping : c.looping,
              shortcut:
                patch.shortcut !== undefined ? patch.shortcut : c.shortcut,
            }
          : c
      ),
    }));
    try {
      const updated = await invoke<SoundClip>("update_clip", {
        clipId,
        volume: patch.volume ?? null,
        looping: patch.looping ?? null,
        shortcut: patch.shortcut !== undefined ? patch.shortcut : null,
      });
      get().upsertClip(updated);
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  importFile: async (sourcePath) => {
    try {
      const clip = await invoke<SoundClip>("import_audio_file", { sourcePath });
      get().upsertClip(clip);
      get().pushToast("success", `Imported "${clip.name}"`);
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  updateSettings: async (patch) => {
    const merged: AppSettings = { ...get().settings, ...patch };
    set({ settings: merged });
    try {
      const saved = await invoke<AppSettings>("update_settings", {
        newSettings: merged,
      });
      set((s) => ({
        settings: saved,
        telemetry:
          s.telemetry.max_seconds !== saved.buffer_duration_secs
            ? {
                ...s.telemetry,
                max_seconds: saved.buffer_duration_secs,
                buffer_seconds: Math.min(
                  s.telemetry.buffer_seconds,
                  saved.buffer_duration_secs
                ),
              }
            : s.telemetry,
      }));
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  reconnectAudio: async () => {
    try {
      await invoke("reconnect_audio");
      await get().refreshDevices();
      get().pushToast("success", "Audio engine reconnected");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  openRecordingsFolder: async () => {
    try {
      await invoke("open_recordings_folder");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },

  openWindowsAppVolume: async () => {
    try {
      await invoke("open_windows_app_volume");
    } catch (err) {
      get().pushToast("error", String(err));
    }
  },
}));
