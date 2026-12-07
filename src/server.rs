use crate::{audio, config::{Config, transfer_dir}, gpu::GpuCapture, remote::{self, InputEvent}};
use axum::{
    Router, Json,
    body::{Body, to_bytes},
    extract::{Query, State, ws::{Message, WebSocket, WebSocketUpgrade, rejection::WebSocketUpgradeRejection}},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{collections::HashMap, fs, net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, path::PathBuf,
    sync::{Arc, Mutex, atomic::{AtomicU64, AtomicUsize, Ordering}, mpsc::Sender}, time::{Duration, Instant}};
use tokio::sync::oneshot;

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

pub struct Stats {
    pub viewers: AtomicUsize,
    pub audio: AtomicUsize,
    pub frame_ms: Arc<AtomicU64>,
}
impl Default for Stats {
    fn default() -> Self { Self { viewers: AtomicUsize::new(0), audio: AtomicUsize::new(0), frame_ms: Arc::new(AtomicU64::new(0)) } }
}

struct CounterGuard<'a>(&'a AtomicUsize);
impl Drop for CounterGuard<'_> {
    fn drop(&mut self) { self.0.fetch_sub(1, Ordering::Relaxed); }
}

#[derive(Clone)]
struct AppState {
    config: Arc<Mutex<Config>>,
    stats: Arc<Stats>,
    input: Sender<InputEvent>,
    relay: bool,
}

pub struct ServerHandle {
    shutdown: Option<oneshot::Sender<()>>,
    pub link: String,
}
impl ServerHandle {
    pub fn stop(&mut self) { if let Some(sender) = self.shutdown.take() { let _ = sender.send(()); } }
}
impl Drop for ServerHandle { fn drop(&mut self) { self.stop(); } }

pub fn start(config: Arc<Mutex<Config>>, stats: Arc<Stats>, relay: bool) -> Result<ServerHandle, String> {
    let current = config.lock().map_err(|err| err.to_string())?.clone();
    let mut addresses = vec![IpAddr::V4(Ipv4Addr::LOCALHOST)];
    for item in if_addrs::get_if_addrs().map_err(|err| err.to_string())? {
        if let IpAddr::V4(ip) = item.ip() {
            let bytes = ip.octets();
            if ip.is_private() || (bytes[0] == 100 && (64..=127).contains(&bytes[1])) {
                if !addresses.contains(&IpAddr::V4(ip)) { addresses.push(IpAddr::V4(ip)); }
            }
        }
    }
    let mut listeners = Vec::new();
    let mut bound_addresses = Vec::new();
    for ip in &addresses {
        match std::net::TcpListener::bind(SocketAddr::new(*ip, current.port)) {
            Ok(listener) => { listener.set_nonblocking(true).map_err(|err| err.to_string())?; listeners.push(listener); bound_addresses.push(*ip); }
            Err(err) if *ip == IpAddr::V4(Ipv4Addr::LOCALHOST) => return Err(err.to_string()),
            Err(_) => {}
        }
    }
    let host = bound_addresses.iter().copied().find(|ip| *ip != IpAddr::V4(Ipv4Addr::LOCALHOST))
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let state = AppState { config, stats, input: remote::input_sender(), relay };
    let (shutdown, mut receiver) = oneshot::channel::<()>();
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Builder::new_multi_thread().enable_all().build() else { return };
        runtime.block_on(async move {
            let app = router(state);
            let mut tasks = Vec::new();
            for listener in listeners {
                let Ok(listener) = tokio::net::TcpListener::from_std(listener) else { continue };
                tasks.push(tokio::spawn(axum::serve(listener, app.clone()).into_future()));
            }
            tokio::select! { _ = &mut receiver => {}, _ = futures_util::future::join_all(tasks) => {} }
        });
    });
    Ok(ServerHandle { shutdown: Some(shutdown), link: format!("http://{host}:{}/?key={}", current.port, current.token) })
}

fn router(state: AppState) -> Router {
    let basic = Router::new().route("/", get(page)).route("/wake-info", get(wake_info)).route("/wake", post(wake));
    if state.relay { return basic.with_state(state); }
    basic
        .route("/displays", get(displays))
        .route("/stream", get(stream))
        .route("/audio", get(audio_stream))
        .route("/files", get(files))
        .route("/files/get", get(file_get))
        .route("/files/upload", post(file_upload))
        .route("/clipboard", get(clipboard_get).post(clipboard_set))
        .with_state(state)
}

fn is_auth(state: &AppState, headers: &HeaderMap, query: &HashMap<String, String>) -> bool {
    let token = &state.config.lock().unwrap().token;
    let submitted = query.get("key").map(String::as_str).or_else(|| {
        headers.get(header::COOKIE).and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').find_map(|pair| pair.trim().strip_prefix("yv_session=")))
    });
    submitted.is_some_and(|candidate| constant_time_eq(candidate.as_bytes(), token.as_bytes()))
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() { return false; }
    let mut result = 0u8;
    for (a, b) in left.iter().zip(right) { result |= a ^ b; }
    result == 0
}

fn secure_response(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    response
}

async fn page(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return secure_response(StatusCode::UNAUTHORIZED.into_response()); }
    let html = if state.relay { include_str!("../wake.html") } else { include_str!("../viewer.html") };
    let mut response = Html(html).into_response();
    if query.contains_key("key") {
        let token = state.config.lock().unwrap().token.clone();
        if let Ok(cookie) = HeaderValue::from_str(&format!("yv_session={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age=2592000")) {
            response.headers_mut().insert(header::SET_COOKIE, cookie);
        }
    }
    secure_response(response)
}

async fn displays(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    Json(remote::displays()).into_response()
}

async fn stream(ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>, State(state): State<AppState>, headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let Ok(ws) = ws else { return StatusCode::BAD_REQUEST.into_response() };
    ws.on_upgrade(move |socket| stream_session(socket, state))
}

async fn audio_stream(ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>, State(state): State<AppState>, headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let Ok(ws) = ws else { return StatusCode::BAD_REQUEST.into_response() };
    ws.on_upgrade(move |socket| audio_session(socket, state))
}

async fn audio_session(mut socket: WebSocket, state: AppState) {
    let (mut samples, running) = match tokio::task::spawn_blocking(audio::start).await {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => { let _ = socket.send(Message::Text(json!({"type":"error","message":error}).to_string().into())).await; return; }
        Err(error) => { let _ = socket.send(Message::Text(json!({"type":"error","message":error.to_string()}).to_string().into())).await; return; }
    };
    state.stats.audio.fetch_add(1, Ordering::Relaxed);
    let _audio_guard = CounterGuard(&state.stats.audio);
    let _ = socket.send(Message::Text(r#"{"type":"format","sampleRate":32000,"channels":1,"encoding":"pcm16"}"#.into())).await;
    loop {
        tokio::select! {
            pcm = samples.recv() => {
                let Some(pcm) = pcm else { break };
                if socket.send(Message::Binary(pcm.into())).await.is_err() { break; }
            }
            message = socket.recv() => { if message.is_none() || matches!(message, Some(Ok(Message::Close(_)))) { break; } }
        }
    }
    running.store(false, Ordering::Relaxed);
}

async fn stream_session(mut socket: WebSocket, state: AppState) {
    state.stats.viewers.fetch_add(1, Ordering::Relaxed);
    let _viewer_guard = CounterGuard(&state.stats.viewers);
    let session = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
    let mut display = 0usize;
    if let Ok(mut gpu) = GpuCapture::start(display, state.stats.frame_ms.clone()) {
        if gpu_session(&mut socket, &state, &mut gpu, &mut display, session).await {
            let _ = state.input.send(InputEvent { message: json!({"type":"releaseAll"}), display, session });
            return;
        }
        gpu.stop();
    }
    gdi_session(&mut socket, &state, display, session).await;
    let _ = state.input.send(InputEvent { message: json!({"type":"releaseAll"}), display, session });
}

async fn gpu_session(socket: &mut WebSocket, state: &AppState, gpu: &mut GpuCapture, display: &mut usize, session: u64) -> bool {
    loop {
        tokio::select! {
            changed = gpu.frames.changed() => {
                if changed.is_err() { return false; }
                let frame = gpu.frames.borrow_and_update().clone();
                if !frame.is_empty() && socket.send(Message::Binary(frame.into())).await.is_err() { return true; }
            }
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { return true };
                if let Message::Text(text) = message {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        match value["type"].as_str().unwrap_or("") {
                            "display" => {
                                let requested = value["id"].as_u64().unwrap_or(0) as usize;
                                if requested != *display {
                                    gpu.stop(); *display = requested;
                                    match GpuCapture::start(*display, state.stats.frame_ms.clone()) {
                                        Ok(new_capture) => *gpu = new_capture,
                                        Err(_) => return false,
                                    }
                                }
                            }
                            "quality" => {
                                let quality = match value["id"].as_i64().unwrap_or(1) { 0 => 58, 2 => 88, _ => 75 };
                                gpu.quality.store(quality, Ordering::Relaxed);
                            }
                            _ => { let _ = state.input.send(InputEvent { message: value, display: *display, session }); }
                        }
                    }
                }
            }
        }
    }
}

async fn gdi_session(socket: &mut WebSocket, state: &AppState, mut display: usize, session: u64) {
    let mut interval = tokio::time::interval(Duration::from_millis(33));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let screens = screenshots::Screen::all().unwrap_or_default();
    let mut quality = 75;
    loop {
        tokio::select! {
            _ = interval.tick() => {
                let start = Instant::now();
                let Some(screen) = screens.get(display).or_else(|| screens.first()).copied() else { break };
                let frame = tokio::task::spawn_blocking(move || remote::capture_jpeg(screen, quality)).await;
                let Ok(Ok(jpeg)) = frame else { break };
                state.stats.frame_ms.store(start.elapsed().as_millis() as u64, Ordering::Relaxed);
                if socket.send(Message::Binary(jpeg.into())).await.is_err() { break; }
            }
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { break };
                if let Message::Text(text) = message {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        match value["type"].as_str().unwrap_or("") {
                            "display" => display = value["id"].as_u64().unwrap_or(0) as usize,
                            "quality" => {
                                let mode = value["id"].as_i64().unwrap_or(1);
                                let frame_interval;
                                (quality, frame_interval) = match mode { 0 => (58, 33), 2 => (88, 66), _ => (75, 50) };
                                interval = tokio::time::interval(Duration::from_millis(frame_interval));
                                interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                            }
                            _ => { let _ = state.input.send(InputEvent { message: value, display, session }); }
                        }
                    }
                }
            }
        }
    }
}

async fn wake_info(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    Json(json!({"configured": !state.config.lock().unwrap().wake_mac.is_empty()})).into_response()
}

async fn wake(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let config = state.config.lock().unwrap().clone();
    match send_wake(&config.wake_mac, &config.wake_broadcast) {
        Ok(()) => Json(json!({"sent":true})).into_response(),
        Err(message) => (StatusCode::BAD_REQUEST, Json(json!({"error":message}))).into_response(),
    }
}

pub fn send_wake(mac: &str, broadcast: &str) -> Result<(), String> {
    let parts: Vec<_> = mac.split([':', '-']).collect();
    if parts.len() != 6 { return Err("Invalid MAC address".into()); }
    let mut address = [0u8; 6];
    for (index, part) in parts.iter().enumerate() { address[index] = u8::from_str_radix(part, 16).map_err(|_| "Invalid MAC address")?; }
    let ip: Ipv4Addr = broadcast.parse().map_err(|_| "Invalid broadcast address")?;
    let mut packet = [0xffu8; 102];
    for chunk in packet[6..].chunks_exact_mut(6) { chunk.copy_from_slice(&address); }
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|err| err.to_string())?;
    socket.set_broadcast(true).map_err(|err| err.to_string())?;
    socket.send_to(&packet, (ip, 9)).map_err(|err| err.to_string())?;
    Ok(())
}

fn valid_name(name: &str) -> Option<String> {
    let name = PathBuf::from(name);
    let value = name.file_name()?.to_str()?.trim();
    if value.is_empty() || value == "." || value == ".." || value.chars().any(|ch| ch == '\\' || ch == '/' || ch.is_control()) { return None; }
    Some(value.to_string())
}

async fn files(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let folder = transfer_dir(); let _ = fs::create_dir_all(&folder);
    let mut entries: Vec<_> = fs::read_dir(folder).into_iter().flatten().flatten()
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?; if !metadata.is_file() { return None; }
            Some((metadata.modified().ok(), json!({"name":entry.file_name().to_string_lossy(),"size":metadata.len()})))
        }).collect();
    entries.sort_by_key(|entry| entry.0); entries.reverse();
    Json(entries.into_iter().take(100).map(|entry| entry.1).collect::<Vec<_>>()).into_response()
}

async fn file_get(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let Some(name) = query.get("name").and_then(|name| valid_name(name)) else { return StatusCode::BAD_REQUEST.into_response() };
    match tokio::fs::read(transfer_dir().join(&name)).await {
        Ok(bytes) => { let mut response = Body::from(bytes).into_response(); response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/octet-stream")); response },
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn file_upload(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>, body: Body) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let Some(name) = query.get("name").and_then(|name| valid_name(name)) else { return StatusCode::BAD_REQUEST.into_response() };
    let Ok(bytes) = to_bytes(body, 100 * 1024 * 1024).await else { return StatusCode::PAYLOAD_TOO_LARGE.into_response() };
    let folder = transfer_dir(); if tokio::fs::create_dir_all(&folder).await.is_err() { return StatusCode::INTERNAL_SERVER_ERROR.into_response(); }
    let mut target = folder.join(&name); let mut number = 1;
    while target.exists() { target = folder.join(format!("{number}-{name}")); number += 1; }
    match tokio::fs::write(&target, &bytes).await {
        Ok(()) => Json(json!({"name":target.file_name().unwrap().to_string_lossy(),"size":bytes.len()})).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn clipboard_get(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    match tokio::task::spawn_blocking(|| arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text())).await {
        Ok(Ok(text)) => Json(json!({"text":text})).into_response(),
        _ => Json(json!({"text":""})).into_response(),
    }
}

async fn clipboard_set(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>, body: Body) -> Response {
    if !is_auth(&state, &headers, &query) { return StatusCode::UNAUTHORIZED.into_response(); }
    let Ok(bytes) = to_bytes(body, 100_000).await else { return StatusCode::PAYLOAD_TOO_LARGE.into_response() };
    let Ok(text) = String::from_utf8(bytes.to_vec()) else { return StatusCode::BAD_REQUEST.into_response() };
    match tokio::task::spawn_blocking(move || arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text))).await {
        Ok(Ok(())) => StatusCode::OK.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
