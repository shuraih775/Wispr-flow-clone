use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use serde_json::Value;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;

pub async fn connect_deepgram(
    api_key: String,
) -> tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>> {
    let url = "wss://api.deepgram.com/v1/listen?encoding=linear16&sample_rate=16000&channels=1";

    
    let mut request = url
        .into_client_request()
        .expect("Failed to parse Deepgram URL");

    let auth_value = format!("Token {}", api_key);
    request.headers_mut().insert(
        "Authorization",
        HeaderValue::from_str(&auth_value).expect("Invalid API key format"),
    );

    let (ws, _) = connect_async(request).await.expect("Failed to connect to Deepgram");

    ws
}

pub fn extract_transcript(msg: &str) -> Option<String> {
    let v: Value = serde_json::from_str(msg).ok()?;
    v["channel"]["alternatives"][0]["transcript"]
        .as_str()
        .map(|s| s.to_string())
}
