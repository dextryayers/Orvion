use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use tokio::net::TcpListener;
use tracing::{error, info};

use crate::event_bus::EventBus;
use crate::storage::Storage;

use super::http_handler;

pub struct ProxyServer {
    pub port: u16,
    pub bind_addr: String,
    pub running: bool,
}

impl ProxyServer {
    pub fn new(port: u16, bind_addr: String) -> Self {
        Self {
            port,
            bind_addr,
            running: false,
        }
    }

    pub async fn start(
        &mut self,
        storage: Arc<Storage>,
        event_bus: EventBus,
    ) -> Result<()> {
        let addr: SocketAddr = format!("{}:{}", self.bind_addr, self.port).parse()?;
        let listener = TcpListener::bind(addr).await?;
        self.running = true;

        info!("Proxy listening on {}", addr);
        event_bus.publish(crate::types::Event::LogMessage(
            crate::types::LogLevel::Info,
            format!("Proxy listening on {}", addr),
        ));
        event_bus.publish(crate::types::Event::ProxyStatusChanged(true, self.port));

        loop {
            match listener.accept().await {
                Ok((stream, peer_addr)) => {
                    info!("New connection from {}", peer_addr);
                    let storage = storage.clone();
                    let event_bus = event_bus.clone();
                    tokio::spawn(async move {
                        if let Err(e) = http_handler::handle_connection(stream, storage, event_bus).await
                        {
                            error!("Connection {} error: {}", peer_addr, e);
                        }
                    });
                }
                Err(e) => {
                    error!("Accept error: {}", e);
                }
            }
        }
    }

    pub fn stop(&mut self) {
        self.running = false;
    }
}
