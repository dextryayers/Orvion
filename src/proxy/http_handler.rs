use std::sync::Arc;

use http::Method;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;
use tracing::error;

use crate::event_bus::EventBus;
use crate::storage::Storage;
use crate::types::*;

use super::connect_handler;

pub async fn handle_connection(
    stream: TcpStream,
    storage: Arc<Storage>,
    event_bus: EventBus,
) -> anyhow::Result<()> {
    let storage_clone = storage.clone();
    let event_bus_clone = event_bus.clone();

    let svc = service_fn(move |req: hyper::Request<Incoming>| {
        let storage = storage_clone.clone();
        let event_bus = event_bus_clone.clone();

        async move {
            if req.method() == Method::CONNECT {
                connect_handler::handle_connect(req, storage, event_bus).await
            } else {
                handle_http(req, storage, event_bus).await
            }
        }
    });

    let io = TokioIo::new(stream);
    let conn = http1::Builder::new()
        .preserve_header_case(true)
        .title_case_headers(true)
        .serve_connection(io, svc);

    tokio::pin!(conn);
    if let Err(e) = conn.as_mut().await {
        error!("HTTP connection error: {}", e);
    }

    Ok(())
}

async fn handle_http(
    req: hyper::Request<Incoming>,
    storage: Arc<Storage>,
    event_bus: EventBus,
) -> anyhow::Result<hyper::Response<Full<Bytes>>> {
    let method = req.method().to_string();
    let path_and_query = req.uri().path_and_query().map(|p| p.as_str()).unwrap_or("/").to_string();
    let authority = req.uri().authority().map(|a| a.as_str()).unwrap_or("localhost").to_string();

    let parsed_url = url::Url::parse(&format!("http://{}{}", authority, path_and_query))?;

    let headers: Vec<(String, String)> = req.headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    let body_bytes = req.collect().await
        .map(|b| b.to_bytes().to_vec())
        .unwrap_or_default();

    let request_data = Arc::new(RequestData {
        method: method.clone(),
        url: parsed_url.clone(),
        http_version: "HTTP/1.1".to_string(),
        headers: headers.clone(),
        body: body_bytes.clone(),
        content_type: crate::utils::http::parse_content_type(&headers),
        content_length: Some(body_bytes.len()),
    });

    let host = parsed_url.host_str().unwrap_or("localhost");
    let port = parsed_url.port().unwrap_or(80);
    let target_addr = format!("{}:{}", host, port);

    let upstream = tokio::net::TcpStream::connect(&target_addr).await
        .map_err(|e| anyhow::anyhow!("Cannot connect to {}: {}", target_addr, e))?;

    let io = TokioIo::new(upstream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Full<Bytes>>(io).await?;
    tokio::spawn(conn);

    let mut forward_req = hyper::Request::builder()
        .method(method.as_str())
        .uri(path_and_query);

    for (k, v) in &headers {
        let k_lower = k.to_lowercase();
        if k_lower != "host" && k_lower != "connection" && k_lower != "proxy-connection" {
            if let (Ok(name), Ok(val)) = (
                http::HeaderName::from_bytes(k.as_bytes()),
                http::HeaderValue::from_str(v),
            ) {
                forward_req = forward_req.header(name, val);
            }
        }
    }

    let start = std::time::Instant::now();
    let forward_req = forward_req.body(Full::new(Bytes::from(body_bytes.clone())))?;

    let resp = sender.send_request(forward_req).await
        .map_err(|e| anyhow::anyhow!("Upstream request error: {}", e))?;

    let status = resp.status().as_u16();
    let resp_headers: Vec<(String, String)> = resp.headers()
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();

    let resp_body = resp.collect().await
        .map(|b| b.to_bytes())
        .unwrap_or_default();

    let timing = start.elapsed().as_millis() as u64;

    let response_data = Arc::new(ResponseData {
        status_code: status,
        http_version: "HTTP/1.1".to_string(),
        headers: resp_headers.clone(),
        body: resp_body.to_vec(),
        content_type: crate::utils::http::parse_content_type(&resp_headers),
        content_length: Some(resp_body.len()),
    });

    let entry = HttpEntry {
        id: 0,
        request: request_data,
        response: Some(response_data),
        websocket_messages: vec![],
        timestamp: chrono::Utc::now().timestamp_millis(),
        timing_ms: timing,
        source: RequestSource::Browser,
        tls_info: None,
        tags: vec![],
        notes: None,
        in_scope: true,
    };

    storage.history.push(entry.clone());
    event_bus.publish(Event::NewHttpEntry(entry));

    let mut builder = hyper::Response::builder().status(status);
    for (k, v) in &resp_headers {
        if let (Ok(name), Ok(val)) = (
            http::HeaderName::from_bytes(k.as_bytes()),
            http::HeaderValue::from_str(v),
        ) {
            builder = builder.header(name, val);
        }
    }

    Ok(builder.body(Full::new(resp_body))?)
}
