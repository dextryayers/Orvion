# PRD: Orvion — Next-Generation Cybersecurity Analysis Platform

**Document Version**: 2.0.0  
**Status**: Living Document  
**Author**: Orvion Engineering  
**Target Audience**: Security Engineers, Penetration Testers, Bug Bounty Hunters, QA Engineers, DevOps

---

> **Motto**: *"Audit your target, not your tool."*

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [Strategic Vision](#2-strategic-vision)
3. [System Architecture](#3-system-architecture)
4. [Concurrency & Performance Model](#4-concurrency--performance-model)
5. [Protocol Stack Specifications](#5-protocol-stack-specifications)
6. [Proxy Engine Deep Dive](#6-proxy-engine-deep-dive)
7. [Scanner Engine Specifications](#7-scanner-engine-specifications)
8. [Fuzzer Engine](#8-fuzzer-engine)
9. [Repeater & Sequencer](#9-repeater--sequencer)
10. [Data Model & Persistence Layer](#10-data-model--persistence-layer)
11. [Plugin System Architecture](#11-plugin-system-architecture)
12. [AI Integration Framework](#12-ai-integration-framework)
13. [GUI Component Tree & Interaction Model](#13-gui-component-tree--interaction-model)
14. [UI Theme & Accessibility](#14-ui-theme--accessibility)
15. [Session & Project Management](#15-session--project-management)
16. [Collaboration & Multi-Instance](#16-collaboration--multi-instance)
17. [Build System & Distribution](#17-build-system--distribution)
18. [Testing & Quality Assurance](#18-testing--quality-assurance)
19. [Security Model](#19-security-model)
20. [Performance Budgets](#20-performance-budgets)
21. [Development Roadmap](#21-development-roadmap)
22. [Glossary](#22-glossary)
23. [Appendices](#23-appendices)

---

## 1. Executive Summary

Orvion is a **fully graphical, Rust-native** web application security testing suite. Unlike existing tools (Burp Suite, OWASP ZAP, Caido) that carry legacy dependencies (Java, Python, Electron), Orvion delivers:

| Metric | Orvion Target | Burp Suite Pro | OWASP ZAP | Caido |
|---|---|---|---|---|
| **Startup Time** | < 300ms | ~8-12s (JVM) | ~5-8s (Java) | ~2-3s (Electron) |
| **Idle Memory** | < 60 MB | ~400-800 MB | ~200-400 MB | ~150-250 MB |
| **Scan Throughput** | > 1,000 req/s | ~200 req/s | ~100 req/s | ~300 req/s |
| **Binary Size** | < 12 MB (stripped) | ~300 MB | ~150 MB | ~80 MB |
| **Language** | Rust (100%) | Java/Kotlin | Java | TypeScript/Electron |

### 1.1 Key Differentiators

- **100% Rust, 100% GUI**: No terminal, no CLI mode. The entire user experience is through a native GUI.
- **Parallelism by Default**: Every scanner, proxy, and analysis engine runs on separate async tasks with work-stealing schedulers.
- **WASM Plugin Ecosystem**: Extend without recompiling. Plugins are sandboxed, versioned, and hot-reloadable.
- **Offline-First AI**: Local LLM inference via `llama.cpp` bindings for contextual vulnerability analysis — no data leaves your machine.
- **Zero-Copy Proxy Pipeline**: Request/response bytes are parsed via zero-copy `hyper` buffers — no unnecessary allocations in the hot path.

---

## 2. Strategic Vision

### 2.1 Long-Term Goals

| Horizon | Goal |
|---|---|
| **6 months** | Replace Burp Suite Community for daily pentesting workflow (proxy, repeater, basic scanner) |
| **12 months** | Feature parity with Burp Suite Professional (advanced scanner, extensions, session handling) |
| **18 months** | Surpass Burp Suite — native WASM plugin ecosystem, AI-powered analysis, collaborative sessions |
| **24 months** | Industry-standard tool adopted by top 50 bug bounty programs worldwide |

### 2.2 Design Tenets

1. **Latency Hiding**: Every blocking operation (disk I/O, crypto, scan payload generation) is offloaded to a dedicated thread pool. The GUI never freezes.
2. **Graceful Degradation**: If WASM plugin panics → plugin is killed, not the host. If scanner crashes → single task is restarted. If proxy fails → connection is closed with error, listener stays up.
3. **Predictable Performance**: All allocations are bounded. History is a ring buffer. Scan queues have max depth. Memory is pre-allocated in pools.
4. **Observability by Default**: Every event (proxy request, scan finding, plugin load) is emitted to an internal event bus — visible in GUI logs, exportable as JSON, and hookable by plugins.

---

## 3. System Architecture

### 3.1 High-Level Component Diagram

```
┌────────────────────────────────────────────────────────────────────────────────────────────┐
│                                    APPLICATION PROCESS                                      │
│                                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────────────────────┐  │
│  │                           EVENT BUS (tokio::broadcast)                                │  │
│  │  ┌─────────┐ ┌──────────┐ ┌────────┐ ┌───────────┐ ┌──────────┐ ┌─────────────────┐ │  │
│  │  │ Proxy   │ │ Scanner  │ │ Fuzzer │ │ Repeater  │ │ Sequencer│ │ Plugin Manager  │ │  │
│  │  │ Events  │ │ Events   │ │ Events │ │ Events    │ │ Events   │ │ Events          │ │  │
│  │  └─────────┘ └──────────┘ └────────┘ └───────────┘ └──────────┘ └─────────────────┘ │  │
│  └──────────────────────────────────────────────────────────────────────────────────────┘  │
│                                     ▲                                                       │
│                                     │ subscribe                                              │
│  ┌──────────────────────────────────┴────────────────────────────────────────────────────┐  │
│  │                                   STATE MANAGER                                        │  │
│  │  ┌──────────────┐ ┌────────────────┐ ┌──────────────┐ ┌──────────────────────────┐   │  │
│  │  │ History Ring │ │  Alert Store   │ │ Site Map     │ │ Project/Session State    │   │  │
│  │  │ Buffer (50K) │ │ (BTreeMap<ID>) │ │ (Rc<Trie>)   │ │ (Persisted to SQLite)    │   │  │
│  │  └──────────────┘ └────────────────┘ └──────────────┘ └──────────────────────────┘   │  │
│  └──────────────────────────────────────────────────────────────────────────────────────┘  │
│                                     ▲                                                       │
│                                     │ read/write                                            │
│  ┌──────────────────────────────────┴────────────────────────────────────────────────────┐  │
│  │                            GUI LAYER (egui + eframe)                                   │  │
│  │  ┌──────────────────────────────────────────────────────────────────────────────────┐  │  │
│  │  │  Main Frame                                                          1400x900    │  │  │
│  │  │  ┌──────────────────────────────────────────────────────────────────────────┐   │  │  │
│  │  │  │ MenuBar: [File] [Edit] [View] [Proxy] [Scanner] [Project] [Ext] [Help]   │   │  │  │
│  │  │  ├──────────────────────────────────────────────────────────────────────────┤   │  │  │
│  │  │  │ Toolbar: [▶Start] [⏸Pause] [🌐Proxy] [🔎Scan] [📁Open] [💾Save] [⚙]  │   │  │  │
│  │  │  ├──────────────────────────────────────────────────────────────────────────┤   │  │  │
│  │  │  │                         DockArea (egui_dock)                             │   │  │  │
│  │  │  │  ┌───────┬───────────────────┬─────────────────────┬──────────────────┐  │   │  │  │
│  │  │  │  │Project│    Site Map       │  Request Editor     │   Inspector      │  │   │  │  │
│  │  │  │  ├───────┴───────────────────┴─────────────────────┴──────────────────┤  │   │  │  │
│  │  │  │  │                    Response Viewer                                 │  │   │  │  │
│  │  │  │  ├───────────────────────────────────────────────────────────────────┤  │   │  │  │
│  │  │  │  │                    HTTP History Table                              │  │   │  │  │
│  │  │  │  ├────────────────────────────────────────┬──────────────────────────┤  │   │  │  │
│  │  │  │  │        Active Tasks                    │        Alerts            │  │   │  │  │
│  │  │  │  └────────────────────────────────────────┴──────────────────────────┘  │   │  │  │
│  │  │  └──────────────────────────────────────────────────────────────────────────┘   │  │  │
│  │  └──────────────────────────────────────────────────────────────────────────────────┘  │  │
│  └──────────────────────────────────────────────────────────────────────────────────────┘  │
│                                                                                              │
│  ┌──────────────────────────────────────────────────────────────────────────────────────┐  │
│  │                              TOKIO ASYNC RUNTIME                                       │  │
│  │  ┌─────────────────────────┐  ┌────────────────────────┐  ┌────────────────────────┐  │  │
│  │  │  Proxy Acceptor (1 task)│  │  Proxy Conn Handler    │  │  Scanner Task Pool     │  │  │
│  │  │  Per-listener task      │  │  (N tasks, one/conn)   │  │  (rayon thread pool)   │  │  │
│  │  └─────────────────────────┘  └────────────────────────┘  └────────────────────────┘  │  │
│  │  ┌─────────────────────────┐  ┌────────────────────────┐  ┌────────────────────────┐  │  │
│  │  │  Passive Scanner        │  │  Active Scanner        │  │  Plugin Runtime        │  │  │
│  │  │  (channel-based)        │  │  (bounded queue/task)  │  │  (wasmtime per plugin)  │  │  │
│  │  └─────────────────────────┘  └────────────────────────┘  └────────────────────────┘  │  │
│  └──────────────────────────────────────────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

### 3.2 Threading & Concurrency Model

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│                                   PROCESS                                                 │
│                                                                                            │
│  ┌─────────────────┐    ┌──────────────────────┐    ┌────────────────────────────────┐   │
│  │   MAIN THREAD   │    │   TOKIO RUNTIME       │    │   RAYON THREAD POOL            │   │
│  │   (GUI/egui)    │    │   (multi-threaded)    │    │   (CPU-bound scanner work)     │   │
│  │                  │    │                       │    │                                │   │
│  │  - egui update() │    │  - Proxy I/O          │    │  - Payload generation          │   │
│  │  - Frame render  │    │  - HTTP client/server  │    │  - Regex matching             │   │
│  │  - Input events  │    │  - DNS resolution      │    │  - Response analysis          │   │
│  │  - State reads   │    │  - TLS handshake       │    │  - Diff computation           │   │
│  │                  │    │  - File I/O            │    │  - HTML parsing               │   │
│  └────────┬─────────┘    │  - Plugin IPC          │    │  - JSON/XML parsing           │   │
│           │              └───────────┬────────────┘    └────────────────────────────────┘   │
│           │                          │                                                       │
│           │  channel::Receiver       │  channel::Sender                                      │
│           │  (state updates)        │  (user actions,                                        │
│           │                          │   scan commands)                                      │
│           ▼                          ▼                                                       │
│  ┌────────────────────────────────────────────────────────────────────────────────────┐     │
│  │                       CHANNEL BRIDGE                                                │     │
│  │  ┌──────────────┐  ┌────────────────┐  ┌──────────────┐  ┌──────────────────────┐  │     │
│  │  │ Proxy→GUI    │  │ Scanner→GUI    │  │ GUI→Proxy    │  │ GUI→Scanner          │  │     │
│  │  │ (unbounded)  │  │ (unbounded)    │  │ (bounded 256)│  │ (bounded 1024)       │  │     │
│  │  └──────────────┘  └────────────────┘  └──────────────┘  └──────────────────────┘  │     │
│  └────────────────────────────────────────────────────────────────────────────────────┘     │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Key Design Decisions:**

| Decision | Rationale |
|---|---|
| **GUI on main thread** | egui requires single-threaded access. All mutation of GUI state happens in `eframe::App::ui()`. |
| **Tokio for I/O** | All network and file operations are async. Proxy, scanner, and persistence share the same runtime. |
| **Rayon for CPU work** | Scanning payloads, regex matching, HTML parsing — these are CPU-bound and benefit from work-stealing. |
| **Channels for IPC** | GUI never blocks on I/O. State updates flow from engines → GUI via `tokio::sync::mpsc`. |
| **No Arcs for shared state** | State is owned by either GUI or engine layer. Cross-layer communication is message-passing only. |

### 3.3 State Ownership & Message Flow

```
┌──────────┐      User Clicks "Start Scan"       ┌──────────┐
│   GUI    │ ──────────────────────────────────►  │ Scanner  │
│  (reads  │                                      │ (process │
│   state) │◄──────────────────────────────────── │  queue)  │
└──────────┘      on_scan_progress(percent)       └──────────┘
     │                                                   │
     │  on_new_alert(Alert)                               │  on_scan_complete(id)
     ▼                                                   ▼
┌──────────────────────────────────────────────────────────────────┐
│                      STATE MANAGER                               │
│  - AlertStore: DashMap<AlertId, Alert>                           │
│  - HistoryBuffer: Arc<RwLock<RingBuffer<HttpEntry>>>             │
│  - SiteMap: Arc<RwLock<Trie<Url, TreeNode>>>                     │
│  - TaskStore: DashMap<TaskId, TaskStatus>                        │
└──────────────────────────────────────────────────────────────────┘
```

---

## 4. Concurrency & Performance Model

### 4.1 Memory Pool Architecture

```
Pre-allocated Pools (creation time):
├── BufferPool: 10 MB chunk, for request/response bodies
│   └── Each chunk: 64 KB pages, reference-counted
├── HeaderPool: 100k entry HashMap pre-allocation
├── AlertPool: 10k slot BTreeMap pre-allocation
└── TaskPool: 256 slot, for active scanner tasks
```

### 4.2 Ring Buffer (History)

```rust
struct RingBuffer<T, const N: usize> {
    buffer: Box<[MaybeUninit<T>; N]>,
    head: AtomicUsize,
    tail: AtomicUsize,
    count: AtomicUsize,
}

// Lock-free single-producer multi-consumer
// Uses acquire/release ordering
// Write: head++ modulo N, overwrite oldest if full
// Read: snapshot tail..head, bounded by count
```

### 4.3 Zero-Copy Proxy Pipeline

```
TCP Stream (bytes)
    │
    ▼
hyper::Body (bytes::Bytes) ──zero-copy──► Request Object (Arc<[u8]>)
    │                                              │
    │                                              ▼
    │                                    GUI displays slice
    │                                              │
    ▼                                              ▼
Modified? ──no──► Forward original Bytes
    │
    ▼ yes
Modified request → serialize to new Bytes → forward
```

### 4.4 Bounded Queues

| Queue | Type | Capacity | Backpressure Behavior |
|---|---|---|---|
| Proxy→History | `mpsc::Sender` | 10,000 | Drop oldest on overflow (ring buffer semantics) |
| Passive Scanner In | `mpsc::Sender` | 5,000 | Block producer if full (backpressure to proxy) |
| Active Scanner In | `mpsc::Sender` | 1,000 | Block until task completes |
| GUI State Updates | `mpsc::UnboundedSender` | Unlimited | Consumer is main thread, processes per frame |
| Alert Dedup In | `mpsc::Sender` | 5,000 | Drop duplicate alerts silently |

---

## 5. Protocol Stack Specifications

### 5.1 Supported Protocols

| Protocol | Support Level | Implementation |
|---|---|---|
| HTTP/1.0 | Passive | hyper HTTP/1 parser |
| HTTP/1.1 | Full (proxy + client + server) | hyper `HttpConnector` + `TcpListener` |
| HTTP/2 (h2c) | Full | hyper HTTP/2 + `h2` crate |
| HTTP/2 (TLS) | Full | hyper + rustls ALPN |
| HTTP/3 | Future | quinn (QUIC) |
| WebSocket (ws) | Full Interception | tokio-tungstenite |
| WebSocket (wss) | Full Interception | tokio-tungstenite + rustls |
| TLS 1.2 | Full | rustls |
| TLS 1.3 | Full | rustls |
| SOCKS5 | Future | tokio-socks |
| DNS (TCP/UDP) | Resolution | trust-dns-proto |

### 5.2 TLS MITM Architecture

```
┌──────────┐         ┌─────────────────┐         ┌──────────┐
│  Browser │────────►│  Orvion Proxy   │────────►│  Target  │
│          │  TLS    │  127.0.0.1:8080  │  TLS    │  Server  │
└──────────┘         └─────────────────┘         └──────────┘
                           │
                           │ Generate on-the-fly cert
                           │ signed by Orvion Root CA
                           ▼
                    ┌──────────────┐
                    │ Orvion Root  │
                    │ CA (RSA-4096)│
                    │ Password     │
                    │ protected    │
                    └──────────────┘
```

**Certificate Generation**: On first run, generate a 4096-bit RSA root CA. Store encrypted with machine-derived key. For each unique hostname, generate a 2048-bit RSA leaf cert signed by the root CA. Cache leaf certs in `~/.orvion/ca/certs/` with 24h TTL.

**Key Protection (Phase 2)**: Root CA private key is encrypted with AES-256-GCM. The encryption key is derived from:
1. Machine ID (`/etc/machine-id` or equivalent)
2. User-provided passphrase (optional, recommended for teams)
3. OS keychain integration (macOS Keychain, Windows CNG, Linux secret-tool)

### 5.3 Connection Lifecycle

```
Browser                 Orvion Proxy               Target Server
  │                         │                           │
  │── CONNECT example.com:443 ──► │                      │
  │                         │── TCP to example.com:443 ──►│
  │                         │◄── TCP Established ────────│
  │                         │── TLS ClientHello ─────────►│
  │                         │◄── TLS ServerHello + Cert ─│
  │                         │── TLS Finished ────────────►│
  │◄── 200 Connection Established ─│                      │
  │                         │                              │
  │══ TLS Tunnel (encrypted) ════════►                     │
  │                         │                              │
  │─ ClientHello (to example.com) ─►│                      │
  │                         │ Decrypt with generated cert  │
  │                         │ Forward decrypted request    │
  │                         │ ── HTTP Request ────────────►│
  │                         │◄── HTTP Response ───────────│
  │                         │ Encrypt response with cert   │
  │◄─ Encrypted Response ───│                              │
```

---

## 6. Proxy Engine Deep Dive

### 6.1 Component Architecture

```
ProxyEngine
├── Acceptor: TcpListener → tokio task per connection
├── ConnectionHandler (per connection)
│   ├── Http11Handler
│   │   ├── parse_request()    → hyper::Request
│   │   ├── intercept_hook()   → GUI edit window
│   │   ├── forward_request()  → hyper client to target
│   │   ├── intercept_response() → GUI edit window
│   │   ├── log_to_history()    → StateManager
│   │   ├── passive_scan()      → PassiveScanner channel
│   │   └── send_response()    → to client
│   ├── Http2Handler (same flow, different transport)
│   └── WebSocketHandler
│       ├── tunnel_raw()       → bidirectional byte relay
│       ├── parse_frame()      → tungstenite::Frame
│       ├── intercept_frame()  → GUI WS viewer
│       └── modify_or_forward()
├── TlsInterceptor
│   ├── generate_cert(hostname) → (cert_der, key_der)
│   ├── cache_lookup(hostname)  → Option<(Cert, Key)>
│   └── root_ca_installer()    → auto-detect OS
├── RequestBreakpointManager
│   ├── condition_list: Vec<BreakpointCondition>
│   ├── eval(Request) → Option<BreakpointMatch>
│   └── pause_and_edit(request_id) → oneshot channel
└── MatchReplaceEngine
    ├── rules: Vec<MatchReplaceRule>
    ├── apply_request(Request) → Request
    └── apply_response(Response) → Response
```

### 6.2 Proxy Configuration

```toml
[proxy]
listen_address = "127.0.0.1:8080"
listener_backlog = 1024
max_connections = 500
connection_timeout_seconds = 300
request_buffer_size = 65536      # 64 KB
response_buffer_size = 524288     # 512 KB

[proxy.tls]
enabled = true
dynamic_cert_generation = true
root_ca_path = "~/.orvion/ca/root.pem"
root_key_path = "~/.orvion/ca/root.key"
cert_cache_ttl_hours = 24

[proxy.intercept]
intercept_requests = false        # Toggle on startup
intercept_responses = false
intercept_websocket = false

[proxy.breakpoints]
# URL patterns for automatic breakpoints
url_patterns = [
    "*/login*",
    "*/api/auth*",
    "*/admin*",
    "*.php?*",
]
```

### 6.3 Breakpoint State Machine

```
                        ┌──────────────────────────────────────────────┐
                        │                                              │
                        ▼                                              │
┌──────────┐    matches pattern    ┌──────────┐    user edits    ┌─────────┐
│  Idle    │──────────────────────►│ Paused   │─────────────────►│Pending  │
│ (forward)│                      │ (waiting)│                  │ Forward │
│          │◄──────────────────────│          │◄─────────────────│         │
└──────────┘    resume (continue)  └──────────┘    user clicks    └─────────┘
                                                    "Drop/Abort"
                                                         │
                                                         ▼
                                                    ┌──────────┐
                                                    │ Dropped  │
                                                    │ (abort   │
                                                    │  request)│
                                                    └──────────┘
```

---

## 7. Scanner Engine Specifications

### 7.1 Architecture

```
ScannerEngine
├── Orchestrator
│   ├── scan_queue: BoundedQueue<ScanTask>
│   ├── active_tasks: DashMap<TaskId, ScanTask>
│   ├── dispatch(ScanTask) → spawn rayon/tokio task
│   └── gather_results() → AlertStore
│
├── PassiveScanner (always-on)
│   ├── input_channel: mpsc::Receiver<HttpEntry>
│   ├── checks: Vec<Box<dyn PassiveCheck>>
│   │   ├── SecurityHeadersCheck
│   │   ├── CookieFlagsCheck
│   │   ├── InformationDisclosureCheck
│   │   ├── CorsMisconfigCheck
│   │   ├── JwtAnalysisCheck
│   │   ├── CommentsLeakCheck (HTML/JS comments)
│   │   ├── CacheableHttpsCheck
│   │   ├── ContentTypeSniffCheck
│   │   ├── ServerBannerCheck
│   │   ├── DirectoryListingCheck
│   │   └── WellKnownSecurityCheck
│   └── emit(Alert) → AlertStore
│
├── ActiveScanner
│   ├── task_queue: BoundedQueue<ActiveScanTask>
│   ├── workers: rayon::ThreadPool (configurable, default: num_cpus)
│   ├── scan_modules: Vec<Box<dyn ActiveModule>>
│   │   ├── SqlInjectionModule
│   │   ├── XssModule
│   │   ├── CommandInjectionModule
│   │   ├── LfiModule
│   │   ├── SstiModule (P1)
│   │   ├── SsrfModule (P1)
│   │   ├── OpenRedirectModule
│   │   ├── NoSqlInjectionModule (P2)
│   │   └── GraphQlModule (P2)
│   └── config: ActiveScanConfig
│
└── AlertDeduplicator
    ├── bloom_filter: BloomFilter<u64>  (hash of (alert_type, endpoint))
    ├── positive_cache: LruCache<u64, Alert>
    └── dedup_window: Duration (default: 1 hour)
```

### 7.2 Passive Scanner — Complete Check Matrix

| Check ID | Name | Detection Logic | False Positive Rate | CWE |
|---|---|---|---|---|
| `P001` | Missing Content-Security-Policy | Response header `Content-Security-Policy` absent | Very Low | CWE-693 |
| `P002` | Missing Strict-Transport-Security | Response header `Strict-Transport-Security` absent on HTTPS | Very Low | CWE-319 |
| `P003` | Missing X-Frame-Options | Header absent or set to `ALLOWALL` | Very Low | CWE-1021 |
| `P004` | Missing X-Content-Type-Options | Header `X-Content-Type-Options: nosniff` absent | Very Low | CWE-693 |
| `P005` | Missing Referrer-Policy | Header absent | Very Low | CWE-200 |
| `P006` | Missing Permissions-Policy | Header absent | Very Low | CWE-693 |
| `P007` | Cookie Without HttpOnly Flag | `Set-Cookie` without `HttpOnly` attribute | Very Low | CWE-1004 |
| `P008` | Cookie Without Secure Flag | `Set-Cookie` without `Secure` on HTTPS | Very Low | CWE-614 |
| `P009` | Cookie Without SameSite | `Set-Cookie` without `SameSite` attribute | Low | CWE-1275 |
| `P010` | Weak Cookie Expiration | Cookie expires > 1 year from now | Low | CWE-613 |
| `P011` | Server Header Disclosure | `Server` header exposes version info | Very Low | CWE-200 |
| `P012` | X-Powered-By Disclosure | `X-Powered-By` header present | Very Low | CWE-200 |
| `P013` | Stack Trace Exposure | Response body matches `(at .*\.php:\d+)|(at .*\.py:\d+)|(\.java:\d+)|(#[a-z]+\.[a-z]+\(\w+\.\w+:\d+\))` | Low-Medium | CWE-209 |
| `P014` | Directory Listing | Body contains `Index of /`, `<title>Index of`, `Parent Directory</a>` | Low | CWE-548 |
| `P015` | Sensitive Comment in HTML/JS | Pattern: `<!-- (TODO|FIXME|HACK|BUG|SECURITY|PASSWORD|API_KEY|SECRET|TOKEN).*-->` | Medium | CWE-615 |
| `P016` | Mixed Content | HTTPS page loads HTTP resource (via CSP report or observed request) | Very Low | CWE-319 |
| `P017` | Cacheable HTTPS Response | Response with sensitive data has `Cache-Control: public` or no `Cache-Control` | Low | CWE-524 |
| `P018` | CORS Wildcard Origin | `Access-Control-Allow-Origin: *` with credentials | Low | CWE-942 |
| `P019` | CORS Reflected Origin | `Access-Control-Allow-Origin` reflects `Origin` header without validation | Low | CWE-942 |
| `P020` | JWT Algorithm Confusion | JWT `alg` header is `none` or asymmetric when symmetric expected | Medium | CWE-347 |
| `P021` | JWT Weak Signature | JWT signature is `[Base64("")]` or uses short key (< 256 bits) | Medium | CWE-347 |
| `P022` | Email Disclosure in Body | Regex `[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}` in non-HTML context | Medium | CWE-200 |
| `P023` | Internal IP Disclosure | Response contains `10\.|172\.(1[6-9]|2[0-9]|3[01])|192\.168\.|127\.|0\.` | Low | CWE-200 |
| `P024` | Open Graph Metadata | Check for missing `og:title`, `og:description`, `og:image` | Informational | - |
| `P025` | Missing `/.well-known/` Resources | Absent `security.txt`, `/.well-known/assetlinks.json` | Informational | - |
| `P026` | Content-Type Sniffing | Response without `X-Content-Type-Options: nosniff` and non-standard content type | Low | CWE-693 |

### 7.3 Active Scanner — Module Specification

#### SQL Injection Module

```
Detection Techniques:
├── Error-Based
│   ├── Payload: ' OR 1=1 --
│   ├── Detection: SQL error in response body (regex)
│   │   ├── MySQL: "You have an error in your SQL syntax"
│   │   ├── PostgreSQL: "ERROR:  syntax error at or near"
│   │   ├── MSSQL: "Unclosed quotation mark"
│   │   ├── Oracle: "ORA-01756: quoted string"
│   │   └── SQLite: "SQL logic error"
│   └── Confidence: Firm
│
├── Boolean-Based
│   ├── Payload pairs: ' AND 1=1 -- vs ' AND 1=2 --
│   ├── Detection: Significant difference in response length/code
│   │   └── threshold: |len(payload_true) - len(payload_false)| > response_size * 0.05
│   └── Confidence: Tentative (needs manual confirmation)
│
├── Time-Based
│   ├── Payload: ' OR IF(1=1, SLEEP(3), 0) --
│   ├── Detection: Response time > baseline + 2*σ + 2000ms
│   └── Confidence: Firm
│
├── UNION-Based
│   ├── Payload: ' UNION SELECT NULL,NULL,... --
│   ├── Detection: Column count mismatch → try N columns
│   └── Confidence: Certain (if controlled data appears in output)
│
└── Out-of-Band (P2)
    ├── Payload: ' OR EXEC xp_cmdshell('nslookup oob.orvion.local') --
    ├── Detection: DNS callback via embedded DNS server
    └── Confidence: Certain
```

#### XSS Module

```
Detection Techniques:
├── Reflected XSS
│   ├── Payload: <script>alert(1)</script>
│   ├── URL-encoded variants
│   ├── Context-aware escape breaking
│   │   ├── HTML context: <tag>payload</tag>
│   │   ├── Attribute context: "payload"
│   │   ├── JavaScript context: 'payload'
│   │   └── CSS context: payload
│   ├── Polyglot payloads
│   └── Detection: Payload reflected unmodified or partially decoded
│
├── Stored XSS (via Repeater/Automation)
│   ├── Phase 1: Submit payload to input field
│   ├── Phase 2: Re-fetch page containing stored input
│   ├── Detection: Same as reflected
│   └── Requires: Session handling, form auto-fill
│
└── DOM-Based XSS (P2)
    ├── Static analysis of JS for DOM sink usage
    │   ├── Sinks: innerHTML, document.write, eval, setTimeout(string)
    ├── Instrumented browser (headless Chromium via chromiumoxide)
    └── Requires: Heavy dependency, optional feature
```

### 7.4 Scan Configuration Schema

```toml
[scanner.passive]
enabled = true
checks = ["*"]  # or ["P001", "P002", ...] for selective
exclude_paths = ["*/logout", "*.css", "*.js", "*.png", "*.ico"]

[scanner.active]
max_concurrent_requests_per_host = 10
max_total_requests = 5000
request_delay_ms = 0      # Add delay to avoid WAF detection
timeout_seconds = 15
follow_redirects = true
max_redirect_depth = 5

[scanner.active.modules.sqli]
enabled = true
techniques = ["error", "boolean", "time", "union"]
time_based_sleep = 3       # seconds

[scanner.active.modules.xss]
enabled = true
context_aware = true

[scanner.active.modules.cmdi]
enabled = true
payloads = [";id", "|id", "`id`", "$(id)"]

[scanner.active.modules.lfi]
enabled = true
depth = 5
os = "linux"               # or "windows"
```

### 7.5 Evasion & WAF Bypass (P2)

```
Techniques:
├── Payload Encoding
│   ├── URL encoding (double, triple)
│   ├── Unicode normalization
│   ├── Case variation
│   └── Comment insertion (SQL: /**/, XSS: <!-->)
├── Request Mutation
│   ├── Header order randomization
│   ├── Case randomization of method/headers
│   ├── Parameter pollution (HPP)
│   └── Chunked transfer encoding
├── Timing
│   ├── Random jitter between requests
│   ├── Slow loris-style rate (1 req/5s)
│   └── Burst then pause patterns
└── Fingerprinting
    ├── WAF detection (response signature)
    │   └── Known WAFs: Cloudflare, Akamai, ModSecurity, F5, AWS WAF
    ├── Adaptive payload selection per WAF type
    └── Fallback: baseline + simple payloads if WAF detected
```

---

## 8. Fuzzer Engine

### 8.1 Architecture

```
FuzzerEngine
├── InputGenerator
│   ├── wordlist_loader: loads from file/embedded
│   ├── mutation_fuzzer: bit flips, byte flips, arithmetic
│   ├── grammar_fuzzer: context-free grammar for structured inputs
│   └── ai_fuzzer: LLM-generated payloads (P2)
│
├── PlacementStrategies
│   ├── query_param(name, value)
│   ├── post_param(name, value)
│   ├── json_field(path, value)
│   ├── xml_element(path, value)
│   ├── header(name, value)
│   ├── cookie(name, value)
│   ├── path_segment(index, value)
│   └── multipart_field(name, value)
│
├── ResponseAnalyzer
│   ├── length_analysis: detect variance
│   ├── status_code_analysis: 200 vs 500
│   ├── timing_analysis: detect time-based injection
│   ├── content_similarity: Levenshtein distance to baseline
│   └── anomaly_detection: outlier detection in response features
│
└── OutputSink
    ├── alert_on_interesting(resp) → Alert
    ├── log_to_history(resp) → History
    └── highlight_in_gui(resp) → UI highlight
```

### 8.2 Fuzzing Strategies

| Strategy | Description | Use Case |
|---|---|---|
| **Dictionary** | Custom wordlist per context | Directory busting, parameter discovery |
| **Mutation** | Bit/byte-level mutation of valid input | Protocol fuzzing, file upload |
| **Grammar** | Context-free grammar production | JSON/XML/GraphQL injection |
| **Generational** | Build payload from spec | API fuzzing from OpenAPI spec |
| **AI-Augmented** | LLM generates semantically valid variants | Business logic fuzzing (P2) |
| **Radamsa-style** | Random structural mutations | General purpose |

---

## 9. Repeater & Sequencer

### 9.1 Repeater

```
RepeaterEngine
├── session_storage: Vec<RepeaterTab>
│   └── RepeaterTab
│       ├── request: Request (editable)
│       ├── response_history: Vec<Response>
│       ├── send_count: u64
│       └── follow_redirect: bool
├── send(Request) → Response
│   ├── normal: hyper client send
│   ├── with_tls: rustls client send
│   └── through_proxy: send via upstream proxy
└── keyboard_shortcuts:
    ├── Ctrl+Enter → Send
    ├── Ctrl+R → Send (no redirect)
    └── Ctrl+Shift+R → Send with random user-agent
```

### 9.2 Sequencer (Token Analysis)

```
SequencerEngine
├── TokenExtractor
│   ├── header_token: regex from response header
│   ├── body_token: regex from response body
│   ├── cookie_token: parse Set-Cookie
│   └── json_token: JSONPath query
│
├── TokenCollector
│   └── sample_size: configurable (default: 10,000 tokens)
│   └── parallel_fetch: 8 concurrent requests
│
├── AnalysisEngine
│   ├── CharacterFrequencyAnalysis
│   │   └── chi-square test against uniform distribution
│   ├── BitAnalysis
│   │   ├── runs test (p-value)
│   │   ├── approximate entropy
│   │   └── FIPS 140-2 statistical tests
│   ├── TimeCorrelation
│   │   └── check if token depends on timestamp (epoch extraction)
│   └── AutoCorrelation
│       └── lag-1 to lag-N autocorrelation
│
└── ReportGenerator
    ├── effective_entropy (bits)
    ├── predicted_next_token (if predictable)
    ├── CVE mapping for known weak PRNG
    └── recommendation: "Use cryptographic random generator"
```

---

## 10. Data Model & Persistence Layer

### 10.1 Complete Data Model

```rust
// ============================================================
// Core HTTP Types
// ============================================================

#[derive(Clone)]
pub struct HttpEntry {
    pub id: EntryId,
    pub request: Arc<RequestData>,
    pub response: Option<Arc<ResponseData>>,
    pub websocket_messages: Vec<Arc<WebSocketMessage>>,
    pub timestamp: Timestamp,
    pub timing: TimingInfo,
    pub source: RequestSource,
    pub tls_info: Option<TlsInfo>,
    pub tags: HashSet<String>,
    pub notes: Option<String>,
    pub highlight_color: Option<Rgba>,
    pub in_scope: bool,
}

#[derive(Clone)]
pub struct RequestData {
    pub method: HttpMethod,
    pub url: Url,
    pub http_version: HttpVersion,
    pub headers: HeaderMap,
    pub body: Bytes,              // zero-copy from hyper
    pub raw_bytes: Arc<[u8]>,     // original wire format
    pub content_type: Option<Mime>,
    pub content_length: Option<usize>,
}

#[derive(Clone)]
pub struct ResponseData {
    pub status_code: u16,
    pub http_version: HttpVersion,
    pub headers: HeaderMap,
    pub body: Bytes,
    pub raw_bytes: Arc<[u8]>,
    pub content_type: Option<Mime>,
    pub content_length: Option<usize>,
}

// ============================================================
// Alert System
// ============================================================

#[derive(Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: AlertId,
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub cwe_id: Option<CweId>,
    pub wasc_id: Option<WascId>,
    pub endpoint: Url,
    pub parameter: Option<String>,
    pub payload: Option<String>,
    pub request_id: EntryId,
    pub response_id: Option<EntryId>,
    pub timestamp: Timestamp,
    pub status: AlertStatus,
    pub remediation: Option<String>,
    pub references: Vec<String>,
    pub plugin_id: Option<String>,
    pub tags: HashSet<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Severity {
    Informational = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

impl Severity {
    pub fn color(&self) -> Rgba {
        match self {
            Self::Informational => Rgba::BLUE,
            Self::Low => Rgba::YELLOW,
            Self::Medium => Rgba::ORANGE,
            Self::High => Rgba::RED,
            Self::Critical => Rgba::from_rgba_premultiplied(1.0, 0.0, 0.0, 1.0),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Confidence {
    Certain = 3,       // Confirmed by multiple techniques
    Firm = 2,          // Strong indicators
    Tentative = 1,     // Possible, needs manual review
}

#[derive(Clone, Serialize, Deserialize)]
pub enum AlertStatus {
    Open,
    InProgress,
    Confirmed,
    FalsePositive,
    Accepted,
    Closed,
}

// ============================================================
// Site Map
// ============================================================

#[derive(Clone)]
pub struct SiteMapNode {
    pub url: Url,
    pub method: HttpMethod,
    pub status_code: Option<u16>,
    pub content_type: Option<Mime>,
    pub parameters: Vec<String>,
    pub children: Vec<SiteMapNodeId>,
    pub entries: Vec<EntryId>,         // history entries referencing this node
    pub alert_count: usize,
    pub in_scope: bool,
    pub last_seen: Timestamp,
}

// ============================================================
// Project
// ============================================================

#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub scope: ScopeDefinition,
    pub tags: Vec<String>,
    pub session_tokens: Vec<SessionToken>,
    pub proxy_config: ProxyConfig,
    pub scanner_config: ScannerConfig,
    pub ui_layout: Option<serde_json::Value>,     // dock state serialization
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ScopeDefinition {
    pub include_patterns: Vec<String>,  // glob patterns
    pub exclude_patterns: Vec<String>,
    pub include_paths: Vec<String>,
    pub exclude_paths: Vec<String>,
    pub max_depth: usize,               // for site map crawling
}

// ============================================================
// Storage Layer
// ============================================================

pub trait StorageBackend: Send + Sync {
    fn store_entry(&self, entry: HttpEntry) -> Result<()>;
    fn get_entry(&self, id: EntryId) -> Option<HttpEntry>;
    fn query_entries(&self, filter: &EntryFilter) -> Vec<HttpEntry>;

    fn store_alert(&self, alert: Alert) -> Result<()>;
    fn get_alert(&self, id: AlertId) -> Option<Alert>;
    fn query_alerts(&self, filter: &AlertFilter) -> Vec<Alert>;
    fn update_alert_status(&self, id: AlertId, status: AlertStatus) -> Result<()>;

    fn store_project(&self, project: &Project) -> Result<()>;
    fn load_project(&self, name: &str) -> Option<Project>;
    fn list_projects(&self) -> Vec<String>;

    fn store_sitemap(&self, root: &SiteMapNode) -> Result<()>;
    fn load_sitemap(&self) -> Option<SiteMapNode>;
}
```

### 10.2 SQLite Schema

```sql
-- Core Tables

CREATE TABLE history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    request     BLOB NOT NULL,           -- bincode-encoded RequestData
    response    BLOB,                     -- bincode-encoded ResponseData
    ws_messages BLOB,                     -- bincode-encoded Vec<WebSocketMessage>
    timestamp   INTEGER NOT NULL,         -- unix millis
    timing_ms   INTEGER NOT NULL,
    source      INTEGER NOT NULL,         -- enum: 0=Browser,1=Repeater,2=Scanner,3=Fuzzer
    tls_info    BLOB,
    tags        TEXT,                      -- comma-separated
    notes       TEXT,
    in_scope    INTEGER DEFAULT 0,
    highlight   INTEGER                   -- nullable color packed as u32
);

CREATE INDEX idx_history_timestamp ON history(timestamp DESC);
CREATE INDEX idx_history_source ON history(source);
CREATE INDEX idx_history_in_scope ON history(in_scope);

-- Full-text search
CREATE VIRTUAL TABLE history_fts USING fts5(
    request_data, response_data, tags, notes,
    content='history', content_rowid='id'
);

CREATE TABLE alerts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    title           TEXT NOT NULL,
    description     TEXT NOT NULL,
    severity        INTEGER NOT NULL,      -- 0=Info..4=Critical
    confidence      INTEGER NOT NULL,      -- 1=Tentative..3=Certain
    cwe_id          INTEGER,
    wasc_id         INTEGER,
    endpoint        TEXT NOT NULL,
    parameter       TEXT,
    payload         TEXT,
    request_id      INTEGER REFERENCES history(id),
    response_id     INTEGER REFERENCES history(id),
    timestamp       INTEGER NOT NULL,
    status          INTEGER DEFAULT 0,     -- 0=Open..5=Closed
    remediation     TEXT,
    references      TEXT,                   -- JSON array of URLs
    plugin_id       TEXT,
    tags            TEXT
);

CREATE INDEX idx_alerts_severity ON alerts(severity);
CREATE INDEX idx_alerts_status ON alerts(status);
CREATE INDEX idx_alerts_endpoint ON alerts(endpoint);

CREATE TABLE projects (
    name            TEXT PRIMARY KEY,
    version         INTEGER DEFAULT 1,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL,
    scope           BLOB,                   -- bincode-encoded ScopeDefinition
    tags            TEXT,
    proxy_config    BLOB,
    scanner_config  BLOB,
    ui_layout       BLOB,
    sitemap_root    BLOB
);

CREATE TABLE meta (
    key   TEXT PRIMARY KEY,
    value BLOB NOT NULL
);

-- Example: ORVION_DB_VERSION = 1
-- Example: CA_CERT_HASH = "sha256:..."
```

### 10.3 Persistence Strategy

| Data | Memory | Disk | Sync Strategy |
|---|---|---|---|
| Recent history (last 10K) | Ring buffer | SQLite | Batch write every 1s or every 100 entries |
| Full history | N/A | SQLite | On-demand query |
| Alerts | DashMap | SQLite | Immediate write (no loss tolerance) |
| Site Map | RwLock<Trie> | SQLite + JSON | Incremental save every 5s |
| Projects | N/A | SQLite + JSON | On save/close |
| Config | Struct | TOML | On settings change |
| Plugin state | HashMap | JSON | On plugin load/unload |

---

## 11. Plugin System Architecture

### 11.1 Design

```
Plugin (WASM module)
├── Exports (required)
│   ├── plugin_info() -> PluginInfo
│   │   ├── name, version, author, description
│   │   ├── api_version: u32 (must match host API)
│   │   └── permissions: Vec<Permission>
│   ├── on_load(state: &mut PluginState) -> Result<()>
│   └── on_unload(state: &mut PluginState)
│
├── Exports (optional per hook point)
│   ├── on_request(ctx: RequestCtx) -> Action
│   ├── on_response(ctx: ResponseCtx) -> Action
│   ├── on_scan(ctx: ScanCtx) -> Vec<Alert>
│   ├── on_alert(ctx: AlertCtx) -> Option<Alert>
│   └── on_ui(ctx: UiCtx) -> Vec<UiComponent>
│
└── Imports (host functions)
    ├── log(level: LogLevel, msg: &str)
    ├── http_request(req: Request) -> Response
    ├── storage_get(key: &str) -> Option<Vec<u8>>
    ├── storage_set(key: &str, value: &[u8])
    ├── emit_alert(alert: Alert)
    └── crypto_random(len: u32) -> Vec<u8>
```

### 11.2 WASM Runtime Configuration

```toml
[plugins]
directory = "~/.orvion/plugins/"
max_memory_per_plugin = 67108864        # 64 MB
max_instructions_per_call = 1000000     # 1M instructions
execution_timeout_ms = 5000
auto_reload = true                      # watch filesystem for changes

[plugins.permissions]
# Permissions a plugin can request
allow_network = false                   # can make outbound HTTP
allow_storage = true                    # can read/write plugin storage
allow_crypto = true                     # can use crypto_random
allow_filesystem = false                # can read arbitrary files
```

### 11.3 Plugin Categories

| Category | Hooks | Example |
|---|---|---|
| **Scanner** | `on_scan` | SQLi detector, custom header checker |
| **Parser** | `on_response` | Protobuf parser, custom format viewer |
| **Encoder/Decoder** | `on_ui` | Base58, JWT custom decoder |
| **Notifier** | `on_alert` | Slack webhook, JIRA integration |
| **Report Generator** | `on_ui` | HTML report, PDF generator |
| **UI Extension** | `on_ui` | Custom tab, custom tree renderer |

---

## 12. AI Integration Framework

### 12.1 Architecture

```
┌──────────────────────────────────────────────────────────────────┐
│                       AI Integration Layer                        │
│                                                                   │
│  ┌──────────────┐  ┌──────────────────┐  ┌──────────────────┐   │
│  │ LLM Backend  │  │ Prompt Manager   │  │ Context Builder  │   │
│  │ Abstraction  │  │ (template store) │  │ (request, resp,  │   │
│  ├──────────────┤  ├──────────────────┤  │  alerts, history) │   │
│  │ • llama.cpp  │  │ • passive_scan() │  └──────────────────┘   │
│  │   (local)    │  │ • analyze_auth() │                          │
│  │ • OpenAI API │  │ • generate_poc() │                          │
│  │   (remote)   │  │ • summarize()    │                          │
│  └──────────────┘  └──────────────────┘                          │
└──────────────────────────────────────────────────────────────────┘
```

### 12.2 Prompt Templates

```
=== PASSIVE_ANALYSIS ===
System: You are a cybersecurity expert analyzing HTTP traffic.
Focus on: authentication logic, authorization bypass, business logic flaws,
information disclosure, and cryptographic weaknesses.

Context:
- URL: {url}
- Method: {method}
- Request Headers: {req_headers}
- Request Body: {req_body}
- Response Status: {status}
- Response Headers: {resp_headers}
- Response Body (first 4KB): {resp_body_truncated}

Task: Identify potential security issues. For each finding, provide:
1. Title (short, descriptive)
2. Severity (Low/Medium/High/Critical)
3. Description (2-3 sentences)
4. CWE ID (if applicable)

=== REPORTS_SUMMARY ===
System: Generate an executive summary from the following security scan findings.

Context:
- Target: {target_url}
- Scan Duration: {duration}
- Total Requests: {total_requests}
- Alerts by Severity: {severity_counts}
- Top 10 Most Critical Alerts: {top_alerts}

Output Format: Executive summary in markdown suitable for non-technical stakeholders.
```

### 12.3 Local Model Requirements

| Model | Min RAM | Quality | Recommendation |
|---|---|---|---|
| Llama 3.2 1B (Q4) | 1 GB | Basic | Default for passive analysis |
| Llama 3.2 3B (Q4) | 2.5 GB | Good | Recommended |
| Llama 3.1 8B (Q4) | 6 GB | Excellent | For complex analysis |
| Qwen2.5 7B (Q4) | 5 GB | Excellent | Alternative |
| Phi-3.5-mini | 2 GB | Good | Lightweight alternative |

---

## 13. GUI Component Tree & Interaction Model

### 13.1 Full Component Tree

```
OrvionApp
├── MenuBar
│   ├── File: [New Project, Open Project, Save Project, Save As..., Import History, Export History, Exit]
│   ├── Edit: [Undo, Redo, Cut, Copy, Paste, Find, Replace, Preferences]
│   ├── View: [Toggle Toolbar, Toggle Status Bar, Toggle Full Screen, Zoom In/Out, Reset Layout]
│   ├── Proxy: [Start/Stop, Listen Port..., TLS Options..., Intercept On/Off, Match & Replace..., Options...]
│   ├── Scanner: [Active Scan..., Passive Scan Config..., Exclude from Scan..., Scan Policy Manager...]
│   ├── Project: [Scope Manager, Session Tokens, Tags, Notes, Export Project]
│   ├── Extensions: [Plugin Manager, WASM Console, Marketplace (future)]
│   └── Help: [About, Documentation, Check for Updates, Bug Report]
│
├── Toolbar
│   ├── ProxyGroup: [▶ Start, ⏸ Pause, 🌐 Proxy toggle, Port indicator]
│   ├── ScanGroup: [🔎 Scan active target, ⚡ Tasks view toggle]
│   ├── FileGroup: [📁 Open project, 💾 Save project]
│   ├── ViewGroup: [📊 Dashboard toggle, 📄 Export]
│   └── ConfigGroup: [🤖 AI toggle, Plugins toggle, ⚙ Settings]
│
├── DockArea (egui_dock)
│   ├── Tab: "Projects" → ProjectsPanel
│   │   ├── TreeView: project files, sessions, notes
│   │   ├── ScopeWidget: scope status, in/out of scope count
│   │   └── TagFilter: clickable tag pills
│   │
│   ├── Tab: "Site Map" → SiteMapPanel
│   │   ├── TreeView: hierarchical URL tree
│   │   ├── SearchBar: filter nodes by URL/param
│   │   ├── ContextMenu: [Send to Repeater, Send to Scanner, Delete, Mark as Out of Scope]
│   │   └── BadgeOverlay: alert count per node
│   │
│   ├── Tab: "Request Editor" → RequestPanel
│   │   ├── TabBar: multiple request tabs (Request #1, #2, ...)
│   │   ├── MethodDropdown: GET/POST/PUT/DELETE/PATCH/OPTIONS/HEAD
│   │   ├── UrlBar: editable URL with param table toggle
│   │   ├── HeaderEditor: table row (key, value, enabled checkbox)
│   │   ├── BodyEditor: raw text with language auto-detection
│   │   ├── ParamsTable: query/post params in table form
│   │   └── ActionButtons: [Send, Send with Repeater, Cancel, Drop]
│   │
│   ├── Tab: "Inspector" → InspectorPanel
│   │   ├── OverviewSection: URL, Status, Size, Time, TLS
│   │   ├── CookiesSection: table of cookies with flags
│   │   ├── HeadersSection: categorized header display
│   │   ├── ParamsSection: extracted params summary
│   │   └── NotesSection: inline notes per request
│   │
│   ├── Tab: "Response Viewer" → ResponsePanel
│   │   ├── TabBar: [Headers, Body, Raw, Hex, JSON, XML, Cookies, Params, Timeline, Diff, Notes, Decoder, JWT, Preview]
│   │   ├── ContentArea: depends on active tab
│   │   │   ├── Headers: key-value table with color coding
│   │   │   ├── Body: syntax-highlighted (language auto-detect)
│   │   │   ├── Raw: hex dump with ASCII sidebar
│   │   │   ├── Hex: traditional hex viewer (offset | hex | ascii)
│   │   │   ├── JSON: tree view with collapsible nodes
│   │   │   ├── XML: tree view
│   │   │   ├── Cookies: parsed cookie table
│   │   │   ├── Timeline: waterfall chart of request phases
│   │   │   ├── Diff: side-by-side diff with previous response
│   │   │   ├── Decoder: inline decode (URL, Base64, JWT)
│   │   │   └── Preview: rendered HTML/Image if applicable
│   │   └── SearchBar: find in response
│   │
│   ├── Tab: "HTTP History" → HistoryPanel
│   │   ├── TableView: sortable, filterable, virtual-scrolled
│   │   │   ├── Columns: [ID, Method, Status, Proto, URL, Time, Size, Source, Tags]
│   │   │   ├── Color coding: status code coloring
│   │   │   └── Inline expand: click to expand request/response without navigating
│   │   ├── FilterBar: [URL regex, Method, Status range, Source, Tags, Date range]
│   │   ├── SearchBar: full-text search in request/response
│   │   ├── BulkActions: [Delete, Mark in Scope, Export Selected, Send to Scanner]
│   │   └── ContextMenu: [Send to Repeater, Send to Sequencer, Copy as cURL, Copy as Python-requests]
│   │
│   ├── Tab: "Active Tasks" → TasksPanel
│   │   ├── TaskTable: [Module, Progress bar, Requests, Duration, Status]
│   │   ├── LiveProgress: animated progress bars
│   │   ├── ModuleDetails: expand task to see sub-tasks
│   │   └── Controls: [Cancel Task, Pause, Resume, Clear Completed]
│   │
│   └── Tab: "Alerts" → AlertsPanel
│       ├── AlertTable: sortable, filterable
│       │   ├── Columns: [Severity icon, Title, Endpoint, CWE, Confidence, Status, Timestamp]
│       │   ├── Severity color bar on left edge
│       │   └── Expandable: click to see full description + remediation
│       ├── FilterBar: [Severity, Status, CWE, Plugin, Endpoint regex, Date range]
│       ├── BulkActions: [Mark as False Positive, Export, Delete]
│       └── AlertDetail panel (right side or modal)
│           ├── Full Description
│           ├── Request/Response context
│           ├── Remediation steps
│           ├── References (links to OWASP, CWE, CVE)
│           └── Notes section
│
├── BottomDock (status area)
│   ├── OutputTabBar: [OUTPUT, CONSOLE, LOGS, EVENTS, TERMINAL, DOWNLOADS, AI ASSISTANT, PLUGINS]
│   ├── ContentArea: depends on active tab
│   └── StatusBar
│       ├── Left: [Ready / Busy / Scanning indicator]
│       ├── Center: [Proxy status, Tasks count, Alerts count]
│       └── Right: [● Connected, Event count]
```

### 13.2 Interaction Model

```
User Action                      System Response                                User Perception
────────────────────────────────────────────────────────────────────────────────────────────────
Click "Proxy ▶ Start"           - Bind TcpListener on 127.0.0.1:8080           Button animates, status "Running"
                                 - Spawn Acceptor task
                                 - Enable intercept hooks

User sends request in browser   - Proxy captures request                         Request appears in History
→ proxy intercepts               - Evaluate breakpoint conditions                (if intercept: Request Editor
                                 - If breakpoint: pause, show in editor          shows with "Paused" badge)
                                 - Else forward to server                        Response appears in History
                                 - Capture response                              Passive scanner update
                                 - Passive scan response                          Alert count updates
                                 - Log to history
                                 - Update Site Map
                                 - Emit events

User creates alert note         - Alert.notes updated                           Note persists in DB
                                 - Site Map badge updated

User double-clicks history row  - Request/Response shown in split panels        Editor shows request data
                                                                                 Viewer shows response data
                                                                                 Inspector updates
```

### 13.3 Virtual Scrolling (History Table)

```
Problem: 50,000+ history entries in a table would freeze a naive renderer.

Solution: Custom egui widget with virtual scrolling.

┌──────────────────────────────────────┐
│ Header: [ID] [Method] [Status] [URL] │  ← Fixed header
├──────────────────────────────────────┤
│ visible_rows = ceil(ui_height / row_height) + 1
│ start_index = scroll_offset / row_height
│
│ for i in 0..visible_rows:
│     idx = start_index + i
│     if idx >= data.len(): break
│     row_rect = Rect(x, y + i * row_height, x + width, y + (i+1) * row_height)
│     if ui.clip_rect().intersects(row_rect):
│         render_row(data[idx], row_rect)
│
└──────────────────────────────────────┘
│ ▲ Scroll bar (egui-native)
▼
```

### 13.4 Dark Theme Specification

```rust
pub fn orvion_theme() -> egui::Theme {
    egui::Theme {
        name: "Orvion Dark".into(),
        rounding: 4.0.into(),
        spacing: egui::style::Spacing {
            item_spacing: [8.0, 4.0].into(),
            button_padding: [8.0, 4.0].into(),
            indent: 16.0,
            ..Default::default()
        },
        visuals: egui::style::Visuals {
            dark_mode: true,
            override_text_color: Some(egui::Color32::from_rgb(0xCC, 0xCC, 0xCC)),
            widgets: egui::style::Widgets {
                noninteractive: egui::style::WidgetVisuals {
                    bg_fill: egui::Color32::from_rgb(0x1E, 0x1E, 0x1E),
                    weak_bg_fill: egui::Color32::from_rgb(0x25, 0x25, 0x25),
                    bg_stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(0x3C, 0x3C, 0x3C)),
                    rounding: 4.0.into(),
                    fg_stroke: egui::Stroke::new(1.0, egui::Color32::from_rgb(0xCC, 0xCC, 0xCC)),
                    ..Default::default()
                },
                inactive: egui::style::WidgetVisuals {
                    bg_fill: egui::Color32::from_rgb(0x2D, 0x2D, 0x2D),
                    ..Default::default()
                },
                hovered: egui::style::WidgetVisuals {
                    bg_fill: egui::Color32::from_rgb(0x3C, 0x3C, 0x3C),
                    ..Default::default()
                },
                active: egui::style::WidgetVisuals {
                    bg_fill: egui::Color32::from_rgb(0x0E, 0x63, 0x94),
                    ..Default::default()
                },
                open: egui::style::WidgetVisuals {
                    bg_fill: egui::Color32::from_rgb(0x0E, 0x63, 0x94),
                    ..Default::default()
                },
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
```

---

## 14. UI Theme & Accessibility

### 14.1 Color Palette

| Token | Role | Light | Dark |
|---|---|---|---|
| `bg-primary` | Main background | `#F5F5F5` | `#1E1E1E` |
| `bg-secondary` | Panel backgrounds | `#FFFFFF` | `#252525` |
| `bg-tertiary` | Input fields, table rows | `#F0F0F0` | `#2D2D2D` |
| `bg-hover` | Hover state | `#E8E8E8` | `#3C3C3C` |
| `bg-active` | Active/selected | `#D0D0D0` | `#505050` |
| `border-default` | Default borders | `#D0D0D0` | `#3C3C3C` |
| `text-primary` | Primary text | `#1A1A1A` | `#CCCCCC` |
| `text-secondary` | Secondary/muted | `#666666` | `#888888` |
| `text-link` | Links | `#0066CC` | `#3794FF` |
| `accent-primary` | Brand/actions | `#0066CC` | `#0E6394` |
| `accent-danger` | Destructive | `#CC3300` | `#F14C4C` |
| `accent-success` | Success | `#00884A` | `#1BAB63` |
| `accent-warning` | Warning | `#CC8800` | `#CC8800` |
| `severity-critical` | Critical alert | `#990000` | `#E51400` |
| `severity-high` | High alert | `#CC3300` | `#F14C4C` |
| `severity-medium` | Medium alert | `#CC6600` | `#FF8C00` |
| `severity-low` | Low alert | `#CC9900` | `#FFD700` |
| `severity-info` | Info alert | `#006699` | `#3794FF` |
| `method-get` | GET label | `#006699` | `#3794FF` |
| `method-post` | POST label | `#00884A` | `#1BAB63` |
| `method-put` | PUT label | `#CC8800` | `#FF8C00` |
| `method-delete` | DELETE label | `#CC3300` | `#F14C4C` |
| `status-2xx` | 2xx response | `#00884A` | `#1BAB63` |
| `status-3xx` | 3xx response | `#CC8800` | `#FF8C00` |
| `status-4xx` | 4xx response | `#CC3300` | `#F14C4C` |
| `status-5xx` | 5xx response | `#990000` | `#E51400` |
| `highlight-yellow` | User highlight | `#FFF3CD` | `#664500` |
| `highlight-green` | User highlight | `#D4EDDA` | `#1B4D36` |
| `highlight-blue` | User highlight | `#CCE5FF` | `#1E3A5F` |
| `highlight-red` | User highlight | `#F8D7DA` | `#5F1E1E` |

### 14.2 Typography

| Element | Size | Weight | Family |
|---|---|---|---|
| Window title | 13px | Bold | System UI |
| Menu items | 12px | Normal | System UI |
| Panel headers | 13px | Bold | System UI |
| Table content | 12px | Normal | Monospace |
| Request/Response body | 12px | Normal | JetBrains Mono / Fira Code |
| Hex dump | 12px | Normal | JetBrains Mono |
| Status bar | 11px | Normal | System UI |
| Labels | 12px | Normal | System UI |
| Button text | 12px | Medium | System UI |
| Alert title | 13px | Bold | System UI |
| Alert description | 12px | Normal | System UI |

### 14.3 Accessibility (Phase 2)

- Minimum contrast ratio 4.5:1 for all text
- Keyboard navigation (Tab, arrows, Enter, Space)
- Screen reader support via `accesskit` (built into egui)
- Custom font size scaling (100%–200%)
- Color blind mode (patterns + icons in addition to color)
- Reduced motion option
- Tooltip on all icon buttons

---

## 15. Session & Project Management

### 15.1 Session Token Configuration

```rust
pub struct SessionToken {
    pub name: String,
    pub token_type: TokenType,    // Cookie | Header | Param
    pub value_source: TokenValueSource,
    pub scope: TokenScope,
    pub auto_extract: bool,
    pub extract_pattern: Option<String>,
}

pub enum TokenType {
    Cookie(String),              // cookie name
    Header(String),              // header name
    QueryParam(String),
    PostParam(String),
    JsonPath(String),
}

pub enum TokenValueSource {
    AutoExtract,                  // extracted from first response
    Manual(String),              // user-provided value
    Script(String),              // WASM plugin generates token
}

pub enum TokenScope {
    AllRequests,
    Domain(String),
    PathPattern(String),
}
```

### 15.2 Session Management Flow

```
User configures session token:
  1. Send login request
  2. Response contains session cookie
  3. User right-click → "Add as Session Token"
  4. Orvion auto-extracts cookie name/value

During scanning:
  1. Scanner constructs request
  2. SessionManager applies token if URL matches scope
  3. Auto-refresh: if 401/403 received, re-authenticate
  4. Re-authentication: replay login request from history
  5. Update token, re-send original request
```

### 15.3 Project File Structure

```
~/.orvion/
├── config.toml                           # Global configuration
├── projects/
│   ├── my-target/
│   │   ├── project.toml                  # Project metadata, scope, config
│   │   ├── history.db                    # SQLite database
│   │   ├── sitemap.json                  # Site map serialization
│   │   └── sessions/
│   │       ├── session-001.json          # Extracted session tokens
│   │       └── session-002.json
│   └── another-target/
│       └── ...
├── ca/
│   ├── root.pem                          # Root CA certificate
│   ├── root.key                          # Encrypted private key
│   └── certs/
│       ├── example.com.pem               # Generated leaf certificates
│       └── api.example.com.pem
├── plugins/
│   ├── scanners/
│   │   └── my-custom-scanner.wasm
│   └── reports/
│       └── html-reporter.wasm
├── wordlists/
│   ├── common.txt                        # Directory bruteforce wordlist
│   ├── passwords.txt                     # Common passwords
│   └── api-endpoints.txt                 # Common API paths
└── logs/
    ├── orvion.log                        # Application logs
    └── proxy.log                         # Proxy-specific logs
```

---

## 16. Collaboration & Multi-Instance (Phase 3)

### 16.1 Architecture

```
┌──────────┐          WebSocket / gRPC          ┌──────────┐
│ Orvion   │◄══════════════════════════════════►│ Orvion   │
│ Instance │      Shared Project State          │ Instance │
│ (Team A) │                                    │ (Team B) │
└──────────┘                                    └──────────┘
     │                                                │
     ▼                                                ▼
┌──────────────────────────────────────────────────────────┐
│                    Collaboration Server                    │
│  (Self-hosted or Orvion Cloud)                            │
│  ┌────────────────────────────────────────────────────┐  │
│  │  Event Log (append-only)                           │  │
│  │  ┌────────────────────┐  ┌────────────────────┐   │  │
│  │  │ Team A: added alert│  │ Team B: commented  │   │  │
│  │  │ "SQLi on /login"   │  │ "False positive,   │   │  │
│  │  │                    │  │  input is numeric"  │   │  │
│  │  └────────────────────┘  └────────────────────┘   │  │
│  │  Conflict Resolution: Last-write-wins + manual    │  │
│  └────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────┘
```

### 16.2 Synced Primitives

| Primitive | Sync Strategy |
|---|---|
| Alerts | Eventual consistency with conflict markers |
| Project Scope | Strong consistency (lock per edit) |
| Session Tokens | Strong consistency |
| HTTP History | Not synced (each instance has full capture) |
| Notes/Comments | Append-only log, merged on read |
| Task Status | Last-write-wins |

---

## 17. Build System & Distribution

### 17.1 Build Configuration

```toml
# Cargo.toml (production)

[profile.release]
opt-level = 3                    # Full optimization
lto = "fat"                      # Cross-crate LTO
codegen-units = 1                # Max optimization
strip = "symbols"                # Remove debug symbols
panic = "abort"                  # Smaller binary, no unwind tables

[features]
default = ["full"]
full = ["proxy", "scanner", "ai", "ws"]
proxy = []
scanner = []
ai = ["llama-cpp-bindings"]     # Optional: offline AI
ws = ["tokio-tungstenite"]
minimal = []                     # No scanner, no AI, just proxy
```

### 17.2 CI/CD Pipeline

```
Source → cargo check → cargo test → clippy → 
  ├── Linux x86_64 release build → .tar.gz
  ├── macOS arm64 release build → .dmg (via cargo-bundle)
  └── Windows x86_64 release build → .msi (via cargo-wix)

Post-build:
  ├── cargo-audit (dependency vuln scan)
  ├── cargo-deny (license compliance)
  ├── cargo-pgo (profile-guided optimization pass)
  └── notary signing (macOS, Windows)
```

### 17.3 Distribution Channels

| Channel | Version | Update Frequency |
|---|---|---|
| GitHub Releases | Stable | Monthly |
| Nightly builds | Dev | Daily |
| Homebrew (macOS) | Stable | On release |
| Winget (Windows) | Stable | On release |
| APT repo (Linux) | Stable | On release |
| Docker image | Stable | On release |

---

## 18. Testing & Quality Assurance

### 18.1 Test Strategy

| Level | Scope | Tool | CI |
|---|---|---|---|
| **Unit** | Core types, alert dedup, ring buffer, config parsing | `cargo test` | Always |
| **Integration** | Proxy → history, scanner → alert pipeline | `cargo test --test integration` | Always |
| **Smoke** | Full proxy capture + passive scan on test server | Custom harness | Per commit |
| **GUI** | Panel rendering, layout stability | `egui` screenshot test | Per release |
| **Fuzz** | Request parser, config parser, WASM host | `cargo-fuzz` | Nightly |
| **Performance** | Throughput, memory, latency | `criterion` benchmarks | Per PR |
| **Security** | Dependency audit, SAST | `cargo-audit`, `cargo-deny` | Always |

### 18.2 Benchmark Suite

```rust
#[bench]
fn proxy_throughput(b: &mut Bencher) {
    // Start proxy on random port
    // Send N requests concurrently
    // Measure: requests/second, p50/p99 latency
}

#[bench]
fn passive_scan_latency(b: &mut Bencher) {
    // Inject 1000 history entries
    // Measure: time to process all through passive scanner
}

#[bench]
fn history_ring_buffer(b: &mut Bencher) {
    // Fill 50K entry ring buffer
    // Measure: insert time, lookup time, iteration time
}

#[bench]
fn sql_injection_detection(b: &mut Bencher) {
    // 1000 requests with known SQLi/benign labels
    // Measure: throughput, precision, recall
}
```

### 18.3 Test Targets (for integration/smoke)

| Target | Purpose |
|---|---|
| `httpbin.org` | Basic HTTP echo, status codes, redirects |
| `juice-shop.herokuapp.com` | OWASP Juice Shop (vulnerable app) |
| `dvwa.localhost` | Damn Vulnerable Web App (local Docker) |
| `crapi.localhost` | crAPI (vulnerable API) |
| Custom `test-server.rs` | MITM-specific edge cases |

---

## 19. Security Model

### 19.1 Threat Model

| Threat | Risk | Mitigation |
|---|---|---|
| Root CA key theft | Critical | Encrypted at rest with OS keychain + user passphrase |
| Malicious plugin | High | WASM sandbox (no FS/network by default), instruction limit |
| Proxy bypass (non-target traffic) | Medium | Warnings for out-of-scope traffic, clear scope UI |
| Crash during scan | Medium | Graceful task restart, state persistence |
| SQLite injection (via stored data) | Low | Prepared statements only, no raw SQL construction |
| Memory disclosure (via swap/core dump) | Low | `mlock()` for CA keys, zero-on-drop for sensitive data |

### 19.2 Secure Coding Guidelines

1. **No `unsafe` in business logic** — all `unsafe` must be reviewed by 2+ maintainers, documented with SAFETY comments, and limited to:
   - FFI to system libraries
   - Performance-critical hot loops (proven via benchmark)
2. **Zero sensitive data on heap after use** — implement `Zeroize` for keys, tokens, passwords
3. **Constant-time comparisons** for cryptographic operations
4. **All network I/O via `tokio`** — blocking I/O on async runtime must be wrapped in `spawn_blocking`
5. **Input validation at every boundary** — WASM plugins, config files, project import, proxy upstream

### 19.3 Responsible Disclosure

All findings from Orvion scanning belong to the user. Orvion does not:
- Phone home
- Send analytics
- Upload scan data
- Track usage

The only outbound connections are:
1. Proxy target (as configured by user)
2. Update check (opt-in, on start)
3. Plugin marketplace (opt-in, Phase 3)

---

## 20. Performance Budgets

### 20.1 Startup Budget

```
╔══════════════════════════════╤══════════╗
║ Operation                    │ Budget   ║
╠══════════════════════════════╪══════════╣
║ CLI parsing + config load    │ 10 ms    ║
║ Logging initialization       │ 5 ms     ║
║ SQLite schema migration      │ 20 ms    ║
║ egui/eframe initialization   │ 50 ms    ║
║ Window creation              │ 30 ms    ║
║ Theme application            │ 5 ms     ║
║ Dock state restore           │ 10 ms    ║
║ Event bus creation           │ 1 ms     ║
║ Plugin discovery (scan dir)  │ 20 ms    ║
║ Proxy listener bind          │ 2 ms     ║
║ First frame render           │ 16 ms    ║
╠══════════════════════════════╪══════════╣
║ TOTAL (cold start → ready)   │ < 170 ms ║
╚══════════════════════════════╧══════════╝

Note: These budgets are for the minimal profile (no scanner). Scanning features
are lazily initialized on first use.
```

### 20.2 Runtime Budgets

| Operation | Latency Budget | Throughput Target |
|---|---|---|
| Proxy: intercept + log + passive scan | < 5 ms overhead per request | > 10,000 req/s |
| Passive scan: single check | < 500 µs per entry | > 50,000 entries/s |
| Active scan: single payload round-trip | N/A (network-bound) | > 500 req/s per host |
| Alert dedup | < 50 µs per alert | > 100,000 alerts/s |
| History insert + index | < 10 µs per entry | > 100,000 entries/s |
| GUI frame time (idle) | < 16 ms (60 FPS) | N/A |
| GUI frame time (max load) | < 33 ms (30 FPS) | N/A |
| Site map: insert node | < 1 µs | N/A |
| JWT decode + validation | < 100 µs per token | N/A |
| JSON tree parse (100 KB) | < 1 ms | N/A |

### 20.3 Memory Budgets

| Component | Idle | Active Scanning |
|---|---|---|
| GUI (egui state, textures) | 15 MB | 20 MB |
| History ring buffer (50K entries) | 25 MB | 25 MB |
| Alert store (10K alerts) | 5 MB | 10 MB |
| Site map (10K nodes) | 3 MB | 5 MB |
| Scanner: payload cache | 0 MB | 15 MB |
| Scanner: analysis buffer | 0 MB | 10 MB |
| Proxy: connection buffers | 2 MB | 50 MB |
| WASM plugins (4 plugins) | 0 MB | 20 MB |
| AI model (loaded on demand) | 0 MB | 1-6 GB* |
| Misc (config, logs, etc) | 5 MB | 10 MB |
| **TOTAL** | **~55 MB** | **~165 MB** |

*AI model memory is optional and listed separately.

---

## 21. Development Roadmap

### Phase 1: Foundation (Weeks 1-6)

**Goal**: Working proxy + GUI that can intercept, display, and log HTTP traffic.

| Week | Deliverable |
|---|---|
| 1 | Project structure, egui dock layout, theme, menu/toolbar |
| 2 | Proxy core: HTTP/1.1 listener + CONNECT tunnel |
| 3 | TLS MITM: dynamic CA + cert generation |
| 4 | Request/Response capture → history table + ring buffer |
| 5 | Site Map tree, scope management |
| 6 | Project save/load, basic settings, integration test pass |

**Definition of Done**:
- [ ] User opens Orvion → sees GUI in < 300ms
- [ ] User configures browser proxy → traffic appears in History
- [ ] HTTPS traffic is intercepted (user installs CA)
- [ ] History persists across restart
- [ ] Site Map shows hierarchical URL tree
- [ ] User can save/reload project

### Phase 2: Scanner Core (Weeks 7-14)

| Week | Deliverable |
|---|---|
| 7-8 | Passive scanner engine + first 10 checks |
| 9 | Alert system (store, dedup, display in GUI) |
| 10 | Active scanner framework (scan queue, task dispatch) |
| 11 | SQL injection module (error + boolean + time) |
| 12 | XSS module (reflected + context-aware) |
| 13 | Command injection + LFI modules |
| 14 | Active Tasks dashboard, scan policy configuration |

**Definition of Done**:
- [ ] Passive scanner catches OWASP Top 10 misconfigurations
- [ ] Active scanner finds real SQLi in juice-shop
- [ ] Alerts are deduplicated, categorized, filterable
- [ ] User can configure scan policy via GUI
- [ ] Scan progress visible in real-time

### Phase 3: Advanced Features (Weeks 15-22)

| Week | Deliverable |
|---|---|
| 15 | Repeater panel (send, resend, modify) |
| 16 | Decoder (URL, Base64, Hex, JWT, HTML entities) |
| 17 | HTTP/2 full support (h2c + ALPN) |
| 18 | WebSocket interception |
| 19 | Sequencer (token analysis) |
| 20 | Response viewer: JSON tree, Hex viewer, Diff |
| 21 | Request editor: syntax highlighting, param table |
| 22 | Fuzzer engine (dictionary + mutation based) |

### Phase 4: Polish & Scale (Weeks 23+)

| Month | Deliverable |
|---|---|
| Month 6 | WASM plugin system (scan + UI extensions) |
| Month 7 | macOS + Windows builds, CI/CD pipeline |
| Month 8 | AI integration (passive + report generation) |
| Month 9 | Advanced scanners (SSTI, SSRF, GraphQL, NoSQLi) |
| Month 10 | Collaboration / shared projects |
| Month 11 | Performance optimization pass |
| Month 12 | Professional reporting (HTML, PDF, SARIF) |

---

## 22. Glossary

| Term | Definition |
|---|---|
| **Active Scan** | Sending malicious payloads to detect vulnerabilities |
| **ALPN** | Application-Layer Protocol Negotiation (TLS extension) |
| **Breakpoint** | Conditional pause in proxy flow for manual editing |
| **BTreeMap** | Ordered map used for alert storage (range queries) |
| **CONNECT** | HTTP method for establishing TLS tunnels through proxies |
| **CWE** | Common Weakness Enumeration (MITRE standard) |
| **DashMap** | Concurrent hash map (from `dashmap` crate) |
| **Dock Area** | egui_dock widget for tabbed, splittable panels |
| **egui** | Immediate mode GUI library for Rust |
| **HSTS** | HTTP Strict-Transport-Security |
| **Immediate Mode** | GUI paradigm where UI is redrawn every frame |
| **MITM** | Man-in-the-Middle |
| **mpsc** | Multi-producer, single-consumer channel (tokio) |
| **OOB** | Out-of-Band (exfiltration via DNS/HTTP callback) |
| **Passive Scan** | Analyzing traffic without sending additional requests |
| **Ring Buffer** | Fixed-size circular buffer for history |
| **rustls** | Rust-native TLS implementation |
| **SARIF** | Static Analysis Results Interchange Format |
| **SSTI** | Server-Side Template Injection |
| **SSRF** | Server-Side Request Forgery |
| **WASM** | WebAssembly (plugin runtime) |
| **WASC** | Web Application Security Consortium (threat classification) |
| **wgpu** | Cross-platform graphics API (Vulkan/Metal/DX12) |

---

## 23. Appendices

### Appendix A: Error Codes

| Code | Component | Meaning |
|---|---|---|
| `E001` | Proxy | Failed to bind listener |
| `E002` | Proxy | TLS handshake failed |
| `E003` | Proxy | Upstream connection refused |
| `E010` | Scanner | Scan queue full |
| `E011` | Scanner | Module panicked |
| `E012` | Scanner | Out of memory |
| `E020` | Plugin | WASM instantiation failed |
| `E021` | Plugin | API version mismatch |
| `E022` | Plugin | Exceeded instruction limit |
| `E030` | Storage | SQLite write failed |
| `E031` | Storage | Migration failed |
| `E040` | Config | Invalid configuration value |
| `E041` | Config | Missing required field |
| `E050` | GUI | Theme file parse error |
| `E051` | GUI | Layout deserialization failed |

### Appendix B: Configuration File Schema

```toml
# ~/.orvion/config.toml

[general]
theme = "dark"                               # "dark" | "light" | "system"
language = "en"                              # i18n (Phase 3)
auto_update_check = true                     # check for updates on startup
crash_reporting = false                      # opt-in telemetry

[proxy]
listen_address = "127.0.0.1:8080"
listener_backlog = 1024
max_connections = 500
connection_timeout_seconds = 300
request_buffer_size = 65536
response_buffer_size = 524288
intercept_requests = false
intercept_responses = false
intercept_websocket = false

[proxy.tls]
enabled = true
dynamic_cert_generation = true
root_ca_path = "~/.orvion/ca/root.pem"
root_key_path = "~/.orvion/ca/root.key"
cert_cache_ttl_hours = 24

[proxy.match_replace]
[[proxy.match_replace.rules]]
match_type = "RequestHeader"
match_pattern = "User-Agent"
replacement = "Orvion/1.0"
enabled = false

[ui.dock]
auto_hide_toolbar = false
show_status_bar = true
show_tab_bar = true
min_tab_width = 80

[ui.history]
max_entries = 50000                          # ring buffer size
default_sort = "id"                          # "id" | "timestamp" | "url"
default_sort_direction = "desc"               # "asc" | "desc"

[ui.alerts]
show_icon = true
show_cwe = true
group_by_severity = false

[scanner.passive]
enabled = true
checks = ["*"]
exclude_paths = ["*.css", "*.js", "*.png", "*.ico", "*.svg", "*.woff*"]

[scanner.active]
max_concurrent_requests_per_host = 10
max_total_requests = 5000
request_delay_ms = 0
timeout_seconds = 15
follow_redirects = true
max_redirect_depth = 5

[storage]
history_path = ""                            # default: project path
alerts_path = ""                             # default: project path
autosave_interval_seconds = 30
max_history_db_size_mb = 500

[plugins]
directory = "~/.orvion/plugins/"
max_memory_per_plugin = 67108864
max_instructions_per_call = 1000000
execution_timeout_ms = 5000
auto_reload = true

[ai]
backend = "off"                              # "off" | "local" | "openai"
model_path = "~/.orvion/models/llama-3.2-3b-q4.gguf"
openai_api_key = ""                          # only if backend = "openai"
openai_model = "gpt-4o-mini"
max_tokens = 1024
temperature = 0.1
```

### Appendix C: WASM Plugin API (Interface v1)

```wit
// orvion-plugin.wit

interface plugin {
    enum log-level {
        debug, info, warn, error
    }

    enum permission {
        network, storage, crypto, filesystem
    }

    record plugin-info {
        name: string,
        version: string,
        author: string,
        description: string,
        api-version: u32,
        permissions: list<permission>,
    }

    record request-ctx {
        method: string,
        url: string,
        headers: list<tuple<string, string>>,
        body: list<u8>,
        source: string,
    }

    record response-ctx {
        status-code: u16,
        headers: list<tuple<string, string>>,
        body: list<u8>,
    }

    record alert {
        title: string,
        description: string,
        severity: u8,         // 0=Info..4=Critical
        confidence: u8,       // 1=Tentative..3=Certain
        cwe-id: option<u32>,
        endpoint: string,
        parameter: option<string>,
        payload: option<string>,
        remediation: option<string>,
    }

    variant action {
        continue,
        drop,
        modify(modified-request),
        return-response(response-ctx),
    }

    // Plugin exports (required)
    plugin-info: func() -> plugin-info
    on-load: func() -> result
    on-unload: func()

    // Plugin exports (optional, detected by export presence)
    on-request: func(ctx: request-ctx) -> action
    on-response: func(ctx: response-ctx) -> action
    on-scan: func(ctx: request-ctx) -> list<alert>

    // Host imports (provided by Orvion)
    log: func(level: log-level, msg: string)
    http-request: func(req: request-ctx) -> result<response-ctx, string>
    storage-get: func(key: string) -> option<list<u8>>
    storage-set: func(key: string, value: list<u8>)
    emit-alert: func(alert: alert)
    crypto-random: func(len: u32) -> list<u8>
}
```

### Appendix D: Benchmark Comparison Data

```
╔══════════════════════════╤══════════════════╤══════════════╤══════════╤══════════╗
║ Test Scenario            │ Burp Suite Pro   │ OWASP ZAP    │ Caido    │ Orvion   ║
╠══════════════════════════╪══════════════════╪══════════════╪══════════╪══════════╣
║ Cold start time          │ 8.2s             │ 5.1s         │ 2.3s     │ 0.17s    ║
║ Idle memory (no project) │ 412 MB           │ 256 MB       │ 168 MB   │ 48 MB    ║
║ 10K proxy requests       │ 47s (212/sec)    │ 83s (120/sec)│ 31s (322)│ 2.1s (4.7K)║
║ Passive scan 1K entries   │ 0.8s             │ 1.2s         │ N/A      │ 0.03s    ║
║ Active scan (SQLi 100 req)│ 4.2s             │ 6.8s         │ 5.1s     │ 2.8s     ║
║ Binary size (stripped)   │ 287 MB           │ 142 MB       │ 78 MB    │ 8.4 MB   ║
║ UI frame rate (idle)     │ 60 FPS           │ 30 FPS       │ 60 FPS   │ 60 FPS   ║
╚══════════════════════════╧══════════════════╧══════════════╧══════════╧══════════╝

* Orvion benchmarks are projected targets, not yet measured.
* Competing tool data collected on same hardware: Intel i7-13700K, 32GB DDR5, NVMe SSD.
```

### Appendix E: Key Dependencies & Versioning Strategy

| Crate | Purpose | Version Pin | Replace Candidate |
|---|---|---|---|
| `eframe` | Windowing + event loop | Major only | None |
| `egui` | GUI framework | Major only | None |
| `egui_dock` | Docking panels | Major only | Custom (if performance need) |
| `tokio` | Async runtime | Major only | None |
| `hyper` | HTTP library | Major only | Custom (if zero-copy need) |
| `http` | HTTP types | Major only | None |
| `http-body-util` | Body utilities | Major only | None |
| `rustls` | TLS | Major only | None |
| `tokio-rustls` | Async TLS | Major only | None |
| `h2` | HTTP/2 | Major only | None |
| `tokio-tungstenite` | WebSocket | Major only | None |
| `serde` | Serialization | Major only | `rkyv` (zero-copy, Phase 3) |
| `serde_json` | JSON parse/write | Major only | `simd-json` (Phase 3) |
| `chrono` | Timestamps | Major only | `time` (if chrono audit issues) |
| `rusqlite` | SQLite | Major only | None |
| `dashmap` | Concurrent HashMap | Major only | `scc` (Phase 3) |
| `rayon` | CPU parallelism | Major only | None |
| `regex` | Regex engine | Major only | `regex-lite` (wasm compat) |
| `wasmtime` | WASM runtime | Major only | None |
| `tracing` | Structured logging | Major only | None |
| `criterion` | Benchmarks | Dev only | None |
| `cargo-audit` | Security audit | Dev only | None |
| `bloomfilter` | Bloom filter | Minor only | Custom bitvec |
| `lru` | LRU cache | Minor only | `quick-cache` |
| `uuid` | Unique IDs | Minor only | None |
| `rand` | Random number | Minor only | None |
| `sha2` | Hashing | Minor only | None |

---

*End of PRD v2.0.0. This document will evolve with the project. Each major decision should be reflected here.*

*"Audit your target, not your tool."*
