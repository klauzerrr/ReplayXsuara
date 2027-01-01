use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const DEFAULT_OVERLAY_PORT: u16 = 47890;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayVideo {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub file_path: String,
    pub file_size: u64,
    pub volume: f32,
    pub max_duration_secs: u32,
    pub shortcut: Option<String>,
    pub tiktok_trigger: Option<String>,
    pub created_at: String,
}

fn default_layout_mode() -> String {
    "horizontal".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlaySettings {
    pub port: u16,
    pub max_duration_secs: u32,
    pub position: String, // "center" | "bottom-left" | "bottom-right" | "top-left" | "top-right" | "fullscreen"
    #[serde(default = "default_layout_mode")]
    pub layout_mode: String, // "horizontal" (16:9) | "vertical" (9:16)
    pub width_pct: u32,      // 20..=100
    pub muted_default: bool,
    pub tiktok_username: String,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            port: DEFAULT_OVERLAY_PORT,
            max_duration_secs: 60,
            position: "center".into(),
            layout_mode: default_layout_mode(),
            width_pct: 70,
            muted_default: false,
            tiktok_username: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OverlayEvent {
    Play {
        video_id: String,
        name: String,
        url: String,
        volume: f32,
        max_duration_secs: u32,
        position: String,
        layout_mode: String,
        width_pct: u32,
        muted: bool,
        sender: Option<String>,
    },
    Stop,
}

pub struct OverlayStore {
    pub videos_dir: PathBuf,
    videos_path: PathBuf,
    settings_path: PathBuf,
}

impl OverlayStore {
    pub fn new(base_dir: PathBuf) -> Self {
        let videos_dir = base_dir.join("overlays");
        let _ = fs::create_dir_all(&base_dir);
        let _ = fs::create_dir_all(&videos_dir);
        Self {
            videos_path: base_dir.join("overlay_videos.json"),
            settings_path: base_dir.join("overlay_settings.json"),
            videos_dir,
        }
    }

    pub fn load_videos(&self) -> Vec<OverlayVideo> {
        let Ok(raw) = fs::read_to_string(&self.videos_path) else {
            return Vec::new();
        };
        let mut items: Vec<OverlayVideo> = serde_json::from_str(&raw).unwrap_or_default();
        items.retain(|v| PathBuf::from(&v.file_path).exists());
        items
    }

    pub fn save_videos(&self, videos: &[OverlayVideo]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(videos)
            .map_err(|e| format!("Failed to serialize overlay videos: {e}"))?;
        fs::write(&self.videos_path, json)
            .map_err(|e| format!("Failed to save overlay videos: {e}"))
    }

    pub fn load_settings(&self) -> OverlaySettings {
        let Ok(raw) = fs::read_to_string(&self.settings_path) else {
            return OverlaySettings::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &OverlaySettings) -> Result<(), String> {
        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize overlay settings: {e}"))?;
        fs::write(&self.settings_path, json)
            .map_err(|e| format!("Failed to save overlay settings: {e}"))
    }
}

pub struct OverlayHub {
    pub store: OverlayStore,
    pub videos: Mutex<Vec<OverlayVideo>>,
    pub settings: Mutex<OverlaySettings>,
    subscribers: Mutex<Vec<Sender<String>>>,
    pub running_port: Mutex<Option<u16>>,
    pub server_error: Mutex<Option<String>>,
}

impl OverlayHub {
    pub fn new(base_dir: PathBuf) -> Arc<Self> {
        let store = OverlayStore::new(base_dir);
        let videos = store.load_videos();
        let settings = store.load_settings();
        Arc::new(Self {
            store,
            videos: Mutex::new(videos),
            settings: Mutex::new(settings),
            subscribers: Mutex::new(Vec::new()),
            running_port: Mutex::new(None),
            server_error: Mutex::new(None),
        })
    }

    pub fn broadcast(&self, event: &OverlayEvent) {
        if let Ok(json) = serde_json::to_string(event) {
            let mut subs = self.subscribers.lock();
            subs.retain(|tx| tx.send(json.clone()).is_ok());
        }
    }

    pub fn play_video_by_id(&self, video_id: &str, sender: Option<String>) -> Result<OverlayVideo, String> {
        let video = self
            .videos
            .lock()
            .iter()
            .find(|v| v.id == video_id)
            .cloned()
            .ok_or_else(|| "Overlay video not found.".to_string())?;

        let settings = self.settings.lock().clone();
        let port = self.running_port.lock().unwrap_or(settings.port);
        let max_dur = video
            .max_duration_secs
            .min(settings.max_duration_secs)
            .clamp(1, 60);

        let evt = OverlayEvent::Play {
            video_id: video.id.clone(),
            name: video.name.clone(),
            url: format!("http://127.0.0.1:{port}/video/{}", video.id),
            volume: video.volume.clamp(0.0, 2.0),
            max_duration_secs: max_dur,
            position: settings.position,
            layout_mode: settings.layout_mode,
            width_pct: settings.width_pct.clamp(20, 100),
            muted: settings.muted_default,
            sender,
        };
        self.broadcast(&evt);
        Ok(video)
    }

    pub fn trigger_by_query(
        &self,
        id: Option<&str>,
        name: Option<&str>,
        gift: Option<&str>,
        sender: Option<String>,
    ) -> Result<OverlayVideo, String> {
        let found_id = {
            let list = self.videos.lock();
            if let Some(target_id) = id.filter(|s| !s.trim().is_empty()) {
                list.iter().find(|v| v.id == target_id).map(|v| v.id.clone())
            } else if let Some(target_gift) = gift.filter(|s| !s.trim().is_empty()) {
                let g = target_gift.trim().to_lowercase();
                list.iter()
                    .find(|v| {
                        v.tiktok_trigger
                            .as_deref()
                            .map(|t| t.trim().to_lowercase() == g)
                            .unwrap_or(false)
                    })
                    .or_else(|| list.iter().find(|v| v.name.to_lowercase() == g))
                    .map(|v| v.id.clone())
            } else if let Some(target_name) = name.filter(|s| !s.trim().is_empty()) {
                let n = target_name.trim().to_lowercase();
                list.iter()
                    .find(|v| v.name.to_lowercase() == n)
                    .or_else(|| list.iter().find(|v| v.name.to_lowercase().contains(&n)))
                    .map(|v| v.id.clone())
            } else {
                list.first().map(|v| v.id.clone())
            }
        };

        let vid_id = found_id.ok_or_else(|| "No matching overlay video found.".to_string())?;
        self.play_video_by_id(&vid_id, sender)
    }

    pub fn stop(&self) {
        self.broadcast(&OverlayEvent::Stop);
    }

    pub fn start_server(self: &Arc<Self>, app: AppHandle) {
        let preferred_port = self.settings.lock().port;
        let bind_result = TcpListener::bind(("127.0.0.1", preferred_port))
            .map(|l| (l, preferred_port))
            .or_else(|_| TcpListener::bind(("127.0.0.1", 0)).map(|l| {
                let p = l.local_addr().map(|a| a.port()).unwrap_or(preferred_port);
                (l, p)
            }));

        let (listener, actual_port) = match bind_result {
            Ok(pair) => pair,
            Err(e) => {
                *self.server_error.lock() = Some(format!("Failed to start OBS overlay server: {e}"));
                return;
            }
        };

        *self.running_port.lock() = Some(actual_port);
        *self.server_error.lock() = None;

        let hub = Arc::clone(self);
        thread::Builder::new()
            .name("replayx-overlay-http".into())
            .spawn(move || {
                for incoming in listener.incoming() {
                    let Ok(stream) = incoming else {
                        continue;
                    };
                    let hub_conn = Arc::clone(&hub);
                    let app_conn = app.clone();
                    thread::spawn(move || {
                        let _ = handle_connection(stream, hub_conn, app_conn);
                    });
                }
            })
            .ok();
    }
}

fn handle_connection(
    mut stream: TcpStream,
    hub: Arc<OverlayHub>,
    app: AppHandle,
) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0];
    let full_target = parts[1];

    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }

    let content_len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(64 * 1024);

    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        reader.read_exact(&mut body)?;
    }

    let (path, query_str) = match full_target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (full_target, ""),
    };
    let query = parse_query(query_str);

    if method == "OPTIONS" {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Length: 0\r\n\r\n";
        stream.write_all(resp.as_bytes())?;
        return Ok(());
    }

    match path {
        "/" | "/overlay" => {
            let html = OVERLAY_HTML.as_bytes();
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n",
                html.len()
            );
            stream.write_all(header.as_bytes())?;
            stream.write_all(html)?;
        }
        "/events" => {
            handle_sse(stream, hub)?;
        }
        "/health" => {
            let count = hub.videos.lock().len();
            let payload = format!(r#"{{"ok":true,"videos":{count}}}"#);
            write_json(&mut stream, "200 OK", &payload)?;
        }
        "/stop" => {
            hub.stop();
            write_json(&mut stream, "200 OK", r#"{"ok":true,"stopped":true}"#)?;
        }
        "/trigger" => {
            #[derive(Deserialize, Default)]
            struct TriggerBody {
                video_id: Option<String>,
                id: Option<String>,
                name: Option<String>,
                gift: Option<String>,
                event: Option<String>,
                username: Option<String>,
            }
            let parsed: TriggerBody = if !body.is_empty() {
                serde_json::from_slice(&body).unwrap_or_default()
            } else {
                TriggerBody::default()
            };

            let id = query.get("id").map(|s| s.as_str()).or(parsed.video_id.as_deref()).or(parsed.id.as_deref());
            let name = query.get("name").map(|s| s.as_str()).or(parsed.name.as_deref());
            let gift = query
                .get("gift")
                .map(|s| s.as_str())
                .or_else(|| query.get("event").map(|s| s.as_str()))
                .or(parsed.gift.as_deref())
                .or(parsed.event.as_deref());
            let sender = query
                .get("username")
                .cloned()
                .or(parsed.username);

            match hub.trigger_by_query(id, name, gift, sender.clone()) {
                Ok(video) => {
                    let _ = app.emit("overlay-triggered", serde_json::json!({
                        "video_id": video.id,
                        "name": video.name,
                        "sender": sender,
                    }));
                    let json = serde_json::to_string(&serde_json::json!({
                        "ok": true,
                        "played": video.name,
                        "video_id": video.id,
                    }))
                    .unwrap_or_else(|_| r#"{"ok":true}"#.into());
                    write_json(&mut stream, "200 OK", &json)?;
                }
                Err(err) => {
                    let json = serde_json::to_string(&serde_json::json!({
                        "ok": false,
                        "error": err,
                    }))
                    .unwrap_or_else(|_| r#"{"ok":false}"#.into());
                    write_json(&mut stream, "404 Not Found", &json)?;
                }
            }
        }
        p if p.starts_with("/video/") => {
            let vid_id = p.trim_start_matches("/video/");
            let range_hdr = headers.get("range").map(|s| s.as_str());
            serve_video(&mut stream, &hub, vid_id, range_hdr)?;
        }
        _ => {
            write_json(&mut stream, "404 Not Found", r#"{"ok":false,"error":"Not found"}"#)?;
        }
    }

    Ok(())
}

fn handle_sse(mut stream: TcpStream, hub: Arc<OverlayHub>) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(None);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nAccess-Control-Allow-Origin: *\r\n\r\n: connected\n\n";
    stream.write_all(header.as_bytes())?;
    stream.flush()?;

    let (tx, rx) = mpsc::channel::<String>();
    hub.subscribers.lock().push(tx);

    loop {
        match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(data) => {
                let msg = format!("data: {data}\n\n");
                if stream.write_all(msg.as_bytes()).is_err() || stream.flush().is_err() {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Keep-alive ping so OBS Chromium doesn't drop SSE connection
                if stream.write_all(b": ping\n\n").is_err() || stream.flush().is_err() {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}

fn serve_video(
    stream: &mut TcpStream,
    hub: &OverlayHub,
    vid_id: &str,
    range_header: Option<&str>,
) -> std::io::Result<()> {
    let video = hub
        .videos
        .lock()
        .iter()
        .find(|v| v.id == vid_id)
        .cloned();

    let Some(video) = video else {
        return write_json(stream, "404 Not Found", r#"{"error":"Video not found"}"#);
    };

    let path = PathBuf::from(&video.file_path);
    let Ok(mut file) = File::open(&path) else {
        return write_json(stream, "404 Not Found", r#"{"error":"Video file missing"}"#);
    };

    let file_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let mime = match ext.as_str() {
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        _ => "video/mp4",
    };

    let (start, end, is_partial) = parse_range(range_header, file_len);
    if start >= file_len && file_len > 0 {
        let resp = format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{file_len}\r\n\r\n");
        return stream.write_all(resp.as_bytes());
    }
    let length = if file_len == 0 { 0 } else { end - start + 1 };

    let header = if is_partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Type: {mime}\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {start}-{end}/{file_len}\r\nContent-Length: {length}\r\nAccess-Control-Allow-Origin: *\r\n\r\n"
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nAccept-Ranges: bytes\r\nContent-Length: {length}\r\nAccess-Control-Allow-Origin: *\r\n\r\n"
        )
    };

    stream.write_all(header.as_bytes())?;
    let _ = file.seek(SeekFrom::Start(start));

    let mut remaining = length;
    let mut buf = [0u8; 64 * 1024];
    while remaining > 0 {
        let to_read = (buf.len() as u64).min(remaining) as usize;
        let n = file.read(&mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        stream.write_all(&buf[..n])?;
        remaining -= n as u64;
    }
    stream.flush()?;
    Ok(())
}

fn parse_range(range_header: Option<&str>, file_len: u64) -> (u64, u64, bool) {
    if file_len == 0 {
        return (0, 0, false);
    }
    let Some(hdr) = range_header else {
        return (0, file_len - 1, false);
    };
    let Some(spec) = hdr.strip_prefix("bytes=") else {
        return (0, file_len - 1, false);
    };
    let Some((s, e)) = spec.split_once('-') else {
        return (0, file_len - 1, false);
    };
    let start = s.trim().parse::<u64>().unwrap_or(0).min(file_len - 1);
    let end = e
        .trim()
        .parse::<u64>()
        .unwrap_or(file_len - 1)
        .min(file_len - 1)
        .max(start);
    (start, end, true)
}

fn parse_query(q: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn percent_decode(s: &str) -> String {
    let s = s.replace('+', " ");
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn write_json(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}

const OVERLAY_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>ReplayX OBS Video Overlay</title>
<style>
  html, body {
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
    font-family: 'Segoe UI', system-ui, sans-serif;
  }
  #stage {
    position: fixed;
    inset: 0;
    display: flex;
    padding: 28px;
    box-sizing: border-box;
    pointer-events: none;
    align-items: center;
    justify-content: center;
  }
  #stage.pos-top-left { align-items: flex-start; justify-content: flex-start; }
  #stage.pos-top-right { align-items: flex-start; justify-content: flex-end; }
  #stage.pos-bottom-left { align-items: flex-end; justify-content: flex-start; }
  #stage.pos-bottom-right { align-items: flex-end; justify-content: flex-end; }
  #stage.pos-fullscreen { padding: 0; align-items: center; justify-content: center; }
  #stage.layout-vertical { padding: 18px; }
  #stage.layout-vertical.pos-fullscreen { padding: 0; }
  #stage.layout-vertical #card {
    max-width: 100%;
    max-height: 92vh;
  }
  #stage.layout-vertical video {
    max-height: calc(100vh - 36px);
    aspect-ratio: 9 / 16;
    object-fit: cover;
  }
  #stage.layout-vertical.pos-fullscreen video {
    width: 100%;
    height: 100%;
    max-height: 100vh;
    aspect-ratio: auto;
    object-fit: cover;
  }

  #card {
    position: relative;
    opacity: 0;
    transform: scale(0.92);
    transition: opacity 0.25s ease, transform 0.25s ease;
    max-width: 100%;
    max-height: 100%;
    border-radius: 16px;
    overflow: hidden;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.55);
  }
  #stage.pos-fullscreen #card {
    width: 100% !important;
    height: 100% !important;
    border-radius: 0;
    box-shadow: none;
  }
  #card.visible {
    opacity: 1;
    transform: scale(1);
  }
  video {
    display: block;
    width: 100%;
    height: auto;
    max-height: calc(100vh - 56px);
    background: transparent;
    object-fit: contain;
  }
  #stage.pos-fullscreen video {
    width: 100%;
    height: 100%;
    max-height: 100vh;
    object-fit: cover;
  }
  #badge {
    position: absolute;
    left: 14px;
    bottom: 14px;
    padding: 6px 14px;
    border-radius: 999px;
    background: rgba(11, 13, 18, 0.82);
    border: 1px solid rgba(139, 92, 246, 0.65);
    color: #fff;
    font-size: 16px;
    font-weight: 700;
    display: none;
    text-shadow: 0 1px 4px rgba(0,0,0,0.6);
  }
</style>
</head>
<body>
  <div id="stage" class="pos-center">
    <div id="card">
      <video id="vid" playsinline></video>
      <div id="badge"></div>
    </div>
  </div>
<script>
  const stage = document.getElementById('stage');
  const card = document.getElementById('card');
  const vid = document.getElementById('vid');
  const badge = document.getElementById('badge');
  let stopTimer = null;

  function hideVideo() {
    if (stopTimer) { clearTimeout(stopTimer); stopTimer = null; }
    card.classList.remove('visible');
    setTimeout(() => {
      if (!card.classList.contains('visible')) {
        vid.pause();
        vid.removeAttribute('src');
        vid.load();
        badge.style.display = 'none';
      }
    }, 260);
  }

  vid.addEventListener('ended', hideVideo);
  vid.addEventListener('error', hideVideo);

  function playEvent(ev) {
    if (stopTimer) { clearTimeout(stopTimer); stopTimer = null; }
    const layout = ev.layout_mode === 'vertical' ? 'layout-vertical' : 'layout-horizontal';
    stage.className = 'pos-' + (ev.position || 'center') + ' ' + layout;
    if (ev.position !== 'fullscreen') {
      card.style.width = Math.max(20, Math.min(100, ev.width_pct || 70)) + '%';
    } else {
      card.style.width = '100%';
    }

    if (ev.sender) {
      badge.textContent = ev.sender + ' • ' + (ev.name || '');
      badge.style.display = 'block';
    } else {
      badge.style.display = 'none';
    }

    vid.muted = !!ev.muted;
    vid.volume = Math.max(0, Math.min(1, ev.volume ?? 0.5));
    vid.src = ev.url + '?t=' + Date.now();
    vid.play().then(() => {
      card.classList.add('visible');
    }).catch(() => {
      // Fallback: if browser blocks autoplay with audio, retry muted
      vid.muted = true;
      vid.play().then(() => card.classList.add('visible')).catch(hideVideo);
    });

    const maxMs = Math.max(1, Math.min(60, ev.max_duration_secs || 60)) * 1000;
    stopTimer = setTimeout(hideVideo, maxMs);
  }

  function connect() {
    const es = new EventSource('/events');
    es.onmessage = (msg) => {
      try {
        const data = JSON.parse(msg.data);
        if (data.type === 'play') playEvent(data);
        else if (data.type === 'stop') hideVideo();
      } catch (_) {}
    };
    es.onerror = () => {
      es.close();
      setTimeout(connect, 2000);
    };
  }
  connect();
</script>
</body>
</html>
"#;
