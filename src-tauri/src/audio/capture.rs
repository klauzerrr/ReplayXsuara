use crate::audio::buffer::{RingBuffer, WAVEFORM_BARS};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_virtual: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioTelemetry {
    pub is_capturing: bool,
    pub level: f32,
    pub peak: f32,
    pub buffer_seconds: f32,
    pub max_seconds: f32,
    pub actual_sample_rate: u32,
    pub channels: u16,
    pub memory_mb: f32,
    pub waveform: Vec<f32>,
    pub device_name: String,
    pub error: Option<String>,
}

pub fn is_virtual_device_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    const KEYWORDS: &[&str] = &[
        "vb-audio",
        "cable",
        "voicemeeter",
        "virtual",
        "steelseries sonar",
        "elgato",
        "wave link",
        "soundflower",
        "blackhole",
        "scream",
        "vac",
    ];
    KEYWORDS.iter().any(|kw| lower.contains(kw))
}

pub fn list_input_devices() -> Vec<AudioDeviceInfo> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    let mut out = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                let is_default = !default_name.is_empty() && name == default_name;
                let is_virtual = is_virtual_device_name(&name);
                out.push(AudioDeviceInfo {
                    id: name.clone(),
                    name,
                    is_default,
                    is_virtual,
                });
            }
        }
    }
    out
}

pub fn list_output_devices() -> Vec<AudioDeviceInfo> {
    let host = cpal::default_host();
    let default_name = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    let mut out = Vec::new();
    if let Ok(devices) = host.output_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                let is_default = !default_name.is_empty() && name == default_name;
                let is_virtual = is_virtual_device_name(&name);
                out.push(AudioDeviceInfo {
                    id: name.clone(),
                    name,
                    is_default,
                    is_virtual,
                });
            }
        }
    }
    out
}

pub fn find_output_device(name: Option<&str>) -> Option<Device> {
    let host = cpal::default_host();
    if let Some(target) = name.filter(|s| !s.is_empty()) {
        if let Ok(devices) = host.output_devices() {
            for dev in devices {
                if let Ok(n) = dev.name() {
                    if n == target {
                        return Some(dev);
                    }
                }
            }
        }
    }
    host.default_output_device()
}

fn find_input_device(name: Option<&str>) -> Option<Device> {
    let host = cpal::default_host();
    if let Some(target) = name.filter(|s| !s.is_empty()) {
        if let Ok(devices) = host.input_devices() {
            for dev in devices {
                if let Ok(n) = dev.name() {
                    if n == target {
                        return Some(dev);
                    }
                }
            }
        }
    }
    host.default_input_device()
}

fn select_stream_config(
    device: &Device,
    preferred_sr: u32,
) -> Result<(StreamConfig, SampleFormat), String> {
    let default_supported = device
        .default_input_config()
        .map_err(|e| format!("Failed to read input device config: {e}"))?;

    let sample_format = default_supported.sample_format();
    let channels = default_supported.channels().min(2).max(1);

    // Try preferred sample rate (44100 or 48000) if device supports it
    if let Ok(ranges) = device.supported_input_configs() {
        for range in ranges {
            if range.sample_format() == sample_format
                && range.min_sample_rate().0 <= preferred_sr
                && range.max_sample_rate().0 >= preferred_sr
            {
                let ch = channels.clamp(range.channels(), range.channels());
                let cfg = StreamConfig {
                    channels: ch,
                    sample_rate: cpal::SampleRate(preferred_sr),
                    buffer_size: cpal::BufferSize::Default,
                };
                return Ok((cfg, sample_format));
            }
        }
    }

    Ok((default_supported.into(), sample_format))
}

enum CaptureCmd {
    Start {
        device_name: Option<String>,
        sample_rate: u32,
        duration_secs: usize,
    },
    Stop,
}

pub struct CaptureEngine {
    buffer: Arc<Mutex<RingBuffer>>,
    is_capturing: Arc<AtomicBool>,
    gain_bits: Arc<AtomicU32>,
    last_error: Arc<Mutex<Option<String>>>,
    active_device_name: Arc<Mutex<String>>,
    cmd_tx: Sender<CaptureCmd>,
}

impl CaptureEngine {
    pub fn new(app: AppHandle, initial_gain: f32, initial_duration_secs: usize) -> Self {
        let buffer = Arc::new(Mutex::new(RingBuffer::with_duration(
            48_000,
            1,
            initial_duration_secs,
        )));
        let is_capturing = Arc::new(AtomicBool::new(false));
        let gain_bits = Arc::new(AtomicU32::new(initial_gain.clamp(0.0, 3.0).to_bits()));
        let last_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let active_device_name = Arc::new(Mutex::new(String::new()));

        let (cmd_tx, cmd_rx) = mpsc::channel::<CaptureCmd>();

        let buf_thread = Arc::clone(&buffer);
        let cap_thread = Arc::clone(&is_capturing);
        let gain_thread = Arc::clone(&gain_bits);
        let err_thread = Arc::clone(&last_error);
        let dev_name_thread = Arc::clone(&active_device_name);

        // Dedicated audio capture & telemetry thread
        thread::Builder::new()
            .name("replayx-capture".into())
            .spawn(move || {
                let mut current_stream: Option<cpal::Stream> = None;

                loop {
                    let wait_timeout = if current_stream.is_some() {
                        Duration::from_millis(50) // ~20 Hz telemetry while active
                    } else {
                        Duration::from_millis(250) // low CPU idle wait
                    };

                    match cmd_rx.recv_timeout(wait_timeout) {
                        Ok(CaptureCmd::Start {
                            device_name,
                            sample_rate,
                            duration_secs,
                        }) => {
                            // Drop old stream before starting new one
                            current_stream = None;
                            cap_thread.store(false, Ordering::SeqCst);
                            *err_thread.lock() = None;

                            match start_cpal_stream(
                                device_name.as_deref(),
                                sample_rate,
                                duration_secs,
                                Arc::clone(&buf_thread),
                                Arc::clone(&gain_thread),
                                Arc::clone(&err_thread),
                            ) {
                                Ok((stream, resolved_name)) => {
                                    *dev_name_thread.lock() = resolved_name;
                                    cap_thread.store(true, Ordering::SeqCst);
                                    current_stream = Some(stream);
                                }
                                Err(e) => {
                                    *err_thread.lock() = Some(e.clone());
                                    cap_thread.store(false, Ordering::SeqCst);
                                    let _ = app.emit(
                                        "audio-telemetry",
                                        AudioTelemetry {
                                            is_capturing: false,
                                            level: 0.0,
                                            peak: 0.0,
                                            buffer_seconds: 0.0,
                                            max_seconds: duration_secs as f32,
                                            actual_sample_rate: sample_rate,
                                            channels: 1,
                                            memory_mb: 0.0,
                                            waveform: vec![0.0; WAVEFORM_BARS],
                                            device_name: String::new(),
                                            error: Some(e),
                                        },
                                    );
                                }
                            }
                        }
                        Ok(CaptureCmd::Stop) => {
                            current_stream = None;
                            cap_thread.store(false, Ordering::SeqCst);
                            *err_thread.lock() = None;
                            let (sr, ch, dur, max_dur, mem) = {
                                let rb = buf_thread.lock();
                                (
                                    rb.sample_rate(),
                                    rb.channels(),
                                    rb.duration_secs(),
                                    rb.max_duration_secs() as f32,
                                    rb.memory_bytes() as f32 / (1024.0 * 1024.0),
                                )
                            };
                            let _ = app.emit(
                                "audio-telemetry",
                                AudioTelemetry {
                                    is_capturing: false,
                                    level: 0.0,
                                    peak: 0.0,
                                    buffer_seconds: dur,
                                    max_seconds: max_dur,
                                    actual_sample_rate: sr,
                                    channels: ch,
                                    memory_mb: mem,
                                    waveform: vec![0.0; WAVEFORM_BARS],
                                    device_name: dev_name_thread.lock().clone(),
                                    error: None,
                                },
                            );
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if current_stream.is_some() {
                                let err = err_thread.lock().clone();
                                let rb = buf_thread.lock();
                                let (level, peak) = rb.levels();
                                let telemetry = AudioTelemetry {
                                    is_capturing: true,
                                    level,
                                    peak,
                                    buffer_seconds: rb.duration_secs(),
                                    max_seconds: rb.max_duration_secs() as f32,
                                    actual_sample_rate: rb.sample_rate(),
                                    channels: rb.channels(),
                                    memory_mb: rb.memory_bytes() as f32 / (1024.0 * 1024.0),
                                    waveform: rb.waveform_bars(WAVEFORM_BARS),
                                    device_name: dev_name_thread.lock().clone(),
                                    error: err,
                                };
                                drop(rb);
                                let _ = app.emit("audio-telemetry", telemetry);
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            })
            .expect("Failed to spawn ReplayX capture thread");

        Self {
            buffer,
            is_capturing,
            gain_bits,
            last_error,
            active_device_name,
            cmd_tx,
        }
    }

    pub fn start(&self, device_name: Option<String>, sample_rate: u32, duration_secs: usize) {
        let _ = self.cmd_tx.send(CaptureCmd::Start {
            device_name,
            sample_rate,
            duration_secs,
        });
    }

    pub fn set_duration(&self, duration_secs: usize) {
        let mut rb = self.buffer.lock();
        let sr = rb.sample_rate();
        let ch = rb.channels();
        rb.reconfigure(sr, ch, duration_secs);
    }

    pub fn stop(&self) {
        let _ = self.cmd_tx.send(CaptureCmd::Stop);
    }

    pub fn is_capturing(&self) -> bool {
        self.is_capturing.load(Ordering::SeqCst)
    }

    pub fn set_gain(&self, gain: f32) {
        self.gain_bits
            .store(gain.clamp(0.0, 3.0).to_bits(), Ordering::Relaxed);
    }

    pub fn clear_buffer(&self) {
        self.buffer.lock().clear();
    }

    pub fn snapshot(&self) -> (Vec<f32>, u32, u16, f32) {
        self.buffer.lock().snapshot()
    }

    pub fn current_status(&self) -> AudioTelemetry {
        let rb = self.buffer.lock();
        let (level, peak) = rb.levels();
        AudioTelemetry {
            is_capturing: self.is_capturing(),
            level,
            peak,
            buffer_seconds: rb.duration_secs(),
            max_seconds: rb.max_duration_secs() as f32,
            actual_sample_rate: rb.sample_rate(),
            channels: rb.channels(),
            memory_mb: rb.memory_bytes() as f32 / (1024.0 * 1024.0),
            waveform: rb.waveform_bars(WAVEFORM_BARS),
            device_name: self.active_device_name.lock().clone(),
            error: self.last_error.lock().clone(),
        }
    }
}

fn start_cpal_stream(
    device_name: Option<&str>,
    preferred_sr: u32,
    duration_secs: usize,
    buffer: Arc<Mutex<RingBuffer>>,
    gain_bits: Arc<AtomicU32>,
    last_error: Arc<Mutex<Option<String>>>,
) -> Result<(cpal::Stream, String), String> {
    let device = find_input_device(device_name)
        .ok_or_else(|| "No microphone input device found.".to_string())?;

    let resolved_name = device.name().unwrap_or_else(|_| "Unknown Microphone".into());
    let (config, sample_format) = select_stream_config(&device, preferred_sr)?;

    {
        let mut rb = buffer.lock();
        rb.reconfigure(config.sample_rate.0, config.channels, duration_secs);
    }

    let err_cb = {
        let last_error = Arc::clone(&last_error);
        move |err: cpal::StreamError| {
            *last_error.lock() = Some(format!("Audio stream error: {err}"));
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    buf.lock().push_samples(data, gain);
                },
                err_cb,
                None,
            )
        }
        SampleFormat::I16 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            let mut scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    buf.lock().push_samples(&scratch, gain);
                },
                err_cb,
                None,
            )
        }
        SampleFormat::U16 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            let mut scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    buf.lock().push_samples(&scratch, gain);
                },
                err_cb,
                None,
            )
        }
        _ => return Err("Unsupported microphone sample format.".into()),
    }
    .map_err(|e| format!("Failed to open microphone stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start microphone stream: {e}"))?;

    Ok((stream, resolved_name))
}
