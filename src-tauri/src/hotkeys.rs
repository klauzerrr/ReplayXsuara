use crate::{play_clip_internal, save_last_15s_internal, AppState};
use tauri::{AppHandle, Manager};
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

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" | "))
    }
}
