use std::sync::Arc;

use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;
use tracing::error;

use crate::event_bus::EventBus;
use crate::storage::Storage;

pub async fn handle_connect(
    req: hyper::Request<Incoming>,
    _storage: Arc<Storage>,
    _event_bus: EventBus,
) -> anyhow::Result<hyper::Response<Full<Bytes>>> {
    let authority = req.uri().authority().map(|a| a.as_str()).unwrap_or("").to_string();

    let upstream = TcpStream::connect(&authority).await
        .map_err(|e| anyhow::anyhow!("CONNECT to {} failed: {}", authority, e))?;

    let mut req = req;
    tokio::spawn(async move {
        match hyper::upgrade::on(&mut req).await {
            Ok(upgraded) => {
                let mut downstream = TokioIo::new(upgraded);
                let mut upstream = upstream;
                if let Err(e) = tokio::io::copy_bidirectional(&mut downstream, &mut upstream).await {
                    error!("Tunnel error: {}", e);
                }
            }
            Err(e) => {
                error!("Upgrade error: {}", e);
            }
        }
    });

    Ok(hyper::Response::builder()
        .status(200)
        .body(Full::new(Bytes::new()))?)
}
