use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use futures_util::SinkExt;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use futures_util::stream::SplitSink;
use tokio_tungstenite::WebSocketStream;

pub async fn start_streaming(
    mut ws_sink: SplitSink<
        WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
        Message
    >
) {
    let host = cpal::default_host();
    let device = host.default_input_device().expect("No mic");

    let config = cpal::StreamConfig {
        channels: 1,
        sample_rate: cpal::SampleRate(16000),
        buffer_size: cpal::BufferSize::Default,
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<i16>>();

    let stream = device.build_input_stream(
        &config,
        move |data: &[f32], _| {
            let pcm: Vec<i16> = data.iter()
                .map(|s| (s * i16::MAX as f32) as i16)
                .collect();
            let _ = tx.send(pcm);
        },
        move |err| eprintln!("audio err {:?}", err),
        None,
    ).unwrap();

    stream.play().unwrap();

    while let Some(pcm) = rx.recv().await {
        let bytes = bytemuck::cast_slice(&pcm);
        ws_sink.send(Message::Binary(bytes.to_vec())).await.unwrap();
    }
}
