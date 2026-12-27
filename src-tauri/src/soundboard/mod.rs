use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundClip {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub file_path: String,
    pub duration_secs: f32,
    pub sample_rate: u32,
    pub channels: u16,
    pub file_size: u64,
    pub volume: f32,
    pub looping: bool,
    pub shortcut: Option<String>,
    pub source: String, // "recording" | "import"
    pub created_at: String,
}

fn default_buffer_duration() -> u32 {
    15
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub monitor_device: Option<String>,
    pub monitor_enabled: bool,
    pub virtual_mic_enabled: bool,
    pub sample_rate: u32,
    #[serde(default = "default_buffer_duration")]
    pub buffer_duration_secs: u32,
    pub mic_gain: f32,
    pub playback_volume: f32,
    pub hotkey_save: String,
    pub hotkey_play_last: String,
    pub hotkey_stop: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            input_device: None,
            output_device: None,
            monitor_device: None,
            monitor_enabled: true,
            virtual_mic_enabled: false,
            sample_rate: 48_000,
            buffer_duration_secs: default_buffer_duration(),
            mic_gain: 1.0,
            playback_volume: 1.0,
            hotkey_save: "F8".into(),
            hotkey_play_last: "F9".into(),
            hotkey_stop: "F10".into(),
        }
    }
}

pub struct DataStore {
    pub data_dir: PathBuf,
    pub recordings_dir: PathBuf,
    library_path: PathBuf,
    settings_path: PathBuf,
}

impl DataStore {
    pub fn new(base_dir: PathBuf) -> Self {
        let recordings_dir = base_dir.join("recordings");
        let _ = fs::create_dir_all(&base_dir);
        let _ = fs::create_dir_all(&recordings_dir);
        Self {
            library_path: base_dir.join("sounds.json"),
            settings_path: base_dir.join("settings.json"),
            data_dir: base_dir,
            recordings_dir,
        }
    }

    pub fn load_clips(&self) -> Vec<SoundClip> {
        let Ok(raw) = fs::read_to_string(&self.library_path) else {
            return Vec::new();
        };
        let mut clips: Vec<SoundClip> = serde_json::from_str(&raw).unwrap_or_default();
        // Keep only clips whose underlying audio file still exists
        clips.retain(|c| PathBuf::from(&c.file_path).exists());
        clips
    }

    pub fn save_clips(&self, clips: &[SoundClip]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(clips)
            .map_err(|e| format!("Failed to serialize library: {e}"))?;
        fs::write(&self.library_path, json)
            .map_err(|e| format!("Failed to save library file: {e}"))
    }

    pub fn load_settings(&self) -> AppSettings {
        let Ok(raw) = fs::read_to_string(&self.settings_path) else {
            return AppSettings::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        fs::write(&self.settings_path, json)
            .map_err(|e| format!("Failed to save settings file: {e}"))
    }
}
