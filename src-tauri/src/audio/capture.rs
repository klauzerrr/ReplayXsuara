use crate::audio::buffer::{RingBuffer, WAVEFORM_BARS};
use crate::audio::dsp::DspProcessor;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const MAX_MONITOR_QUEUE_FRAMES: usize = 4_096; // ~85ms @ 48kHz for low-latency Hear Myself
const MAX_APP_QUEUE_SAMPLES: usize = 48_000;

pub struct DspAtomics {
    pub gate_enabled: AtomicBool,
    pub gate_threshold_db_bits: AtomicU32,
    pub ns_enabled: AtomicBool,
    pub ns_level_bits: AtomicU32,
    pub apply_to_replay: AtomicBool,
}

impl DspAtomics {
    pub fn new(
        gate_enabled: bool,
        gate_threshold_db: f32,
        ns_enabled: bool,
        ns_level: f32,
        apply_to_replay: bool,
    ) -> Self {
        Self {
            gate_enabled: AtomicBool::new(gate_enabled),
            gate_threshold_db_bits: AtomicU32::new(gate_threshold_db.clamp(-70.0, -5.0).to_bits()),
            ns_enabled: AtomicBool::new(ns_enabled),
            ns_level_bits: AtomicU32::new(ns_level.clamp(0.0, 1.0).to_bits()),
            apply_to_replay: AtomicBool::new(apply_to_replay),
        }
    }
}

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
    pub secondary_active: bool,
    pub hear_myself_active: bool,
    pub hear_myself_level: f32,
    pub error: Option<String>,
    pub hear_myself_error: Option<String>,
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
        "stereo mix",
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

enum CaptureCmd {
    /// Starts the Replay Capture stream (Desktop Audio Loopback / Stereo Mix ONLY).
    /// External Microphone is NEVER mixed into the replay buffer.
    StartReplay {
        replay_source: Option<String>,
        app_audio_enabled: bool,
        app_audio_device: Option<String>,
        duration_secs: usize,
    },
    StopReplay,
    /// Independently starts/stops Hear Myself (External Mic -> Monitor Headphones).
    SetHearMyself {
        enabled: bool,
        mic_device: Option<String>,
        monitor_device: Option<String>,
    },
}

pub struct CaptureEngine {
    buffer: Arc<Mutex<RingBuffer>>,
    is_capturing: Arc<AtomicBool>,
    hear_myself_active: Arc<AtomicBool>,
    replay_gain_bits: Arc<AtomicU32>,
    app_audio_gain_bits: Arc<AtomicU32>,
    mic_gain_bits: Arc<AtomicU32>,
    hear_myself_vol_bits: Arc<AtomicU32>,
    hear_myself_level_bits: Arc<AtomicU32>,
    dsp: Arc<DspAtomics>,
    last_error: Arc<Mutex<Option<String>>>,
    hear_myself_error: Arc<Mutex<Option<String>>>,
    active_device_name: Arc<Mutex<String>>,
    cmd_tx: Sender<CaptureCmd>,
}

impl CaptureEngine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        app: AppHandle,
        initial_mic_gain: f32,
        initial_replay_gain: f32,
        initial_app_audio_gain: f32,
        initial_hear_myself_vol: f32,
        initial_duration_secs: usize,
        dsp: Arc<DspAtomics>,
    ) -> Self {
        let buffer = Arc::new(Mutex::new(RingBuffer::with_duration(
            48_000,
            2,
            initial_duration_secs,
        )));
        let is_capturing = Arc::new(AtomicBool::new(false));
        let hear_myself_active = Arc::new(AtomicBool::new(false));
        let replay_gain_bits = Arc::new(AtomicU32::new(initial_replay_gain.clamp(0.0, 3.0).to_bits()));
        let app_audio_gain_bits = Arc::new(AtomicU32::new(
            initial_app_audio_gain.clamp(0.0, 3.0).to_bits(),
        ));
        let mic_gain_bits = Arc::new(AtomicU32::new(initial_mic_gain.clamp(0.0, 3.0).to_bits()));
        let hear_myself_vol_bits = Arc::new(AtomicU32::new(
            initial_hear_myself_vol.clamp(0.0, 2.0).to_bits(),
        ));
        let hear_myself_level_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
        let last_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let hear_myself_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let active_device_name = Arc::new(Mutex::new(String::new()));

        let (cmd_tx, cmd_rx) = mpsc::channel::<CaptureCmd>();

        let buf_thread = Arc::clone(&buffer);
        let cap_thread = Arc::clone(&is_capturing);
        let hm_act_thread = Arc::clone(&hear_myself_active);
        let replay_gain_thread = Arc::clone(&replay_gain_bits);
        let app_gain_thread = Arc::clone(&app_audio_gain_bits);
        let mic_gain_thread = Arc::clone(&mic_gain_bits);
        let hm_vol_thread = Arc::clone(&hear_myself_vol_bits);
        let hm_lvl_thread = Arc::clone(&hear_myself_level_bits);
        let dsp_thread = Arc::clone(&dsp);
        let err_thread = Arc::clone(&last_error);
        let hm_err_thread = Arc::clone(&hear_myself_error);
        let dev_name_thread = Arc::clone(&active_device_name);

        thread::Builder::new()
            .name("replayx-capture".into())
            .spawn(move || {
                let mut replay_stream: Option<cpal::Stream> = None;
                let mut app_audio_stream: Option<cpal::Stream> = None;
                let mut hm_input_stream: Option<cpal::Stream> = None;
                let mut hm_output_stream: Option<cpal::Stream> = None;
                let app_queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
                    MAX_APP_QUEUE_SAMPLES / 2,
                )));

                let emit_snapshot = |app: &AppHandle| {
                    let rb = buf_thread.lock();
                    let (level, peak) = rb.levels();
                    let telemetry = AudioTelemetry {
                        is_capturing: cap_thread.load(Ordering::SeqCst),
                        level,
                        peak,
                        buffer_seconds: rb.duration_secs(),
                        max_seconds: rb.max_duration_secs() as f32,
                        actual_sample_rate: rb.sample_rate(),
                        channels: rb.channels(),
                        memory_mb: rb.memory_bytes() as f32 / (1024.0 * 1024.0),
                        waveform: rb.waveform_bars(WAVEFORM_BARS),
                        device_name: dev_name_thread.lock().clone(),
                        secondary_active: cap_thread.load(Ordering::SeqCst),
                        hear_myself_active: hm_act_thread.load(Ordering::SeqCst),
                        hear_myself_level: f32::from_bits(hm_lvl_thread.load(Ordering::Relaxed)),
                        error: err_thread.lock().clone(),
                        hear_myself_error: hm_err_thread.lock().clone(),
                    };
                    drop(rb);
                    let _ = app.emit("audio-telemetry", telemetry);
                };

                loop {
                    let any_active = replay_stream.is_some() || hm_input_stream.is_some();
                    let wait_timeout = if any_active {
                        Duration::from_millis(50) // ~20 Hz smooth metering
                    } else {
                        Duration::from_millis(250) // low CPU idle
                    };

                    match cmd_rx.recv_timeout(wait_timeout) {
                        Ok(CaptureCmd::StartReplay {
                            replay_source,
                            app_audio_enabled,
                            app_audio_device,
                            duration_secs,
                        }) => {
                            replay_stream = None;
                            app_audio_stream = None;
                            app_queue.lock().clear();
                            cap_thread.store(false, Ordering::SeqCst);
                            *err_thread.lock() = None;

                            match start_replay_stream(
                                replay_source.as_deref(),
                                duration_secs,
                                Arc::clone(&buf_thread),
                                Arc::clone(&replay_gain_thread),
                                Arc::clone(&app_queue),
                                Arc::clone(&dsp_thread),
                                Arc::clone(&err_thread),
                            ) {
                                Ok((stream, resolved_name, replay_channels)) => {
                                    *dev_name_thread.lock() = resolved_name;
                                    cap_thread.store(true, Ordering::SeqCst);
                                    replay_stream = Some(stream);

                                    if app_audio_enabled {
                                        match start_app_audio_stream(
                                            app_audio_device.as_deref(),
                                            replay_channels,
                                            Arc::clone(&app_queue),
                                            Arc::clone(&app_gain_thread),
                                            Arc::clone(&err_thread),
                                        ) {
                                            Ok(s) => app_audio_stream = Some(s),
                                            Err(e) => {
                                                *err_thread.lock() = Some(format!("App Audio: {e}"));
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    *err_thread.lock() = Some(e);
                                    cap_thread.store(false, Ordering::SeqCst);
                                }
                            }
                            emit_snapshot(&app);
                        }
                        Ok(CaptureCmd::StopReplay) => {
                            replay_stream = None;
                            app_audio_stream = None;
                            app_queue.lock().clear();
                            cap_thread.store(false, Ordering::SeqCst);
                            *err_thread.lock() = None;
                            emit_snapshot(&app);
                        }
                        Ok(CaptureCmd::SetHearMyself {
                            enabled,
                            mic_device,
                            monitor_device,
                        }) => {
                            // Always tear down previous Hear Myself streams cleanly first
                            hm_input_stream = None;
                            hm_output_stream = None;
                            hm_act_thread.store(false, Ordering::SeqCst);
                            hm_lvl_thread.store(0.0_f32.to_bits(), Ordering::Relaxed);
                            *hm_err_thread.lock() = None;

                            if enabled {
                                match start_hear_myself_streams(
                                    mic_device.as_deref(),
                                    monitor_device.as_deref(),
                                    Arc::clone(&mic_gain_thread),
                                    Arc::clone(&hm_vol_thread),
                                    Arc::clone(&hm_lvl_thread),
                                    Arc::clone(&dsp_thread),
                                    Arc::clone(&hm_err_thread),
                                ) {
                                    Ok((in_s, out_s)) => {
                                        hm_input_stream = Some(in_s);
                                        hm_output_stream = Some(out_s);
                                        hm_act_thread.store(true, Ordering::SeqCst);
                                    }
                                    Err(e) => {
                                        *hm_err_thread.lock() = Some(e);
                                        hm_act_thread.store(false, Ordering::SeqCst);
                                    }
                                }
                            }
                            emit_snapshot(&app);
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if replay_stream.is_some() || hm_input_stream.is_some() {
                                emit_snapshot(&app);
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            drop(replay_stream);
                            drop(app_audio_stream);
                            drop(hm_input_stream);
                            drop(hm_output_stream);
                            break;
                        }
                    }
                }
            })
            .expect("Failed to spawn ReplayX capture thread");

        Self {
            buffer,
            is_capturing,
            hear_myself_active,
            replay_gain_bits,
            app_audio_gain_bits,
            mic_gain_bits,
            hear_myself_vol_bits,
            hear_myself_level_bits,
            dsp,
            last_error,
            hear_myself_error,
            active_device_name,
            cmd_tx,
        }
    }

    pub fn start_replay(
        &self,
        replay_source: Option<String>,
        app_audio_enabled: bool,
        app_audio_device: Option<String>,
        duration_secs: usize,
    ) {
        let _ = self.cmd_tx.send(CaptureCmd::StartReplay {
            replay_source,
            app_audio_enabled,
            app_audio_device,
            duration_secs,
        });
    }

    pub fn set_app_audio_gain(&self, gain: f32) {
        self.app_audio_gain_bits
            .store(gain.clamp(0.0, 3.0).to_bits(), Ordering::Relaxed);
    }

    pub fn update_dsp(
        &self,
        gate_enabled: bool,
        gate_threshold_db: f32,
        ns_enabled: bool,
        ns_level: f32,
        apply_to_replay: bool,
    ) {
        self.dsp.gate_enabled.store(gate_enabled, Ordering::Relaxed);
        self.dsp
            .gate_threshold_db_bits
            .store(gate_threshold_db.clamp(-70.0, -5.0).to_bits(), Ordering::Relaxed);
        self.dsp.ns_enabled.store(ns_enabled, Ordering::Relaxed);
        self.dsp
            .ns_level_bits
            .store(ns_level.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.dsp
            .apply_to_replay
            .store(apply_to_replay, Ordering::Relaxed);
    }

    pub fn stop_replay(&self) {
        let _ = self.cmd_tx.send(CaptureCmd::StopReplay);
    }

    pub fn set_hear_myself(
        &self,
        enabled: bool,
        mic_device: Option<String>,
        monitor_device: Option<String>,
    ) {
        let _ = self.cmd_tx.send(CaptureCmd::SetHearMyself {
            enabled,
            mic_device,
            monitor_device,
        });
    }

    pub fn set_duration(&self, duration_secs: usize) {
        let mut rb = self.buffer.lock();
        let sr = rb.sample_rate();
        let ch = rb.channels();
        rb.reconfigure(sr, ch, duration_secs);
    }

    pub fn is_capturing(&self) -> bool {
        self.is_capturing.load(Ordering::SeqCst)
    }

    pub fn set_mic_gain(&self, gain: f32) {
        self.mic_gain_bits
            .store(gain.clamp(0.0, 3.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_replay_gain(&self, gain: f32) {
        self.replay_gain_bits
            .store(gain.clamp(0.0, 3.0).to_bits(), Ordering::Relaxed);
    }

    pub fn set_hear_myself_volume(&self, volume: f32) {
        self.hear_myself_vol_bits
            .store(volume.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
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
        let cap = self.is_capturing();
        AudioTelemetry {
            is_capturing: cap,
            level,
            peak,
            buffer_seconds: rb.duration_secs(),
            max_seconds: rb.max_duration_secs() as f32,
            actual_sample_rate: rb.sample_rate(),
            channels: rb.channels(),
            memory_mb: rb.memory_bytes() as f32 / (1024.0 * 1024.0),
            waveform: rb.waveform_bars(WAVEFORM_BARS),
            device_name: self.active_device_name.lock().clone(),
            secondary_active: cap,
            hear_myself_active: self.hear_myself_active.load(Ordering::SeqCst),
            hear_myself_level: f32::from_bits(self.hear_myself_level_bits.load(Ordering::Relaxed)),
            error: self.last_error.lock().clone(),
            hear_myself_error: self.hear_myself_error.lock().clone(),
        }
    }
}

fn drain_app_queue(queue: &Mutex<VecDeque<f32>>, out: &mut Vec<f32>, needed: usize) {
    out.clear();
    let mut q = queue.lock();
    let take = q.len().min(needed);
    out.reserve(take);
    for _ in 0..take {
        if let Some(s) = q.pop_front() {
            out.push(s);
        }
    }
}

/// Captures Desktop Audio (WASAPI Loopback) or Stereo Mix / selected input into the RingBuffer,
/// optionally mixing a 2nd App Audio source and applying Noise Gate / Suppression if enabled.
/// External Microphone is NOT recorded here.
fn start_replay_stream(
    spec: Option<&str>,
    duration_secs: usize,
    buffer: Arc<Mutex<RingBuffer>>,
    gain_bits: Arc<AtomicU32>,
    app_queue: Arc<Mutex<VecDeque<f32>>>,
    dsp_cfg: Arc<DspAtomics>,
    last_error: Arc<Mutex<Option<String>>>,
) -> Result<(cpal::Stream, String, u16), String> {
    let raw = spec.unwrap_or("loopback:");
    let (device, is_loopback) = if let Some(name) = raw.strip_prefix("input:") {
        (
            find_input_device(if name.is_empty() { None } else { Some(name) })
                .ok_or_else(|| "Perangkat Stereo Mix / Input tidak ditemukan.".to_string())?,
            false,
        )
    } else {
        let name = raw.strip_prefix("loopback:").unwrap_or(raw);
        (
            find_output_device(if name.is_empty() { None } else { Some(name) })
                .ok_or_else(|| "Perangkat Desktop Output untuk loopback tidak ditemukan.".to_string())?,
            true,
        )
    };

    let dev_name = device
        .name()
        .unwrap_or_else(|_| "Desktop Audio".into());
    let label = if is_loopback {
        format!("[Desktop] {dev_name}")
    } else {
        format!("[Stereo/Input] {dev_name}")
    };

    let supported = if is_loopback {
        device
            .default_output_config()
            .map_err(|e| format!("Gagal membaca konfigurasi desktop audio: {e}"))?
    } else {
        device
            .default_input_config()
            .map_err(|e| format!("Gagal membaca konfigurasi Stereo Mix/Input: {e}"))?
    };

    let sample_format = supported.sample_format();
    let sr = supported.sample_rate().0;
    let ch = supported.channels();
    let config: StreamConfig = supported.into();

    {
        let mut rb = buffer.lock();
        rb.reconfigure(sr, ch, duration_secs);
    }

    let err_cb = {
        let last_error = Arc::clone(&last_error);
        move |err: cpal::StreamError| {
            *last_error.lock() = Some(format!("Replay stream error: {err}"));
        }
    };

    let process_and_push = move |samples: &[f32],
                                 gain: f32,
                                 dsp_proc: &mut DspProcessor,
                                 dsp_scratch: &mut Vec<f32>,
                                 app_scratch: &mut Vec<f32>,
                                 aq: &Mutex<VecDeque<f32>>,
                                 dc: &DspAtomics,
                                 buf: &Mutex<RingBuffer>| {
        drain_app_queue(aq, app_scratch, samples.len());
        if dc.apply_to_replay.load(Ordering::Relaxed) {
            let ge = dc.gate_enabled.load(Ordering::Relaxed);
            let gt = f32::from_bits(dc.gate_threshold_db_bits.load(Ordering::Relaxed));
            let ne = dc.ns_enabled.load(Ordering::Relaxed);
            let nl = f32::from_bits(dc.ns_level_bits.load(Ordering::Relaxed));
            dsp_scratch.clear();
            dsp_scratch.extend(
                samples
                    .iter()
                    .map(|&s| dsp_proc.process_sample(s, ne, nl, ge, gt)),
            );
            buf.lock()
                .push_samples_mixed(dsp_scratch, gain, app_scratch);
        } else {
            buf.lock().push_samples_mixed(samples, gain, app_scratch);
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            let aq = Arc::clone(&app_queue);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(sr);
            let mut dsp_scratch = Vec::with_capacity(4096);
            let mut app_scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    process_and_push(
                        data,
                        gain,
                        &mut dsp_proc,
                        &mut dsp_scratch,
                        &mut app_scratch,
                        &aq,
                        &dc,
                        &buf,
                    );
                },
                err_cb,
                None,
            )
        }
        SampleFormat::I16 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            let aq = Arc::clone(&app_queue);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(sr);
            let mut scratch = Vec::with_capacity(4096);
            let mut dsp_scratch = Vec::with_capacity(4096);
            let mut app_scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    process_and_push(
                        &scratch,
                        gain,
                        &mut dsp_proc,
                        &mut dsp_scratch,
                        &mut app_scratch,
                        &aq,
                        &dc,
                        &buf,
                    );
                },
                err_cb,
                None,
            )
        }
        SampleFormat::U16 => {
            let buf = Arc::clone(&buffer);
            let gb = Arc::clone(&gain_bits);
            let aq = Arc::clone(&app_queue);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(sr);
            let mut scratch = Vec::with_capacity(4096);
            let mut dsp_scratch = Vec::with_capacity(4096);
            let mut app_scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    process_and_push(
                        &scratch,
                        gain,
                        &mut dsp_proc,
                        &mut dsp_scratch,
                        &mut app_scratch,
                        &aq,
                        &dc,
                        &buf,
                    );
                },
                err_cb,
                None,
            )
        }
        _ => return Err("Format sampel audio tidak didukung.".into()),
    }
    .map_err(|e| format!("Gagal membuka stream rekaman desktop/stereo: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Gagal memulai rekaman desktop/stereo: {e}"))?;

    Ok((stream, label, ch))
}

fn start_app_audio_stream(
    spec: Option<&str>,
    dst_channels: u16,
    queue: Arc<Mutex<VecDeque<f32>>>,
    gain_bits: Arc<AtomicU32>,
    last_error: Arc<Mutex<Option<String>>>,
) -> Result<cpal::Stream, String> {
    let raw = spec.unwrap_or("loopback:");
    let (device, is_loopback) = if let Some(name) = raw.strip_prefix("input:") {
        (
            find_input_device(if name.is_empty() { None } else { Some(name) })
                .ok_or_else(|| "Perangkat App Audio input tidak ditemukan.".to_string())?,
            false,
        )
    } else {
        let name = raw.strip_prefix("loopback:").unwrap_or(raw);
        (
            find_output_device(if name.is_empty() { None } else { Some(name) })
                .ok_or_else(|| "Perangkat App Audio output tidak ditemukan.".to_string())?,
            true,
        )
    };

    let supported = if is_loopback {
        device
            .default_output_config()
            .map_err(|e| format!("Gagal membaca config App Audio output: {e}"))?
    } else {
        device
            .default_input_config()
            .map_err(|e| format!("Gagal membaca config App Audio input: {e}"))?
    };

    let sample_format = supported.sample_format();
    let src_ch = supported.channels().max(1) as usize;
    let dst_ch = dst_channels.max(1) as usize;
    let config: StreamConfig = supported.into();

    let push_app = move |q: &Mutex<VecDeque<f32>>, samples: &[f32], gain: f32| {
        let frames = samples.len() / src_ch;
        let mut guard = q.lock();
        for f in 0..frames {
            let base = f * src_ch;
            if dst_ch == 1 {
                let mut sum = 0.0_f32;
                for c in 0..src_ch {
                    sum += samples[base + c];
                }
                guard.push_back((sum / src_ch as f32) * gain);
            } else {
                let l = samples[base] * gain;
                let r = if src_ch >= 2 { samples[base + 1] * gain } else { l };
                guard.push_back(l);
                guard.push_back(r);
            }
        }
        while guard.len() > MAX_APP_QUEUE_SAMPLES {
            guard.pop_front();
        }
    };

    let err_cb = {
        let last_error = Arc::clone(&last_error);
        move |err: cpal::StreamError| {
            *last_error.lock() = Some(format!("App Audio stream error: {err}"));
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let q = Arc::clone(&queue);
            let gb = Arc::clone(&gain_bits);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    push_app(&q, data, gain);
                },
                err_cb,
                None,
            )
        }
        SampleFormat::I16 => {
            let q = Arc::clone(&queue);
            let gb = Arc::clone(&gain_bits);
            let mut scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    push_app(&q, &scratch, gain);
                },
                err_cb,
                None,
            )
        }
        SampleFormat::U16 => {
            let q = Arc::clone(&queue);
            let gb = Arc::clone(&gain_bits);
            let mut scratch = Vec::with_capacity(4096);
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    push_app(&q, &scratch, gain);
                },
                err_cb,
                None,
            )
        }
        _ => return Err("Format App Audio tidak didukung.".into()),
    }
    .map_err(|e| format!("Gagal membuka stream App Audio: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Gagal memulai stream App Audio: {e}"))?;

    Ok(stream)
}

/// Independent Voicemod-style Hear Myself stream:
/// Captures External Microphone and plays it straight to Monitor Headphones/Speakers
/// with simple linear resampling when sample rates differ.
/// NEVER writes to the replay RingBuffer.
fn start_hear_myself_streams(
    mic_device: Option<&str>,
    monitor_device: Option<&str>,
    mic_gain_bits: Arc<AtomicU32>,
    vol_bits: Arc<AtomicU32>,
    level_bits: Arc<AtomicU32>,
    dsp_cfg: Arc<DspAtomics>,
    last_error: Arc<Mutex<Option<String>>>,
) -> Result<(cpal::Stream, cpal::Stream), String> {
    let in_dev = find_input_device(mic_device)
        .ok_or_else(|| "Microphone external tidak ditemukan.".to_string())?;
    let out_dev = find_output_device(monitor_device)
        .ok_or_else(|| "Headset / output monitor tidak ditemukan.".to_string())?;

    let in_supported = in_dev
        .default_input_config()
        .map_err(|e| format!("Gagal membaca config mic external: {e}"))?;
    let out_supported = out_dev
        .default_output_config()
        .map_err(|e| format!("Gagal membaca config output monitor: {e}"))?;

    let in_format = in_supported.sample_format();
    let in_ch = in_supported.channels().max(1) as usize;
    let in_sr = in_supported.sample_rate().0.max(8_000);
    let in_config: StreamConfig = in_supported.into();

    let out_format = out_supported.sample_format();
    let out_ch = out_supported.channels().max(1) as usize;
    let out_sr = out_supported.sample_rate().0.max(8_000);
    let out_config: StreamConfig = out_supported.into();

    // Mono queue resampled from `in_sr` to `out_sr` for glitch-free low-latency monitoring
    let mono_queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
        MAX_MONITOR_QUEUE_FRAMES,
    )));
    let rate_ratio = out_sr as f64 / in_sr as f64;

    let push_mono = move |q: &Mutex<VecDeque<f32>>,
                          samples: &[f32],
                          gain: f32,
                          dsp_proc: &mut DspProcessor,
                          dc: &DspAtomics,
                          phase: &mut f64,
                          last_sample: &mut f32| {
        if samples.is_empty() {
            return 0.0_f32;
        }
        let ge = dc.gate_enabled.load(Ordering::Relaxed);
        let gt = f32::from_bits(dc.gate_threshold_db_bits.load(Ordering::Relaxed));
        let ne = dc.ns_enabled.load(Ordering::Relaxed);
        let nl = f32::from_bits(dc.ns_level_bits.load(Ordering::Relaxed));

        let frames = samples.len() / in_ch;
        let mut sum_sq = 0.0_f32;
        let mut guard = q.lock();
        for f in 0..frames {
            let base = f * in_ch;
            let mut mono = 0.0_f32;
            for c in 0..in_ch {
                mono += samples[base + c];
            }
            let raw = ((mono / in_ch as f32) * gain).clamp(-1.0, 1.0);
            let s = dsp_proc.process_sample(raw, ne, nl, ge, gt);
            sum_sq += s * s;

            *phase += rate_ratio;
            let emit_count = phase.floor() as usize;
            if emit_count > 0 {
                for k in 0..emit_count {
                    let t = (k + 1) as f32 / emit_count as f32;
                    let interp = *last_sample + (s - *last_sample) * t;
                    guard.push_back(interp);
                }
                *phase -= emit_count as f64;
            }
            *last_sample = s;
        }
        while guard.len() > MAX_MONITOR_QUEUE_FRAMES {
            guard.pop_front();
        }
        if frames > 0 {
            (sum_sq / frames as f32).sqrt().clamp(0.0, 1.0)
        } else {
            0.0
        }
    };

    let err_in = {
        let last_error = Arc::clone(&last_error);
        move |err: cpal::StreamError| {
            *last_error.lock() = Some(format!("Mic monitor input error: {err}"));
        }
    };

    let in_stream = match in_format {
        SampleFormat::F32 => {
            let q = Arc::clone(&mono_queue);
            let gb = Arc::clone(&mic_gain_bits);
            let lb = Arc::clone(&level_bits);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(in_sr);
            let mut phase = 0.0_f64;
            let mut last = 0.0_f32;
            in_dev.build_input_stream(
                &in_config,
                move |data: &[f32], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    let rms = push_mono(&q, data, gain, &mut dsp_proc, &dc, &mut phase, &mut last);
                    lb.store(rms.to_bits(), Ordering::Relaxed);
                },
                err_in,
                None,
            )
        }
        SampleFormat::I16 => {
            let q = Arc::clone(&mono_queue);
            let gb = Arc::clone(&mic_gain_bits);
            let lb = Arc::clone(&level_bits);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(in_sr);
            let mut scratch = Vec::with_capacity(2048);
            let mut phase = 0.0_f64;
            let mut last = 0.0_f32;
            in_dev.build_input_stream(
                &in_config,
                move |data: &[i16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    let rms =
                        push_mono(&q, &scratch, gain, &mut dsp_proc, &dc, &mut phase, &mut last);
                    lb.store(rms.to_bits(), Ordering::Relaxed);
                },
                err_in,
                None,
            )
        }
        SampleFormat::U16 => {
            let q = Arc::clone(&mono_queue);
            let gb = Arc::clone(&mic_gain_bits);
            let lb = Arc::clone(&level_bits);
            let dc = Arc::clone(&dsp_cfg);
            let mut dsp_proc = DspProcessor::new(in_sr);
            let mut scratch = Vec::with_capacity(2048);
            let mut phase = 0.0_f64;
            let mut last = 0.0_f32;
            in_dev.build_input_stream(
                &in_config,
                move |data: &[u16], _| {
                    let gain = f32::from_bits(gb.load(Ordering::Relaxed));
                    scratch.clear();
                    scratch.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    let rms =
                        push_mono(&q, &scratch, gain, &mut dsp_proc, &dc, &mut phase, &mut last);
                    lb.store(rms.to_bits(), Ordering::Relaxed);
                },
                err_in,
                None,
            )
        }
        _ => return Err("Format mikrofon external tidak didukung.".into()),
    }
    .map_err(|e| format!("Gagal membuka mic external: {e}"))?;

    let err_out = {
        let last_error = Arc::clone(&last_error);
        move |err: cpal::StreamError| {
            *last_error.lock() = Some(format!("Mic monitor output error: {err}"));
        }
    };

    let fill_out = move |out: &mut [f32], q: &Mutex<VecDeque<f32>>, vol: f32| {
        let mut guard = q.lock();
        for frame in out.chunks_mut(out_ch) {
            let s = (guard.pop_front().unwrap_or(0.0) * vol).clamp(-1.0, 1.0);
            for ch in frame.iter_mut() {
                *ch = s;
            }
        }
    };

    let out_stream = match out_format {
        SampleFormat::F32 => {
            let q = Arc::clone(&mono_queue);
            let vb = Arc::clone(&vol_bits);
            out_dev.build_output_stream(
                &out_config,
                move |out: &mut [f32], _| {
                    let vol = f32::from_bits(vb.load(Ordering::Relaxed));
                    fill_out(out, &q, vol);
                },
                err_out,
                None,
            )
        }
        SampleFormat::I16 => {
            let q = Arc::clone(&mono_queue);
            let vb = Arc::clone(&vol_bits);
            let mut scratch = Vec::with_capacity(2048);
            out_dev.build_output_stream(
                &out_config,
                move |out: &mut [i16], _| {
                    let vol = f32::from_bits(vb.load(Ordering::Relaxed));
                    scratch.resize(out.len(), 0.0);
                    fill_out(&mut scratch, &q, vol);
                    for (dst, &src) in out.iter_mut().zip(scratch.iter()) {
                        *dst = (src * i16::MAX as f32) as i16;
                    }
                },
                err_out,
                None,
            )
        }
        SampleFormat::U16 => {
            let q = Arc::clone(&mono_queue);
            let vb = Arc::clone(&vol_bits);
            let mut scratch = Vec::with_capacity(2048);
            out_dev.build_output_stream(
                &out_config,
                move |out: &mut [u16], _| {
                    let vol = f32::from_bits(vb.load(Ordering::Relaxed));
                    scratch.resize(out.len(), 0.0);
                    fill_out(&mut scratch, &q, vol);
                    for (dst, &src) in out.iter_mut().zip(scratch.iter()) {
                        *dst = ((src * 32767.0) + 32768.0) as u16;
                    }
                },
                err_out,
                None,
            )
        }
        _ => return Err("Format output headset tidak didukung.".into()),
    }
    .map_err(|e| format!("Gagal membuka headset untuk Hear Myself: {e}"))?;

    out_stream
        .play()
        .map_err(|e| format!("Gagal memulai output Hear Myself: {e}"))?;
    in_stream
        .play()
        .map_err(|e| format!("Gagal memulai input Hear Myself: {e}"))?;

    Ok((in_stream, out_stream))
}
