use crate::accessibility::{self, CursorContext, InsertOutcome};
use crate::config::Mapping;
use crate::history::{self, HistoryEntry};
use crate::secrets;
use crate::AppState;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{FutureExt, SinkExt, StreamExt};
use handy_recorder::{AudioChunk, EndReason, ErrorKind, Recorder, RecorderConfig, Sink};
use serde::Serialize;
use serde_json::{json, Value};
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Error as WsError;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

type WsSink = SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>;
type WsSource = SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>;

const SPEECHIFY_WS_BASE: &str = "wss://api.speechify.ai/v1/audio/dictation/ws";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PhaseEvent {
    phase: String,
    session_id: u64,
    text: Option<String>,
    inserted: Option<bool>,
    message: Option<String>,
}

struct DoneInfo {
    text: String,
    audio_duration_ms: u64,
}

enum Outcome {
    Done {
        text: String,
        audio_duration_ms: u64,
        duration_ms: u64,
        inserted: bool,
        message: Option<String>,
        app_name: Option<String>,
    },
    Error(String),
    Cancelled,
}

/// Receives 16 kHz mono f32 chunks from handy-recorder and converts them to
/// the 16-bit little-endian PCM that Speechify expects.
struct CaptureSink {
    tx: mpsc::Sender<Vec<i16>>,
    app: AppHandle,
    level: f32,
    last_emit: Instant,
}

impl Sink for CaptureSink {
    fn process_chunk(&mut self, chunk: AudioChunk<'_>) {
        let frames = chunk.valid_frames.min(chunk.samples.len());
        if frames == 0 {
            return;
        }
        let mut pcm = Vec::with_capacity(frames);
        let mut sum_sq = 0.0f32;
        for &sample in &chunk.samples[..frames] {
            let clamped = sample.clamp(-1.0, 1.0);
            sum_sq += clamped * clamped;
            pcm.push((clamped * 32767.0) as i16);
        }
        let _ = self.tx.try_send(pcm);

        // Send a smoothed microphone level to the pill about 20 times a second.
        let rms = (sum_sq / frames as f32).sqrt();
        let raw = (rms * 6.0).min(1.0);
        self.level = if raw > self.level {
            raw
        } else {
            self.level * 0.86
        };
        if self.last_emit.elapsed() >= Duration::from_millis(50) {
            self.last_emit = Instant::now();
            let _ = self.app.emit("dictation-level", self.level);
        }
    }
}

fn lock_control(state: &AppState) -> std::sync::MutexGuard<'_, crate::DictationControl> {
    state.dictation.lock().unwrap_or_else(|e| e.into_inner())
}

/// Stops the active dictation if there is one. Used when a held shortcut is
/// released. Does nothing when dictation is already idle.
pub fn stop(app: &AppHandle) {
    let state = app.state::<AppState>();
    let control = lock_control(&state);
    if control.active {
        if let Some(tx) = &control.stop_tx {
            let _ = tx.send(true);
        }
    }
}

/// Cancels the active dictation and throws away its audio and text. Used by
/// the Escape key. Does nothing when dictation is already idle.
pub fn cancel(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut control = lock_control(&state);
    if !control.active {
        return;
    }
    control.cancel_requested = true;
    if let Some(tx) = &control.stop_tx {
        let _ = tx.send(true);
    }
}

fn is_cancelled(app: &AppHandle, session_id: u64) -> bool {
    let state = app.state::<AppState>();
    let control = lock_control(&state);
    control.session_id == session_id && control.cancel_requested
}

/// Hotkey, tray item, and main button all call this. A second press while
/// dictating stops the current dictation and finishes the text.
pub async fn toggle(app: AppHandle) {
    let (session_id, stop_rx, stop_tx) = {
        let state = app.state::<AppState>();
        let mut control = lock_control(&state);
        if control.active {
            if let Some(tx) = &control.stop_tx {
                let _ = tx.send(true);
            }
            return;
        }
        control.active = true;
        control.cancel_requested = false;
        control.session_id += 1;
        control.last_error = None;
        control.phase = "connecting".to_string();
        let (tx, rx) = watch::channel(false);
        control.stop_tx = Some(tx.clone());
        (control.session_id, rx, tx)
    };

    crate::escape::start(&app);
    crate::escape::set_active(true);
    publish_phase(&app, session_id, "connecting", None, None, None);

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        run_session(handle, session_id, stop_rx, stop_tx).await;
    });
}

fn publish_phase(
    app: &AppHandle,
    session_id: u64,
    phase: &str,
    text: Option<String>,
    inserted: Option<bool>,
    message: Option<String>,
) {
    {
        let state = app.state::<AppState>();
        let mut control = lock_control(&state);
        if control.session_id == session_id {
            control.phase = phase.to_string();
        }
    }
    match phase {
        "connecting" | "listening" | "finishing" => crate::pill::show(app),
        "done" | "error" | "idle" => crate::pill::hide(app),
        _ => {}
    }
    let _ = app.emit(
        "dictation-phase",
        PhaseEvent {
            phase: phase.to_string(),
            session_id,
            text,
            inserted,
            message,
        },
    );
}

async fn run_session(
    app: AppHandle,
    session_id: u64,
    stop_rx: watch::Receiver<bool>,
    stop_tx: watch::Sender<bool>,
) {
    let outcome = AssertUnwindSafe(run_session_inner(&app, session_id, stop_rx, stop_tx))
        .catch_unwind()
        .await
        .unwrap_or_else(|_| {
            eprintln!("[homer {session_id}] session panicked; resetting");
            Outcome::Error("Dictation stopped unexpectedly. Try again.".to_string())
        });

    // Escape is only captured while a session is running.
    crate::escape::set_active(false);

    match outcome {
        Outcome::Done {
            text,
            audio_duration_ms,
            duration_ms,
            inserted,
            message,
            app_name,
        } => {
            let has_text = !text.trim().is_empty();
            if has_text {
                let entry = HistoryEntry {
                    id: format!("{}-{}", session_id, history::now_ms()),
                    text: text.clone(),
                    created_at: history::now_ms(),
                    duration_ms,
                    audio_duration_ms,
                    style: app
                        .state::<AppState>()
                        .config
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .style
                        .clone(),
                    app_name,
                    inserted,
                };
                let dir = app.state::<AppState>().config_dir.clone();
                if history::append(&dir, entry).is_ok() {
                    let _ = app.emit("history-updated", ());
                }
            }

            {
                let state = app.state::<AppState>();
                let mut control = lock_control(&state);
                if control.session_id == session_id {
                    control.active = false;
                    control.stop_tx = None;
                    control.cancel_requested = false;
                    if has_text {
                        control.last_text = Some(text.clone());
                    }
                }
            }
            eprintln!(
                "[homer {session_id}] done ({} chars, inserted: {inserted})",
                text.chars().count()
            );
            publish_phase(
                &app,
                session_id,
                "done",
                Some(text),
                Some(inserted),
                message,
            );
            settle_to_idle(&app, session_id, "done", 1400).await;
        }
        Outcome::Error(message) => {
            {
                let state = app.state::<AppState>();
                let mut control = lock_control(&state);
                if control.session_id == session_id {
                    control.active = false;
                    control.stop_tx = None;
                    control.cancel_requested = false;
                    control.last_error = Some(message.clone());
                }
            }
            eprintln!("[homer {session_id}] error: {message}");
            publish_phase(&app, session_id, "error", None, None, Some(message));
            // There is no pill, so show the window when dictation fails.
            crate::tray::show_main(&app, Some("settings"));
            settle_to_idle(&app, session_id, "error", 3000).await;
        }
        Outcome::Cancelled => {
            {
                let state = app.state::<AppState>();
                let mut control = lock_control(&state);
                if control.session_id == session_id {
                    control.active = false;
                    control.stop_tx = None;
                    control.cancel_requested = false;
                }
            }
            eprintln!("[homer {session_id}] cancelled");
            publish_phase(&app, session_id, "idle", None, None, None);
        }
    }
}

/// Returns a finished or failed dictation to idle after a short delay.
async fn settle_to_idle(app: &AppHandle, session_id: u64, shown_phase: &str, delay_ms: u64) {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    let still_current = {
        let state = app.state::<AppState>();
        let control = lock_control(&state);
        control.session_id == session_id && control.phase == shown_phase && !control.active
    };
    if !still_current {
        return;
    }
    publish_phase(app, session_id, "idle", None, None, None);
}

async fn run_session_inner(
    app: &AppHandle,
    session_id: u64,
    mut stop_rx: watch::Receiver<bool>,
    stop_tx: watch::Sender<bool>,
) -> Outcome {
    let started_at = Instant::now();
    if *stop_rx.borrow() {
        return Outcome::Cancelled;
    }

    let dir = app.state::<AppState>().config_dir.clone();
    let config = app
        .state::<AppState>()
        .config
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();

    // Start the microphone first. The macOS microphone indicator turns on
    // right away, and audio queues briefly while we read settings and connect.
    let (audio_tx, mut audio_rx) = mpsc::channel::<Vec<i16>>(256);
    let sink = CaptureSink {
        tx: audio_tx,
        app: app.clone(),
        level: 0.0,
        last_emit: Instant::now(),
    };

    let failure_slot: Arc<StdMutex<Option<String>>> = Arc::new(StdMutex::new(None));
    let failure_handler = {
        let slot = failure_slot.clone();
        let tx = stop_tx.clone();
        move |error: handy_recorder::Error| {
            if let Ok(mut guard) = slot.lock() {
                if guard.is_none() {
                    *guard = Some(mic_error(&error));
                }
            }
            // Ask the session to finish and collect whatever text exists.
            let _ = tx.send(true);
        }
    };

    let mut recorder_config = RecorderConfig::speech();
    // Always use the built-in MacBook microphone, not Bluetooth headsets.
    // A headset mic switches the output to mono while it records.
    recorder_config.device = built_in_microphone();
    let opened = tokio::task::spawn_blocking(move || {
        Recorder::<CaptureSink>::open_with_failure_handler(recorder_config, failure_handler)
    })
    .await;
    let recorder = match opened {
        Ok(Ok(recorder)) => recorder,
        Ok(Err(error)) => return Outcome::Error(mic_error(&error)),
        Err(_) => return Outcome::Error("Could not start the microphone.".to_string()),
    };
    if let Err(error) = recorder.start(sink) {
        return Outcome::Error(mic_error(&error.error));
    }
    eprintln!("[homer {session_id}] microphone started");

    if *stop_rx.borrow() {
        let _ = stop_recorder(recorder).await;
        return Outcome::Cancelled;
    }

    // Read the API key and cursor context with hard time limits. A slow
    // keychain or a busy target app must never leave the user stuck.
    let key_dir = dir.clone();
    let key_task = tokio::task::spawn_blocking(move || secrets::get_api_key(&key_dir));
    let context_task = tokio::task::spawn_blocking(accessibility::read_context);

    let api_key = match tokio::time::timeout(Duration::from_secs(4), key_task).await {
        Ok(Ok(key)) => key,
        _ => {
            eprintln!("[homer {session_id}] key lookup timed out; trying private file");
            secrets::get_file_api_key(&dir)
        }
    };
    let context = match tokio::time::timeout(Duration::from_secs(2), context_task).await {
        Ok(Ok(context)) => context,
        _ => {
            eprintln!("[homer {session_id}] context read skipped");
            CursorContext::default()
        }
    };

    if *stop_rx.borrow() {
        let _ = stop_recorder(recorder).await;
        return Outcome::Cancelled;
    }

    let Some(api_key) = api_key else {
        let _ = stop_recorder(recorder).await;
        return Outcome::Error(
            "Could not read your Speechify API key. Save it again in Setup \u{2192} API key & style."
                .to_string(),
        );
    };

    let context_payload = build_context(&config.dictionary, &config.mappings, &context);
    eprintln!("[homer {session_id}] connecting to Speechify");

    // Wait for the socket, but honor a second hotkey press and a 15-second cap.
    let remote = tokio::select! {
        biased;
        changed = stop_rx.changed() => {
            let _ = changed;
            None
        }
        result = tokio::time::timeout(
            Duration::from_secs(15),
            open_remote(&api_key, &config.style, context_payload),
        ) => Some(result),
    };
    let (mut write, mut read) = match remote {
        None => {
            let mic_failure = stop_recorder(recorder)
                .await
                .or_else(|| failure_slot.lock().ok().and_then(|guard| guard.clone()));
            eprintln!("[homer {session_id}] cancelled while connecting");
            if is_cancelled(app, session_id) {
                return Outcome::Cancelled;
            }
            return match mic_failure {
                Some(message) => Outcome::Error(message),
                None => Outcome::Cancelled,
            };
        }
        Some(Ok(Ok(pair))) => pair,
        Some(Ok(Err(message))) => {
            let _ = stop_recorder(recorder).await;
            eprintln!("[homer {session_id}] connect failed: {message}");
            return Outcome::Error(message);
        }
        Some(Err(_)) => {
            let _ = stop_recorder(recorder).await;
            eprintln!("[homer {session_id}] connect timed out");
            return Outcome::Error(
                "Could not reach Speechify within 15 seconds. Check your network and try again."
                    .to_string(),
            );
        }
    };

    if *stop_rx.borrow() {
        let _ = stop_recorder(recorder).await;
        return Outcome::Cancelled;
    }

    eprintln!("[homer {session_id}] listening");
    publish_phase(app, session_id, "listening", None, None, None);

    let mut done: Option<DoneInfo> = None;
    let mut error: Option<String> = None;
    let mut closed_sent = false;
    let mut cancelled = false;

    while done.is_none() && error.is_none() {
        tokio::select! {
            biased;
            changed = stop_rx.changed() => {
                let _ = changed;
                if is_cancelled(app, session_id) {
                    cancelled = true;
                    break;
                }
                if !closed_sent {
                    if write
                        .send(Message::Text(close_message().into()))
                        .await
                        .is_err()
                    {
                        error = Some("Lost connection to Speechify before the text was ready.".to_string());
                    }
                    closed_sent = true;
                    publish_phase(app, session_id, "finishing", None, None, None);
                }
                break;
            }
            chunk = audio_rx.recv() => {
                match chunk {
                    Some(pcm) => {
                        let bytes: Vec<u8> = pcm.iter().flat_map(|sample| sample.to_le_bytes()).collect();
                        if write.send(Message::Binary(bytes.into())).await.is_err() {
                            error = Some("Lost connection to Speechify. Check your network and try again.".to_string());
                            break;
                        }
                    }
                    None => {
                        if !closed_sent {
                            let _ = write.send(Message::Text(close_message().into())).await;
                            closed_sent = true;
                            publish_phase(app, session_id, "finishing", None, None, None);
                        }
                        break;
                    }
                }
            }
            incoming = read.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(value) = serde_json::from_str::<Value>(&text) {
                            match value.get("type").and_then(Value::as_str) {
                                Some("dictation.partial") => {
                                    let partial = value.get("text").and_then(Value::as_str).unwrap_or("");
                                    let _ = app.emit("dictation-partial", json!({ "text": partial }));
                                }
                                Some("dictation.done") => {
                                    done = Some(parse_done(&value));
                                }
                                Some("dictation.error") => {
                                    error = Some(speechify_event_error(&value));
                                }
                                _ => {}
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        error = Some("Speechify closed the connection before the text was ready.".to_string());
                    }
                    Some(Err(_)) => {
                        error = Some("The connection to Speechify was interrupted. Check your network and try again.".to_string());
                    }
                    None => {
                        error = Some("Speechify closed the connection before the text was ready.".to_string());
                    }
                    _ => {}
                }
            }
        }
    }

    // Stop the microphone now. Any text the server already finished still counts.
    let mut failure_reason = stop_recorder(recorder).await;
    if failure_reason.is_none() {
        failure_reason = failure_slot
            .lock()
            .ok()
            .and_then(|guard| guard.clone());
    }

    // Escape cancels: keep no text and do not wait for the server.
    if cancelled || is_cancelled(app, session_id) {
        eprintln!("[homer {session_id}] cancelled by user");
        return Outcome::Cancelled;
    }

    if error.is_none() && done.is_none() && closed_sent {
        let finished = tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                match read.next().await {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(value) = serde_json::from_str::<Value>(&text) {
                            match value.get("type").and_then(Value::as_str) {
                                Some("dictation.partial") => {
                                    let partial = value.get("text").and_then(Value::as_str).unwrap_or("");
                                    let _ = app.emit("dictation-partial", json!({ "text": partial }));
                                }
                                Some("dictation.done") => return Ok(parse_done(&value)),
                                Some("dictation.error") => return Err(speechify_event_error(&value)),
                                _ => {}
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        return Err("Speechify closed the connection before the text was ready.".to_string());
                    }
                    Some(Err(_)) => {
                        return Err("The connection to Speechify was interrupted while finishing the text.".to_string());
                    }
                    _ => {}
                }
            }
        })
        .await;

        match finished {
            Ok(Ok(value)) => done = Some(value),
            Ok(Err(message)) => error = Some(message),
            Err(_) => {
                error = Some(
                    "Speechify did not return the text within 25 seconds. Check History before you try again."
                        .to_string(),
                )
            }
        }
    }

    if let Some(message) = error {
        return Outcome::Error(message);
    }

    let Some(done) = done else {
        return Outcome::Error(failure_reason.unwrap_or_else(|| {
            "The dictation ended before any text came back. Try again.".to_string()
        }));
    };

    let duration_ms = started_at.elapsed().as_millis() as u64;

    if done.text.trim().is_empty() {
        return Outcome::Done {
            text: done.text,
            audio_duration_ms: done.audio_duration_ms,
            duration_ms,
            inserted: false,
            message: Some("No speech was detected.".to_string()),
            app_name: context.app_name,
        };
    }

    // The text is ready. Hide the pill right away, before the paste runs.
    crate::pill::hide(app);

    let text_for_insert = done.text.clone();
    let insertion = tokio::task::spawn_blocking(move || accessibility::insert_text(&text_for_insert))
        .await
        .unwrap_or_else(|_| InsertOutcome {
            inserted: false,
            notice: Some("Could not insert the text. Open History to copy it.".to_string()),
        });

    Outcome::Done {
        text: done.text,
        audio_duration_ms: done.audio_duration_ms,
        duration_ms,
        inserted: insertion.inserted,
        message: insertion.notice,
        app_name: context.app_name,
    }
}

fn build_context(dictionary: &[String], mappings: &[Mapping], context: &CursorContext) -> Value {
    let mut payload = serde_json::Map::new();

    if let Some(before) = context
        .before_cursor
        .as_deref()
        .filter(|text| !text.is_empty())
    {
        payload.insert("before_cursor".to_string(), json!(before));
    }
    if let Some(after) = context
        .after_cursor
        .as_deref()
        .filter(|text| !text.is_empty())
    {
        payload.insert("after_cursor".to_string(), json!(after));
    }
    if let Some(app_name) = context
        .app_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        payload.insert("app_name".to_string(), json!(limit_chars(app_name, 200)));
    }
    if let Some(page_title) = context
        .page_title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
    {
        payload.insert(
            "page_title".to_string(),
            json!(limit_chars(page_title, 200)),
        );
    }
    if !dictionary.is_empty() {
        payload.insert("dictionary".to_string(), json!(dictionary));
    }
    if !mappings.is_empty() {
        payload.insert("mappings".to_string(), json!(mappings));
    }

    Value::Object(payload)
}

fn limit_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn close_message() -> String {
    json!({ "type": "input.close" }).to_string()
}

fn parse_done(value: &Value) -> DoneInfo {
    DoneInfo {
        text: value
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        audio_duration_ms: value
            .get("audio_duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    }
}

async fn open_remote(
    api_key: &str,
    style: &str,
    context: Value,
) -> Result<(WsSink, WsSource), String> {
    let url = format!(
        "{SPEECHIFY_WS_BASE}?input_format=pcm_16000&model=homer-1.0&formatting_style={style}"
    );
    let mut request = url
        .into_client_request()
        .map_err(|e| format!("Could not build the Speechify request: {e}"))?;
    let auth = HeaderValue::from_str(&format!("Bearer {api_key}"))
        .map_err(|_| "The API key has characters Speechify does not accept.".to_string())?;
    request.headers_mut().insert("Authorization", auth);

    let connected = tokio::time::timeout(Duration::from_secs(10), connect_async(request)).await;
    let (socket, _) = match connected {
        Ok(Ok(pair)) => pair,
        Ok(Err(error)) => return Err(connect_error(error)),
        Err(_) => {
            return Err(
                "Could not connect to Speechify within 10 seconds. Check your network and try again."
                    .to_string(),
            )
        }
    };
    let (mut write, mut read) = socket.split();

    if let Some(context) = context.as_object().filter(|map| !map.is_empty()) {
        let message = json!({ "type": "input.context", "context": context }).to_string();
        write
            .send(Message::Text(message.into()))
            .await
            .map_err(|e| format!("Could not send cursor context to Speechify: {e}"))?;
    }

    // The dictation is not open until dictation.started arrives.
    let started = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match read.next().await {
                Some(Ok(Message::Text(text))) => {
                    if let Ok(value) = serde_json::from_str::<Value>(&text) {
                        match value.get("type").and_then(Value::as_str) {
                            Some("dictation.started") => return Ok(()),
                            Some("dictation.error") => return Err(speechify_event_error(&value)),
                            _ => {}
                        }
                    }
                }
                Some(Ok(Message::Close(_))) | None => {
                    return Err("Speechify closed the connection during setup.".to_string());
                }
                Some(Err(_)) => {
                    return Err("The connection to Speechify failed during setup.".to_string());
                }
                _ => {}
            }
        }
    })
    .await;

    match started {
        Ok(Ok(())) => Ok((write, read)),
        Ok(Err(message)) => Err(message),
        Err(_) => Err("Speechify did not start the dictation within 10 seconds.".to_string()),
    }
}

fn connect_error(error: WsError) -> String {
    match error {
        WsError::Http(response) => {
            let status = response.status().as_u16();
            let body = response
                .body()
                .as_deref()
                .map(|bytes| String::from_utf8_lossy(bytes).to_string())
                .unwrap_or_default();
            let message = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|value| {
                    value
                        .pointer("/error/message")
                        .or_else(|| value.get("message"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .unwrap_or_else(|| body.chars().take(160).collect::<String>());
            http_error_message(status, &message)
        }
        other => format!("Could not connect to Speechify: {other}"),
    }
}

fn http_error_message(status: u16, message: &str) -> String {
    match status {
        401 => "Your Speechify API key was rejected. Check it in Setup \u{2192} API key & style.".to_string(),
        402 => "Speechify reports that this workspace has no remaining balance.".to_string(),
        403 => {
            if message.trim().is_empty() {
                "This Speechify workspace cannot use Dictation.".to_string()
            } else {
                format!("Speechify refused the dictation: {message}")
            }
        }
        429 => "Speechify is busy or rate limiting requests. Try again in a moment.".to_string(),
        _ => {
            if message.trim().is_empty() {
                format!("Speechify refused the connection (HTTP {status}).")
            } else {
                format!("Speechify refused the connection (HTTP {status}): {message}")
            }
        }
    }
}

fn speechify_event_error(value: &Value) -> String {
    let code = value
        .pointer("/error/code")
        .and_then(Value::as_str)
        .unwrap_or("");
    let message = value
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap_or("Unknown error");
    match code {
        "unauthorized" | "invalid_api_key" => {
            "Your Speechify API key was rejected. Check it in Setup \u{2192} API key & style."
                .to_string()
        }
        "payment_required" | "insufficient_balance" => {
            "Speechify reports that this workspace has no remaining balance.".to_string()
        }
        "forbidden" => format!("Speechify refused the dictation: {message}"),
        "rate_limited" | "concurrency_limit_reached" => {
            "Speechify is busy or rate limiting requests. Try again in a moment.".to_string()
        }
        "payload_too_large" => {
            "The text or settings were too large for Speechify. Trim the dictionary or mappings and try again."
                .to_string()
        }
        "service_unavailable" | "upstream_failure" | "internal_error" => {
            "Speechify had a server problem. Try again in a moment.".to_string()
        }
        "validation_failed" | "bad_request" => format!("Speechify rejected the request: {message}"),
        _ => format!("Speechify error: {message}"),
    }
}

fn mic_error(error: &handy_recorder::Error) -> String {
    match error.kind() {
        ErrorKind::PermissionDenied => {
            "Microphone access is denied. Allow it in Setup \u{2192} Permissions.".to_string()
        }
        ErrorKind::DeviceUnavailable => {
            "No microphone was found. Connect one and try again.".to_string()
        }
        ErrorKind::DeviceBusy => "The microphone is in use by another app.".to_string(),
        ErrorKind::OpenTimedOut => {
            "The microphone took too long to open. Close other audio apps and try again."
                .to_string()
        }
        ErrorKind::NoAudio => {
            "The microphone did not send audio. Check that it is not muted.".to_string()
        }
        ErrorKind::DeviceLost | ErrorKind::Stalled => {
            "The microphone stopped sending audio.".to_string()
        }
        _ => format!("Microphone error: {error}"),
    }
}

/// Returns the id of the built-in MacBook microphone, or None for the default.
fn built_in_microphone() -> Option<String> {
    let devices = handy_recorder::list_input_devices().ok()?;
    devices
        .into_iter()
        .find(|device| {
            let name = device.name.to_lowercase();
            (name.contains("macbook") && name.contains("microphone"))
                || (name.contains("built-in") && name.contains("microphone"))
        })
        .map(|device| device.id)
}

async fn stop_recorder(recorder: Recorder<CaptureSink>) -> Option<String> {
    tokio::task::spawn_blocking(move || match recorder.stop() {
        Ok(stopped) => match stopped.end_reason {
            EndReason::RecorderFailed(error) => Some(mic_error(&error)),
            _ => None,
        },
        Err(error) if error.kind() == ErrorKind::NotRecording => None,
        Err(error) => Some(format!("Microphone error: {error}")),
    })
    .await
    .unwrap_or_else(|_| Some("The microphone did not stop cleanly.".to_string()))
}
