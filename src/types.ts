export type PageId =
  | "dashboard"
  | "soundboard"
  | "recordings"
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
  error: string | null;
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
