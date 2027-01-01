use crate::{play_clip_internal, save_last_15s_internal, AppState};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

fn parse_shortcut(s: &str) -> Option<Shortcut> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<Shortcut>().ok()
}

/// Re-registers all global hotkeys (F8/F9/F10 or user-customized + per-clip shortcuts).
pub fn refresh_hotkeys(app: &AppHandle) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let state = app.state::<AppState>();
    let settings = state.settings.lock().clone();
    let clips = state.clips.lock().clone();
    let videos = state.overlay.videos.lock().clone();

    let mut errors: Vec<String> = Vec::new();

    // 1. Save Last 15 Seconds
    if let Some(sc) = parse_shortcut(&settings.hotkey_save) {
        let handle = app.clone();
        if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
            if event.state() == ShortcutState::Pressed {
                let _ = save_last_15s_internal(&handle);
            }
        }) {
            errors.push(format!("Save hotkey '{}': {e}", settings.hotkey_save));
        }
    }

    // 2. Play Last Recording
    if let Some(sc) = parse_shortcut(&settings.hotkey_play_last) {
        let handle = app.clone();
        if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
            if event.state() == ShortcutState::Pressed {
                let last_id = {
                    let st = handle.state::<AppState>();
                    let list = st.clips.lock();
                    list.iter()
                        .find(|c| c.source == "recording")
                        .or_else(|| list.first())
                        .map(|c| c.id.clone())
                };
                if let Some(id) = last_id {
                    let _ = play_clip_internal(&handle, &id);
                }
            }
        }) {
            errors.push(format!(
                "Play Last hotkey '{}': {e}",
                settings.hotkey_play_last
            ));
        }
    }

    // 3. Stop Playback
    if let Some(sc) = parse_shortcut(&settings.hotkey_stop) {
        let handle = app.clone();
        if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
            if event.state() == ShortcutState::Pressed {
                handle.state::<AppState>().playback.stop_all();
            }
        }) {
            errors.push(format!("Stop hotkey '{}': {e}", settings.hotkey_stop));
        }
    }

    // 3b. Toggle Noise Gate
    if let Some(ref sc_str) = settings.hotkey_noise_gate {
        if let Some(sc) = parse_shortcut(sc_str) {
            let handle = app.clone();
            if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
                if event.state() == ShortcutState::Pressed {
                    let st = handle.state::<AppState>();
                    let updated = {
                        let mut s = st.settings.lock();
                        s.noise_gate_enabled = !s.noise_gate_enabled;
                        let cloned = s.clone();
                        let _ = st.store.save_settings(&cloned);
                        cloned
                    };
                    st.capture.update_dsp(
                        updated.noise_gate_enabled,
                        updated.noise_gate_threshold_db,
                        updated.noise_suppression_enabled,
                        updated.noise_suppression_level,
                        updated.apply_dsp_to_replay,
                    );
                    let _ = handle.emit("settings-updated", updated);
                }
            }) {
                errors.push(format!("Noise Gate hotkey '{}': {e}", sc_str));
            }
        }
    }

    // 4. Per-clip custom shortcuts
    for clip in clips {
        if let Some(ref sc_str) = clip.shortcut {
            if let Some(sc) = parse_shortcut(sc_str) {
                let clip_id = clip.id.clone();
                let handle = app.clone();
                if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
                    if event.state() == ShortcutState::Pressed {
                        let _ = play_clip_internal(&handle, &clip_id);
                    }
                }) {
                    errors.push(format!("Clip '{}' hotkey '{}': {e}", clip.name, sc_str));
                }
            }
        }
    }

    // 5. Per-video OBS Overlay custom shortcuts
    for vid in videos {
        if let Some(ref sc_str) = vid.shortcut {
            if let Some(sc) = parse_shortcut(sc_str) {
                let vid_id = vid.id.clone();
                let handle = app.clone();
                if let Err(e) = gs.on_shortcut(sc, move |_app, _sc, event| {
                    if event.state() == ShortcutState::Pressed {
                        let _ = handle.state::<AppState>().overlay.play_video_by_id(&vid_id, None);
                    }
                }) {
                    errors.push(format!("Overlay '{}' hotkey '{}': {e}", vid.name, sc_str));
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" | "))
    }
}
