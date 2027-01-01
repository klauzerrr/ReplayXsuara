import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { useReplayXStore } from "../stores/useReplayXStore";
import type { AppSettings, AudioTelemetry, SoundClip } from "../types";

export function useReplayXInit() {
  const bootstrap = useReplayXStore((s) => s.bootstrap);
  const setTelemetry = useReplayXStore((s) => s.setTelemetry);
  const setPlayingIds = useReplayXStore((s) => s.setPlayingIds);
  const setSettings = useReplayXStore((s) => s.setSettings);
  const upsertClip = useReplayXStore((s) => s.upsertClip);
  const pushToast = useReplayXStore((s) => s.pushToast);

  useEffect(() => {
    bootstrap();

    let unlistenTelemetry: (() => void) | undefined;
    let unlistenPlayback: (() => void) | undefined;
    let unlistenClipAdded: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;

    listen<AudioTelemetry>("audio-telemetry", (event) => {
      setTelemetry(event.payload);
    }).then((fn) => {
      unlistenTelemetry = fn;
    });

    listen<{ playing_ids: string[] }>("playback-state", (event) => {
      setPlayingIds(event.payload.playing_ids);
    }).then((fn) => {
      unlistenPlayback = fn;
    });

    listen<SoundClip>("clip-added", (event) => {
      upsertClip(event.payload);
      if (event.payload.source === "recording") {
        pushToast(
          "success",
          `Replay saved: "${event.payload.name}" (${event.payload.duration_secs.toFixed(1)}s)`
        );
      }
    }).then((fn) => {
      unlistenClipAdded = fn;
    });

    listen<AppSettings>("settings-updated", (event) => {
      setSettings(event.payload);
    }).then((fn) => {
      unlistenSettings = fn;
    });

    return () => {
      unlistenTelemetry?.();
      unlistenPlayback?.();
      unlistenClipAdded?.();
      unlistenSettings?.();
    };
  }, [bootstrap, setTelemetry, setPlayingIds, setSettings, upsertClip, pushToast]);
}
