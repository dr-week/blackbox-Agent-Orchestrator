use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use tokio::time::{timeout, Duration};

/// Send a message over WebSocket and wait for a response
pub async fn send_and_receive(url: &str, payload: &str) -> Result<String, String> {
    // Connect with timeout
    let connection = timeout(Duration::from_secs(5), connect_async(url))
        .await
        .map_err(|_| "Connection timeout".to_string())?
        .map_err(|e| format!("Connection failed: {}", e))?;

    let (mut ws_stream, _) = connection;

    // Send the message
    ws_stream
        .send(Message::Text(payload.to_string()))
        .await
        .map_err(|e| format!("Send failed: {}", e))?;

    // Wait for response with timeout
    let response = timeout(Duration::from_secs(30), async {
        while let Some(msg) = ws_stream.next().await {
            match msg {
                Ok(Message::Text(text)) => return Ok(text),
                Ok(Message::Binary(bin)) => {
                    return Ok(String::from_utf8_lossy(&bin).to_string());
                }
                Ok(Message::Close(_)) => {
                    return Err("Connection closed by server".to_string());
                }
                Err(e) => {
                    return Err(format!("Receive error: {}", e));
                }
                _ => continue,
            }
        }
        Err("No response received".to_string())
    })
    .await
    .map_err(|_| "Response timeout".to_string())?;

    // Close the connection gracefully
    let _ = ws_stream.close(None).await;

    response
}

