export type PageId =
  | "dashboard"
  | "soundboard"
  | "recordings"
  | "overlay"
  | "devices"
  | "settings";

export interface AudioDeviceInfo {
  id: string;
  name: string;
  is_default: boolean;
  is_virtual: boolean;
}

export interface DeviceListResponse {
  inputs: AudioDeviceInfo[];
  outputs: AudioDeviceInfo[];
}

export interface AudioTelemetry {
  is_capturing: boolean;
  level: number;
  peak: number;
  buffer_seconds: number;
  max_seconds: number;
  actual_sample_rate: number;
  channels: number;
  memory_mb: number;
  waveform: number[];
  device_name: string;
  secondary_active: boolean;
  hear_myself_active: boolean;
  hear_myself_level: number;
  error: string | null;
  hear_myself_error: string | null;
}

export interface SoundClip {
  id: string;
  name: string;
  filename: string;
  file_path: string;
  duration_secs: number;
  sample_rate: number;
  channels: number;
  file_size: number;
  volume: number;
  looping: boolean;
  shortcut: string | null;
  source: "recording" | "import";
  created_at: string;
}

export interface AppSettings {
  input_device: string | null;
  secondary_input_device: string | null;
  secondary_input_enabled: boolean;
  secondary_gain: number;
  hear_myself_enabled: boolean;
  hear_myself_volume: number;
  app_audio_enabled: boolean;
  app_audio_device: string | null;
  app_audio_gain: number;
  noise_gate_enabled: boolean;
  noise_gate_threshold_db: number;
  noise_suppression_enabled: boolean;
  noise_suppression_level: number;
  apply_dsp_to_replay: boolean;
  output_device: string | null;
  monitor_device: string | null;
  monitor_enabled: boolean;
  virtual_mic_enabled: boolean;
  sample_rate: number;
  buffer_duration_secs: number;
  mic_gain: number;
  playback_volume: number;
  hotkey_save: string;
  hotkey_play_last: string;
  hotkey_stop: string;
  hotkey_noise_gate: string | null;
}

export interface BootstrapResponse {
  clips: SoundClip[];
  settings: AppSettings;
  devices: DeviceListResponse;
  telemetry: AudioTelemetry;
  recordings_dir: string;
}

export interface ToastMessage {
  id: string;
  type: "success" | "error" | "info";
  text: string;
}

export interface OverlayVideo {
  id: string;
  name: string;
  filename: string;
  file_path: string;
  file_size: number;
  volume: number;
  max_duration_secs: number;
  shortcut: string | null;
  tiktok_trigger: string | null;
  created_at: string;
}

export interface OverlaySettings {
  port: number;
  max_duration_secs: number;
  position: string;
  layout_mode: "horizontal" | "vertical";
  width_pct: number;
  muted_default: boolean;
  tiktok_username: string;
}

export interface OverlayBootstrapResponse {
  videos: OverlayVideo[];
  settings: OverlaySettings;
  overlay_url: string;
  webhook_url: string;
  running_port: number;
  server_error: string | null;
}
