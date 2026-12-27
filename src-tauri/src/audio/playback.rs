use crate::audio::capture::find_output_device;
use rodio::{Decoder, OutputStream, Sink, Source};
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
pub struct PlaybackStateEvent {
    pub playing_ids: Vec<String>,
}

enum PlaybackCmd {
    Play {
        clip_id: String,
        path: PathBuf,
        volume: f32,
        looping: bool,
        master_volume: f32,
        output_device: Option<String>,
        monitor_device: Option<String>,
        monitor_enabled: bool,
    },
    StopClip {
        clip_id: String,
    },
    StopAll,
    SetMasterVolume {
        volume: f32,
    },
}

struct ActiveOutput {
    _stream: OutputStream,
    sink: Sink,
    clip_volume: f32,
}

pub struct PlaybackEngine {
    cmd_tx: Sender<PlaybackCmd>,
}

impl PlaybackEngine {
    pub fn new(app: AppHandle) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<PlaybackCmd>();

        thread::Builder::new()
            .name("replayx-playback".into())
            .spawn(move || {
                // clip_id -> list of active device outputs (primary + optional monitor)
                let mut active: HashMap<String, Vec<ActiveOutput>> = HashMap::new();
                let mut master_volume: f32;

                let emit_state = |map: &HashMap<String, Vec<ActiveOutput>>| {
                    let mut ids: Vec<String> = map.keys().cloned().collect();
                    ids.sort();
                    let _ = app.emit("playback-state", PlaybackStateEvent { playing_ids: ids });
                };

                loop {
                    let timeout = if active.is_empty() {
                        Duration::from_millis(250)
                    } else {
                        Duration::from_millis(120)
                    };

                    match cmd_rx.recv_timeout(timeout) {
                        Ok(PlaybackCmd::Play {
                            clip_id,
                            path,
                            volume,
                            looping,
                            master_volume: mv,
                            output_device,
                            monitor_device,
                            monitor_enabled,
                        }) => {
                            master_volume = mv.clamp(0.0, 2.0);
                            let effective_vol = (volume.clamp(0.0, 2.0) * master_volume).clamp(0.0, 2.5);

                            // Replace existing playback for the same clip
                            if let Some(old_list) = active.remove(&clip_id) {
                                for o in old_list {
                                    o.sink.stop();
                                }
                            }

                            let mut outputs = Vec::new();
                            let primary_name = output_device.clone();

                            if let Some(out) = spawn_sink(
                                &path,
                                primary_name.as_deref(),
                                effective_vol,
                                volume,
                                looping,
                            ) {
                                outputs.push(out);
                            }

                            // If monitor is enabled and points to a different device, play simultaneously
                            if monitor_enabled {
                                let should_monitor = match (&output_device, &monitor_device) {
                                    (Some(o), Some(m)) => !m.is_empty() && m != o,
                                    (Some(o), None) => !o.is_empty(),
                                    (None, Some(m)) => !m.is_empty(),
                                    (None, None) => false,
                                };
                                if should_monitor {
                                    if let Some(mon_out) = spawn_sink(
                                        &path,
                                        monitor_device.as_deref(),
                                        effective_vol,
                                        volume,
                                        looping,
                                    ) {
                                        outputs.push(mon_out);
                                    }
                                }
                            }

                            if !outputs.is_empty() {
                                active.insert(clip_id, outputs);
                                emit_state(&active);
                            }
                        }
                        Ok(PlaybackCmd::StopClip { clip_id }) => {
                            if let Some(list) = active.remove(&clip_id) {
                                for o in list {
                                    o.sink.stop();
                                }
                                emit_state(&active);
                            }
                        }
                        Ok(PlaybackCmd::StopAll) => {
                            if !active.is_empty() {
                                for (_, list) in active.drain() {
                                    for o in list {
                                        o.sink.stop();
                                    }
                                }
                                emit_state(&active);
                            }
                        }
                        Ok(PlaybackCmd::SetMasterVolume { volume }) => {
                            master_volume = volume.clamp(0.0, 2.0);
                            for list in active.values() {
                                for o in list {
                                    o.sink.set_volume(
                                        (o.clip_volume * master_volume).clamp(0.0, 2.5),
                                    );
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            let before = active.len();
                            active.retain(|_, list| {
                                list.retain(|o| !o.sink.empty());
                                !list.is_empty()
                            });
                            if active.len() != before {
                                emit_state(&active);
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            })
            .expect("Failed to spawn ReplayX playback thread");

        Self { cmd_tx }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn play(
        &self,
        clip_id: String,
        path: PathBuf,
        volume: f32,
        looping: bool,
        master_volume: f32,
        output_device: Option<String>,
        monitor_device: Option<String>,
        monitor_enabled: bool,
    ) {
        let _ = self.cmd_tx.send(PlaybackCmd::Play {
            clip_id,
            path,
            volume,
            looping,
            master_volume,
            output_device,
            monitor_device,
            monitor_enabled,
        });
    }

    pub fn stop_clip(&self, clip_id: String) {
        let _ = self.cmd_tx.send(PlaybackCmd::StopClip { clip_id });
    }

    pub fn stop_all(&self) {
        let _ = self.cmd_tx.send(PlaybackCmd::StopAll);
    }

    pub fn set_master_volume(&self, volume: f32) {
        let _ = self.cmd_tx.send(PlaybackCmd::SetMasterVolume { volume });
    }
}

fn spawn_sink(
    path: &PathBuf,
    device_name: Option<&str>,
    effective_vol: f32,
    clip_volume: f32,
    looping: bool,
) -> Option<ActiveOutput> {
    let device = find_output_device(device_name)?;
    let (stream, handle) = OutputStream::try_from_device(&device).ok()?;
    let sink = Sink::try_new(&handle).ok()?;
    sink.set_volume(effective_vol);

    let file = File::open(path).ok()?;
    let source = Decoder::new(BufReader::new(file)).ok()?;

    if looping {
        sink.append(source.repeat_infinite());
    } else {
        sink.append(source);
    }

    Some(ActiveOutput {
        _stream: stream,
        sink,
        clip_volume,
    })
}
