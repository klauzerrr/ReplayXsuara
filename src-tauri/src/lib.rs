pub mod audio;
pub mod hotkeys;
pub mod overlay;
pub mod soundboard;

use audio::capture::{
    list_input_devices, list_output_devices, AudioDeviceInfo, AudioTelemetry, CaptureEngine,
    DspAtomics,
};
use audio::export::{export_wav, probe_audio_info};
use audio::playback::PlaybackEngine;
use chrono::Local;
use overlay::{OverlayHub, OverlaySettings, OverlayVideo};
use parking_lot::Mutex;
use serde::Serialize;
use soundboard::{AppSettings, DataStore, SoundClip};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

pub struct AppState {
    pub capture: CaptureEngine,
    pub playback: PlaybackEngine,
    pub overlay: Arc<OverlayHub>,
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
        volume: 0.5,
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
    state.capture.set_replay_gain(settings.secondary_gain);
    state.capture.set_app_audio_gain(settings.app_audio_gain);
    state.capture.start_replay(
        settings.secondary_input_device,
        settings.app_audio_enabled,
        settings.app_audio_device,
        settings.buffer_duration_secs as usize,
    );
    Ok(())
}

#[tauri::command]
fn stop_capture(state: State<'_, AppState>) {
    state.capture.stop_replay();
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
        volume: 0.25,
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
        secondary_gain: new_settings.secondary_gain.clamp(0.0, 3.0),
        app_audio_gain: new_settings.app_audio_gain.clamp(0.0, 3.0),
        hear_myself_volume: new_settings.hear_myself_volume.clamp(0.0, 2.0),
        noise_gate_threshold_db: new_settings.noise_gate_threshold_db.clamp(-70.0, -5.0),
        noise_suppression_level: new_settings.noise_suppression_level.clamp(0.0, 1.0),
        playback_volume: new_settings.playback_volume.clamp(0.0, 2.0),
        ..new_settings
    };

    state.store.save_settings(&sanitized)?;
    *state.settings.lock() = sanitized.clone();

    state.capture.set_mic_gain(sanitized.mic_gain);
    state.capture.set_replay_gain(sanitized.secondary_gain);
    state.capture.set_app_audio_gain(sanitized.app_audio_gain);
    state
        .capture
        .set_hear_myself_volume(sanitized.hear_myself_volume);
    state.capture.update_dsp(
        sanitized.noise_gate_enabled,
        sanitized.noise_gate_threshold_db,
        sanitized.noise_suppression_enabled,
        sanitized.noise_suppression_level,
        sanitized.apply_dsp_to_replay,
    );
    state.playback.set_master_volume(sanitized.playback_volume);

    let hotkeys_changed = prev.hotkey_save != sanitized.hotkey_save
        || prev.hotkey_play_last != sanitized.hotkey_play_last
        || prev.hotkey_stop != sanitized.hotkey_stop
        || prev.hotkey_noise_gate != sanitized.hotkey_noise_gate;
    if hotkeys_changed {
        let _ = hotkeys::refresh_hotkeys(&app);
    }

    let duration_changed = prev.buffer_duration_secs != sanitized.buffer_duration_secs;
    if duration_changed {
        state
            .capture
            .set_duration(sanitized.buffer_duration_secs as usize);
    }

    // Restart Replay Capture ONLY if its source changed while active
    let replay_changed = prev.secondary_input_device != sanitized.secondary_input_device
        || prev.app_audio_enabled != sanitized.app_audio_enabled
        || prev.app_audio_device != sanitized.app_audio_device;
    if replay_changed && state.capture.is_capturing() {
        state.capture.start_replay(
            sanitized.secondary_input_device.clone(),
            sanitized.app_audio_enabled,
            sanitized.app_audio_device.clone(),
            sanitized.buffer_duration_secs as usize,
        );
    }

    // Always apply Hear Myself independently (works even when Replay Capture is stopped!)
    let hm_changed = prev.hear_myself_enabled != sanitized.hear_myself_enabled
        || prev.input_device != sanitized.input_device
        || prev.monitor_device != sanitized.monitor_device;
    if hm_changed {
        state.capture.set_hear_myself(
            sanitized.hear_myself_enabled,
            sanitized.input_device.clone(),
            sanitized.monitor_device.clone(),
        );
    }

    Ok(sanitized)
}

#[tauri::command]
fn reconnect_audio(state: State<'_, AppState>) -> Result<(), String> {
    let settings = state.settings.lock().clone();
    state.capture.set_mic_gain(settings.mic_gain);
    state.capture.set_replay_gain(settings.secondary_gain);
    state.capture.set_app_audio_gain(settings.app_audio_gain);
    state
        .capture
        .set_hear_myself_volume(settings.hear_myself_volume);

    if state.capture.is_capturing() {
        state.capture.start_replay(
            settings.secondary_input_device.clone(),
            settings.app_audio_enabled,
            settings.app_audio_device.clone(),
            settings.buffer_duration_secs as usize,
        );
    }
    if settings.hear_myself_enabled {
        state.capture.set_hear_myself(
            true,
            settings.input_device,
            settings.monitor_device,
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

#[tauri::command]
fn open_windows_app_volume() -> Result<(), String> {
    open::that("ms-settings:apps-volume")
        .map_err(|e| format!("Failed to open Windows App Volume settings: {e}"))
}

#[derive(Debug, Clone, Serialize)]
pub struct OverlayBootstrapResponse {
    pub videos: Vec<OverlayVideo>,
    pub settings: OverlaySettings,
    pub overlay_url: String,
    pub webhook_url: String,
    pub running_port: u16,
    pub server_error: Option<String>,
}

#[tauri::command]
fn get_overlay_bootstrap(state: State<'_, AppState>) -> OverlayBootstrapResponse {
    let settings = state.overlay.settings.lock().clone();
    let running_port = state.overlay.running_port.lock().unwrap_or(settings.port);
    OverlayBootstrapResponse {
        videos: state.overlay.videos.lock().clone(),
        settings,
        overlay_url: format!("http://127.0.0.1:{running_port}/overlay"),
        webhook_url: format!("http://127.0.0.1:{running_port}/trigger"),
        running_port,
        server_error: state.overlay.server_error.lock().clone(),
    }
}

#[tauri::command]
fn import_overlay_video(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<OverlayVideo, String> {
    let src = Path::new(&source_path);
    if !src.exists() {
        return Err("Selected video file does not exist.".into());
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if !matches!(ext.as_str(), "mp4" | "webm" | "mov") {
        return Err("Only MP4, WEBM, and MOV video files are supported.".into());
    }

    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Overlay Video")
        .to_string();
    let id = Uuid::new_v4().to_string();
    let safe_filename = format!("overlay_{}.{}", &id[..8], ext);
    let dest = state.overlay.store.videos_dir.join(&safe_filename);

    fs::copy(src, &dest).map_err(|e| format!("Failed to copy video file: {e}"))?;
    let file_size = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    let max_dur = state.overlay.settings.lock().max_duration_secs.clamp(1, 60);

    let video = OverlayVideo {
        id,
        name: stem,
        filename: safe_filename,
        file_path: dest.to_string_lossy().to_string(),
        file_size,
        volume: 0.5,
        max_duration_secs: max_dur,
        shortcut: None,
        tiktok_trigger: None,
        created_at: Local::now().to_rfc3339(),
    };

    let mut videos = state.overlay.videos.lock();
    videos.insert(0, video.clone());
    state.overlay.store.save_videos(&videos)?;
    Ok(video)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn update_overlay_video(
    app: AppHandle,
    state: State<'_, AppState>,
    video_id: String,
    name: Option<String>,
    volume: Option<f32>,
    max_duration_secs: Option<u32>,
    shortcut: Option<Option<String>>,
    tiktok_trigger: Option<Option<String>>,
) -> Result<OverlayVideo, String> {
    let mut refresh_needed = false;
    let updated = {
        let mut videos = state.overlay.videos.lock();
        let vid = videos
            .iter_mut()
            .find(|v| v.id == video_id)
            .ok_or_else(|| "Overlay video not found.".to_string())?;

        if let Some(n) = name {
            let trimmed = n.trim();
            if !trimmed.is_empty() {
                vid.name = trimmed.to_string();
            }
        }
        if let Some(v) = volume {
            vid.volume = v.clamp(0.0, 1.0);
        }
        if let Some(d) = max_duration_secs {
            vid.max_duration_secs = d.clamp(1, 60);
        }
        if let Some(sc) = shortcut {
            vid.shortcut = sc.and_then(|s| {
                let t = s.trim().to_string();
                if t.is_empty() { None } else { Some(t) }
            });
            refresh_needed = true;
        }
        if let Some(tt) = tiktok_trigger {
            vid.tiktok_trigger = tt.and_then(|s| {
                let t = s.trim().to_string();
                if t.is_empty() { None } else { Some(t) }
            });
        }
        let cloned = vid.clone();
        state.overlay.store.save_videos(&videos)?;
        cloned
    };

    if refresh_needed {
        let _ = hotkeys::refresh_hotkeys(&app);
    }
    Ok(updated)
}

#[tauri::command]
fn delete_overlay_video(
    app: AppHandle,
    state: State<'_, AppState>,
    video_id: String,
) -> Result<(), String> {
    let removed = {
        let mut videos = state.overlay.videos.lock();
        let idx = videos
            .iter()
            .position(|v| v.id == video_id)
            .ok_or_else(|| "Overlay video not found.".to_string())?;
        let item = videos.remove(idx);
        state.overlay.store.save_videos(&videos)?;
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
fn play_overlay_video(state: State<'_, AppState>, video_id: String) -> Result<OverlayVideo, String> {
    state.overlay.play_video_by_id(&video_id, None)
}

#[tauri::command]
fn stop_overlay_video(state: State<'_, AppState>) {
    state.overlay.stop();
}

#[tauri::command]
fn update_overlay_settings(
    state: State<'_, AppState>,
    new_settings: OverlaySettings,
) -> Result<OverlaySettings, String> {
    let sanitized = OverlaySettings {
        max_duration_secs: new_settings.max_duration_secs.clamp(1, 60),
        width_pct: new_settings.width_pct.clamp(20, 100),
        ..new_settings
    };
    state.overlay.store.save_settings(&sanitized)?;
    *state.overlay.settings.lock() = sanitized.clone();
    Ok(sanitized)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let data_dir = resolve_data_dir(&handle);
            let store = DataStore::new(data_dir.clone());
            let settings = store.load_settings();
            let clips = store.load_clips();

            let overlay = OverlayHub::new(data_dir);
            overlay.start_server(handle.clone());

            let dsp = Arc::new(DspAtomics::new(
                settings.noise_gate_enabled,
                settings.noise_gate_threshold_db,
                settings.noise_suppression_enabled,
                settings.noise_suppression_level,
                settings.apply_dsp_to_replay,
            ));

            let capture = CaptureEngine::new(
                handle.clone(),
                settings.mic_gain,
                settings.secondary_gain,
                settings.app_audio_gain,
                settings.hear_myself_volume,
                settings.buffer_duration_secs as usize,
                dsp,
            );
            if settings.hear_myself_enabled {
                capture.set_hear_myself(
                    true,
                    settings.input_device.clone(),
                    settings.monitor_device.clone(),
                );
            }
            let playback = PlaybackEngine::new(handle.clone());

            app.manage(AppState {
                capture,
                playback,
                overlay,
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
            open_windows_app_volume,
            get_overlay_bootstrap,
            import_overlay_video,
            update_overlay_video,
            delete_overlay_video,
            play_overlay_video,
            stop_overlay_video,
            update_overlay_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ReplayX");
}
