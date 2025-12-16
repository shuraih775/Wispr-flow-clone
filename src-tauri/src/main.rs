#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod deepgram;
use futures_util::SinkExt;
use tauri::{AppHandle, Emitter, Result,Manager};



use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;

#[tauri::command]
async fn start_transcription(app: tauri::AppHandle) {
    let key = std::env::var("DEEPGRAM_API_KEY").unwrap();
    let ws = deepgram::connect_deepgram(key).await;

    let (mut write, mut read) = ws.split();

    let app_clone = app.clone();
    tokio::spawn(async move {
        while let Some(msg) = read.next().await {
            if let Ok(Message::Text(text)) = msg {
                if let Some(t) = deepgram::extract_transcript(&text) {
                    app_clone.emit("transcript", t).unwrap();

                }
            }
        }
    });

    audio::start_streaming(write).await;
}

fn main() {
    dotenvy::dotenv().ok();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![start_transcription])
        .run(tauri::generate_context!())
        .expect("error while running tauri app");
}
