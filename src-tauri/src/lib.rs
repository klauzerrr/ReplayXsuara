pub mod audio;
pub mod hotkeys;
pub mod soundboard;

use audio::capture::{
    list_input_devices, list_output_devices, AudioDeviceInfo, AudioTelemetry, CaptureEngine,
};
use audio::export::{export_wav, probe_audio_info};
use audio::playback::PlaybackEngine;
use chrono::Local;
use parking_lot::Mutex;
use serde::Serialize;
use soundboard::{AppSettings, DataStore, SoundClip};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

pub struct AppState {
    pub capture: CaptureEngine,
    pub playback: PlaybackEngine,
    pub store: DataStore,
    pub clips: Mutex<Vec<SoundClip>>,
    pub settings: Mutex<AppSettings>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceListResponse {
    pub inputs: Vec<AudioDeviceInfo>,
    pub outputs: Vec<AudioDeviceInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BootstrapResponse {
    pub clips: Vec<SoundClip>,
    pub settings: AppSettings,
    pub devices: DeviceListResponse,
    pub telemetry: AudioTelemetry,
    pub recordings_dir: String,
}

fn resolve_data_dir(app: &AppHandle) -> PathBuf {
    if let Ok(dir) = app.path().app_data_dir() {
        return dir;
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("ReplayXData")
}

pub fn save_last_15s_internal(app: &AppHandle) -> Result<SoundClip, String> {
    let state = app.state::<AppState>();
    let (samples, sr, ch, duration) = state.capture.snapshot();
    if samples.is_empty() || duration < 0.05 {
        return Err("Buffer is empty. Enable the microphone first and speak.".into());
    }

    let now = Local::now();
    let stamp = now.format("%Y%m%d_%H%M%S").to_string();
    let id = Uuid::new_v4().to_string();
    let filename = format!("replay_{stamp}_{}.wav", &id[..6]);
    let file_path = state.store.recordings_dir.join(&filename);

    let file_size = export_wav(&file_path, &samples, sr, ch)?;

    let clip = SoundClip {
        id: id.clone(),
        name: format!("Replay {}", now.format("%H:%M:%S")),
        filename,
        file_path: file_path.to_string_lossy().to_string(),
        duration_secs: duration,
        sample_rate: sr,
        channels: ch,
        file_size,
        volume: 1.0,
        looping: false,
        shortcut: None,
        source: "recording".into(),
        created_at: now.to_rfc3339(),
    };

    {
        let mut clips = state.clips.lock();
        clips.insert(0, clip.clone());
        state.store.save_clips(&clips)?;
    }

    let _ = app.emit("clip-added", clip.clone());
    Ok(clip)
}

pub fn play_clip_internal(app: &AppHandle, clip_id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let clip = state
        .clips
        .lock()
        .iter()
        .find(|c| c.id == clip_id)
        .cloned()
        .ok_or_else(|| "Sound clip not found.".to_string())?;

    let path = PathBuf::from(&clip.file_path);
    if !path.exists() {
        return Err(format!("Audio file missing: {}", clip.file_path));
    }

    let settings = state.settings.lock().clone();
    state.playback.play(
        clip.id,
        path,
        clip.volume,
        clip.looping,
        settings.playback_volume,
        settings.output_device,
        settings.monitor_device,
        settings.monitor_enabled,
    );
    Ok(())
}

#[tauri::command]
fn get_bootstrap(state: State<'_, AppState>) -> BootstrapResponse {
    BootstrapResponse {
        clips: state.clips.lock().clone(),
        settings: state.settings.lock().clone(),
        devices: DeviceListResponse {
            inputs: list_input_devices(),
            outputs: list_output_devices(),
        },
        telemetry: state.capture.current_status(),
        recordings_dir: state.store.recordings_dir.to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn list_audio_devices() -> DeviceListResponse {
    DeviceListResponse {
        inputs: list_input_devices(),
        outputs: list_output_devices(),
    }
}

#[tauri::command]
fn start_capture(state: State<'_, AppState>) -> Result<(), String> {
    let settings = state.settings.lock().clone();
    state.capture.set_gain(settings.mic_gain);
    state.capture.start(
        settings.input_device,
        settings.sample_rate,
        settings.buffer_duration_secs as usize,
    );
    Ok(())
}

#[tauri::command]
fn stop_capture(state: State<'_, AppState>) {
    state.capture.stop();
}

#[tauri::command]
fn clear_buffer(state: State<'_, AppState>) {
    state.capture.clear_buffer();
}

#[tauri::command]
fn save_last_15s(app: AppHandle) -> Result<SoundClip, String> {
    save_last_15s_internal(&app)
}

#[tauri::command]
fn play_clip(app: AppHandle, clip_id: String) -> Result<(), String> {
    play_clip_internal(&app, &clip_id)
}

#[tauri::command]
fn stop_clip(state: State<'_, AppState>, clip_id: String) {
    state.playback.stop_clip(clip_id);
}

#[tauri::command]
fn stop_all_playback(state: State<'_, AppState>) {
    state.playback.stop_all();
}

#[tauri::command]
fn list_clips(state: State<'_, AppState>) -> Vec<SoundClip> {
    state.clips.lock().clone()
}

#[tauri::command]
fn rename_clip(
    state: State<'_, AppState>,
    clip_id: String,
    new_name: String,
) -> Result<SoundClip, String> {
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return Err("Name cannot be empty.".into());
    }
    let mut clips = state.clips.lock();
    let clip = clips
        .iter_mut()
        .find(|c| c.id == clip_id)
        .ok_or_else(|| "Sound clip not found.".to_string())?;
    clip.name = trimmed.to_string();
    let updated = clip.clone();
    state.store.save_clips(&clips)?;
    Ok(updated)
}

#[tauri::command]
fn delete_clip(app: AppHandle, state: State<'_, AppState>, clip_id: String) -> Result<(), String> {
    state.playback.stop_clip(clip_id.clone());
    let removed = {
        let mut clips = state.clips.lock();
        let idx = clips
            .iter()
            .position(|c| c.id == clip_id)
            .ok_or_else(|| "Sound clip not found.".to_string())?;
        let item = clips.remove(idx);
        state.store.save_clips(&clips)?;
        item
    };

    let path = PathBuf::from(&removed.file_path);
    if path.exists() {
        let _ = fs::remove_file(path);
    }

    let _ = hotkeys::refresh_hotkeys(&app);
    Ok(())
}

#[tauri::command]
fn update_clip(
    app: AppHandle,
    state: State<'_, AppState>,
    clip_id: String,
    volume: Option<f32>,
    looping: Option<bool>,
    shortcut: Option<Option<String>>,
) -> Result<SoundClip, String> {
    let mut refresh_needed = false;
    let updated = {
        let mut clips = state.clips.lock();
        let clip = clips
            .iter_mut()
            .find(|c| c.id == clip_id)
            .ok_or_else(|| "Sound clip not found.".to_string())?;

        if let Some(v) = volume {
            clip.volume = v.clamp(0.0, 2.0);
        }
        if let Some(l) = looping {
            clip.looping = l;
        }
        if let Some(sc) = shortcut {
            clip.shortcut = sc.and_then(|s| {
                let t = s.trim().to_string();
                if t.is_empty() {
                    None
                } else {
                    Some(t)
                }
            });
            refresh_needed = true;
        }
        let cloned = clip.clone();
        state.store.save_clips(&clips)?;
        cloned
    };

    if refresh_needed {
        let _ = hotkeys::refresh_hotkeys(&app);
    }

    Ok(updated)
}

#[tauri::command]
fn import_audio_file(
    app: AppHandle,
    state: State<'_, AppState>,
    source_path: String,
) -> Result<SoundClip, String> {
    let src = Path::new(&source_path);
    if !src.exists() {
        return Err("Selected file does not exist.".into());
    }

    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "wav" | "mp3" | "ogg") {
        return Err("Only WAV, MP3, and OGG files are supported.".into());
    }

    let (duration_secs, sample_rate, channels) = probe_audio_info(src)?;

    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Sound")
        .to_string();
    let id = Uuid::new_v4().to_string();
    let safe_filename = format!("import_{}.{}", &id[..8], ext);
    let dest = state.store.recordings_dir.join(&safe_filename);

    fs::copy(src, &dest).map_err(|e| format!("Failed to copy audio file: {e}"))?;
    let file_size = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);

    let clip = SoundClip {
        id,
        name: stem,
        filename: safe_filename,
        file_path: dest.to_string_lossy().to_string(),
        duration_secs,
        sample_rate,
        channels,
        file_size,
        volume: 1.0,
        looping: false,
        shortcut: None,
        source: "import".into(),
        created_at: Local::now().to_rfc3339(),
    };

    {
        let mut clips = state.clips.lock();
        clips.insert(0, clip.clone());
        state.store.save_clips(&clips)?;
    }

    let _ = app.emit("clip-added", clip.clone());
    Ok(clip)
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    new_settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev = state.settings.lock().clone();
    let sanitized = AppSettings {
        sample_rate: if new_settings.sample_rate == 44_100 {
            44_100
        } else {
            48_000
        },
        buffer_duration_secs: new_settings.buffer_duration_secs.clamp(3, 60),
        mic_gain: new_settings.mic_gain.clamp(0.0, 3.0),
        playback_volume: new_settings.playback_volume.clamp(0.0, 2.0),
        ..new_settings
    };

    state.store.save_settings(&sanitized)?;
    *state.settings.lock() = sanitized.clone();

    state.capture.set_gain(sanitized.mic_gain);
    state.playback.set_master_volume(sanitized.playback_volume);

    let hotkeys_changed = prev.hotkey_save != sanitized.hotkey_save
        || prev.hotkey_play_last != sanitized.hotkey_play_last
        || prev.hotkey_stop != sanitized.hotkey_stop;
    if hotkeys_changed {
        let _ = hotkeys::refresh_hotkeys(&app);
    }

    let duration_changed = prev.buffer_duration_secs != sanitized.buffer_duration_secs;
    if duration_changed {
        state
            .capture
            .set_duration(sanitized.buffer_duration_secs as usize);
    }

    let capture_restart = prev.input_device != sanitized.input_device
        || prev.sample_rate != sanitized.sample_rate;
    if capture_restart && state.capture.is_capturing() {
        state.capture.start(
            sanitized.input_device.clone(),
            sanitized.sample_rate,
            sanitized.buffer_duration_secs as usize,
        );
    }

    Ok(sanitized)
}

#[tauri::command]
fn reconnect_audio(state: State<'_, AppState>) -> Result<(), String> {
    if state.capture.is_capturing() {
        let settings = state.settings.lock().clone();
        state.capture.set_gain(settings.mic_gain);
        state.capture.start(
            settings.input_device,
            settings.sample_rate,
            settings.buffer_duration_secs as usize,
        );
    }
    Ok(())
}

#[tauri::command]
fn open_recordings_folder(state: State<'_, AppState>) -> Result<(), String> {
    let _ = fs::create_dir_all(&state.store.recordings_dir);
    open::that(&state.store.recordings_dir)
        .map_err(|e| format!("Failed to open recordings folder: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let store = DataStore::new(resolve_data_dir(&handle));
            let settings = store.load_settings();
            let clips = store.load_clips();

            let capture = CaptureEngine::new(
                handle.clone(),
                settings.mic_gain,
                settings.buffer_duration_secs as usize,
            );
            let playback = PlaybackEngine::new(handle.clone());

            app.manage(AppState {
                capture,
                playback,
                store,
                clips: Mutex::new(clips),
                settings: Mutex::new(settings),
            });

            if let Err(err) = hotkeys::refresh_hotkeys(&handle) {
                eprintln!("ReplayX hotkey warning: {err}");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap,
            list_audio_devices,
            start_capture,
            stop_capture,
            clear_buffer,
            save_last_15s,
            play_clip,
            stop_clip,
            stop_all_playback,
            list_clips,
            rename_clip,
            delete_clip,
            update_clip,
            import_audio_file,
            update_settings,
            reconnect_audio,
            open_recordings_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ReplayX");
}
