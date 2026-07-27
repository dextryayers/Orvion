use std::sync::Arc;

use tokio::net::TcpStream;
use tokio_tungstenite::accept_async;
use url::Url;

use crate::event_bus::EventBus;
use crate::storage::Storage;

pub async fn handle_websocket_upgrade(
    client_stream: TcpStream,
    _target_url: Url,
    _storage: Arc<Storage>,
    _event_bus: EventBus,
) -> anyhow::Result<()> {
    let _client_ws = accept_async(client_stream).await
        .map_err(|e| anyhow::anyhow!("WebSocket accept error: {e}"))?;

    tracing::info!("WebSocket connection accepted (relay not yet implemented)");
    Ok(())
}
