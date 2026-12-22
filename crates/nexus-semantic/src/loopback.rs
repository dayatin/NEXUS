//! Loopback-only local HTTP embedding provider (`S5-P5.1-01`, zero new deps, zero external uploads).
//!
//! Strictly enforces `127.0.0.1` / `localhost` / `[::1]` so semantic indexing can never silently
//! transmit user file text over the network (`FR-AI-02`, offline-first privacy invariant).

use crate::providers::EmbeddingProvider;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Maximum JSON response body read from a local embedding server (8 MiB).
pub const MAX_EMBED_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Default connect/read timeout for local loopback embedding requests.
pub const DEFAULT_EMBED_TIMEOUT: Duration = Duration::from_secs(5);

/// Validated loopback-only endpoint (`http://<host>:<port><path>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopbackEndpoint {
    /// Loopback host (`127.0.0.1`, `localhost`, or `::1`).
    pub host: String,
    /// TCP port on loopback.
    pub port: u16,
    /// Request path starting with `/` (e.g. `/api/embed`).
    pub path: String,
}

impl LoopbackEndpoint {
    /// Parse and strictly validate that `host` is a local loopback address only.
    pub fn parse(host: &str, port: u16, path: &str) -> NexusResult<Self> {
        let h = host.trim().trim_matches(['[', ']']);
        if !matches!(h, "127.0.0.1" | "localhost" | "::1") {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!(
                    "refusing non-loopback embedding host '{host}': cloud AI requires explicit consent_grants"
                ),
                false,
            ));
        }
        if port == 0 {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "loopback embedding port must be non-zero",
                false,
            ));
        }
        let p = path.trim();
        if !p.starts_with('/') || p.contains(['\r', '\n', ' ']) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("invalid loopback endpoint path: '{path}'"),
                false,
            ));
        }
        Ok(Self {
            host: h.to_owned(),
            port,
            path: p.to_owned(),
        })
    }

    /// Standard local Ollama embedding endpoint (`127.0.0.1:11434/api/embed`).
    pub fn ollama_default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 11434,
            path: "/api/embed".to_owned(),
        }
    }

    fn resolve_addr(&self) -> NexusResult<SocketAddr> {
        let target = if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        };
        target
            .to_socket_addrs()
            .ok()
            .and_then(|mut it| it.find(|addr| addr.ip().is_loopback()))
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::PermissionDenied,
                    format!("endpoint '{target}' did not resolve to a loopback IP"),
                    false,
                )
            })
    }
}

/// Local Ollama-compatible HTTP `/api/embed` provider restricted strictly to loopback.
#[derive(Clone, Debug)]
pub struct LoopbackEmbeddingProvider {
    endpoint: LoopbackEndpoint,
    model_id: String,
    dim: usize,
    timeout: Duration,
}

impl LoopbackEmbeddingProvider {
    /// Construct a loopback-only embedding provider with explicit model ID and expected vector dim.
    pub fn new(
        endpoint: LoopbackEndpoint,
        model_id: impl Into<String>,
        dim: usize,
        timeout: Duration,
    ) -> NexusResult<Self> {
        let model_id = model_id.into();
        if model_id.trim().is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "embedding model_id must not be empty",
                false,
            ));
        }
        if dim == 0 {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "embedding dim must be positive",
                false,
            ));
        }
        Ok(Self {
            endpoint,
            model_id,
            dim,
            timeout,
        })
    }

    /// Parse Ollama `/api/embed` JSON response (`{"embeddings": [[...], ...]}`) into validated vectors.
    pub fn parse_embeddings_json(
        body: &str,
        expected_count: usize,
        expected_dim: usize,
    ) -> NexusResult<Vec<Vec<f32>>> {
        let key_idx = body.find("\"embeddings\"").ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "embedding response missing 'embeddings' field",
                false,
            )
        })?;
        let rest = &body[key_idx + "\"embeddings\"".len()..];
        let outer_start = rest.find('[').ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "embedding response 'embeddings' is not an array",
                false,
            )
        })?;
        let slice = &rest[outer_start + 1..];
        let mut vectors = Vec::new();
        let mut depth = 0usize;
        let mut vec_start: Option<usize> = None;

        for (i, ch) in slice.char_indices() {
            match ch {
                '[' => {
                    if depth == 0 {
                        vec_start = Some(i + 1);
                    }
                    depth += 1;
                }
                ']' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    if depth == 0
                        && let Some(start) = vec_start.take()
                    {
                        let inner = &slice[start..i];
                        let mut vals = Vec::new();
                        for token in inner.split(',') {
                            let t = token.trim();
                            if t.is_empty() {
                                continue;
                            }
                            let v: f32 = t.parse().map_err(|e| {
                                NexusError::new(
                                    NexusErrorCode::CorruptData,
                                    format!("invalid float in embedding vector: {e}"),
                                    false,
                                )
                            })?;
                            if !v.is_finite() {
                                return Err(NexusError::new(
                                    NexusErrorCode::CorruptData,
                                    "non-finite float in embedding vector",
                                    false,
                                ));
                            }
                            vals.push(v);
                        }
                        if vals.len() != expected_dim {
                            return Err(NexusError::new(
                                NexusErrorCode::CorruptData,
                                format!(
                                    "embedding dim mismatch: expected {expected_dim}, got {}",
                                    vals.len()
                                ),
                                false,
                            ));
                        }
                        vectors.push(vals);
                    }
                }
                _ => {}
            }
        }

        if vectors.len() != expected_count {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!(
                    "embedding count mismatch: expected {expected_count}, got {}",
                    vectors.len()
                ),
                false,
            ));
        }
        Ok(vectors)
    }
}

impl EmbeddingProvider for LoopbackEmbeddingProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn dim(&self) -> usize {
        self.dim
    }

    fn embed_batch(&self, texts: &[&str], cancel: &CancelToken) -> NexusResult<Vec<Vec<f32>>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "embedding request cancelled",
                false,
            ));
        }
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let addr = self.endpoint.resolve_addr()?;
        let mut stream = TcpStream::connect_timeout(&addr, self.timeout).map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("local embedding server unavailable at {addr} ({e})"),
                true,
            )
        })?;
        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));

        let input_json: Vec<String> = texts.iter().map(|t| json_escape(t)).collect();
        let body = format!(
            "{{\"model\":{},\"input\":[{}]}}",
            json_escape(&self.model_id),
            input_json.join(",")
        );
        let req = format!(
            "POST {} HTTP/1.1\r\nHost: {}:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.endpoint.path,
            self.endpoint.host,
            self.endpoint.port,
            body.len(),
            body
        );
        stream.write_all(req.as_bytes()).map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("failed sending local embedding request: {e}"),
                true,
            )
        })?;

        let mut raw = Vec::new();
        stream
            .take(MAX_EMBED_RESPONSE_BYTES as u64 + 1)
            .read_to_end(&mut raw)
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("failed reading local embedding response: {e}"),
                    true,
                )
            })?;
        if raw.len() > MAX_EMBED_RESPONSE_BYTES {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                "embedding server response exceeded 8 MiB safety cap",
                false,
            ));
        }

        let resp = String::from_utf8_lossy(&raw);
        let (headers, resp_body) = resp.split_once("\r\n\r\n").ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "malformed HTTP response from local embedding server",
                false,
            )
        })?;
        let status_line = headers.lines().next().unwrap_or("");
        if !status_line.contains(" 200") {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("local embedding server returned '{status_line}'"),
                true,
            ));
        }

        Self::parse_embeddings_json(resp_body, texts.len(), self.dim)
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
