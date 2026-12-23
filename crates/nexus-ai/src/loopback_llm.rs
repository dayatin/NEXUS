//! Loopback-only local LLM runner (`S5-P5.2-01`, zero new deps, zero external uploads).
//!
//! Strictly reuses [`LoopbackEndpoint`] (`127.0.0.1` / `localhost` / `::1`) and wraps
//! `untrusted_context` inside escaped `<untrusted_file_data>` boundaries (`FR-AI-07`).

use crate::providers::{LlmRequest, LlmResponse, LlmRunner};
use crate::rag::escape_untrusted_xml;
use crate::registry::ModelLocality;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use nexus_semantic::LoopbackEndpoint;
use std::io::{Read, Write};
use std::net::ToSocketAddrs;
use std::time::Duration;

/// Maximum JSON response body read from local LLM server (8 MiB).
pub const MAX_LLM_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Local Ollama-compatible HTTP `/api/generate` runner restricted strictly to loopback.
#[derive(Clone, Debug)]
pub struct LoopbackLlmRunner {
    endpoint: LoopbackEndpoint,
    model_id: String,
    timeout: Duration,
}

impl LoopbackLlmRunner {
    /// Construct a loopback-only LLM runner with explicit model ID and timeout.
    pub fn new(
        endpoint: LoopbackEndpoint,
        model_id: impl Into<String>,
        timeout: Duration,
    ) -> NexusResult<Self> {
        let model_id = model_id.into();
        if model_id.trim().is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "LLM model_id must not be empty",
                false,
            ));
        }
        Ok(Self {
            endpoint,
            model_id,
            timeout,
        })
    }

    /// Standard local Ollama `/api/generate` endpoint (`127.0.0.1:11434/api/generate`).
    pub fn ollama_default(model_id: impl Into<String>) -> NexusResult<Self> {
        let ep = LoopbackEndpoint::parse("127.0.0.1", 11434, "/api/generate")?;
        Self::new(ep, model_id, Duration::from_secs(30))
    }

    /// Build the isolated prompt keeping `untrusted_context` strictly delimited as untrusted data.
    pub fn build_isolated_prompt(req: &LlmRequest) -> String {
        let mut prompt = String::new();
        if !req.untrusted_context.is_empty() {
            prompt.push_str("<untrusted_file_data>\n");
            for (i, ctx) in req.untrusted_context.iter().enumerate() {
                prompt.push_str(&format!(
                    "<source index=\"{}\">{}</source>\n",
                    i + 1,
                    escape_untrusted_xml(ctx)
                ));
            }
            prompt.push_str("</untrusted_file_data>\n\n");
        }
        prompt.push_str(&req.user_prompt);
        prompt
    }

    /// Extract `"response"` string value from Ollama `/api/generate` JSON cleanly.
    pub fn parse_generate_response(body: &str) -> NexusResult<String> {
        let key_idx = body.find("\"response\"").ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "LLM response missing 'response' field",
                false,
            )
        })?;
        let rest = &body[key_idx + "\"response\"".len()..];
        let colon = rest.find(':').ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "malformed LLM response JSON after 'response'",
                false,
            )
        })?;
        let after = rest[colon + 1..].trim_start();
        if !after.starts_with('"') {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "LLM 'response' field must be a JSON string",
                false,
            ));
        }
        parse_json_string(&after[1..])
    }
}

impl LlmRunner for LoopbackLlmRunner {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn provider(&self) -> &str {
        "local"
    }

    fn locality(&self) -> ModelLocality {
        ModelLocality::Local
    }

    fn generate(&self, request: &LlmRequest, cancel: &CancelToken) -> NexusResult<LlmResponse> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "local LLM generation cancelled",
                false,
            ));
        }
        let target = if self.endpoint.host.contains(':') {
            format!("[{}]:{}", self.endpoint.host, self.endpoint.port)
        } else {
            format!("{}:{}", self.endpoint.host, self.endpoint.port)
        };
        let addr = target
            .to_socket_addrs()
            .ok()
            .and_then(|mut it| it.find(|a| a.ip().is_loopback()))
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::PermissionDenied,
                    format!("LLM endpoint '{target}' did not resolve to loopback"),
                    false,
                )
            })?;

        let mut stream =
            std::net::TcpStream::connect_timeout(&addr, self.timeout).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("local LLM server unavailable at {addr} ({e})"),
                    true,
                )
            })?;
        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));

        let prompt = Self::build_isolated_prompt(request);
        let temp = request.temperature.clamp(0.0, 2.0);
        let body = format!(
            "{{\"model\":{},\"system\":{},\"prompt\":{},\"stream\":false,\"options\":{{\"num_predict\":{},\"temperature\":{temp:.2}}}}}",
            json_escape(&self.model_id),
            json_escape(&request.system_instruction),
            json_escape(&prompt),
            request.max_tokens.max(1)
        );
        let http = format!(
            "POST {} HTTP/1.1\r\nHost: {}:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.endpoint.path,
            self.endpoint.host,
            self.endpoint.port,
            body.len(),
            body
        );
        stream.write_all(http.as_bytes()).map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("failed sending local LLM request: {e}"),
                true,
            )
        })?;

        let mut raw = Vec::new();
        stream
            .take(MAX_LLM_RESPONSE_BYTES as u64 + 1)
            .read_to_end(&mut raw)
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("failed reading local LLM response: {e}"),
                    true,
                )
            })?;
        if raw.len() > MAX_LLM_RESPONSE_BYTES {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                "local LLM response exceeded 8 MiB safety cap",
                false,
            ));
        }

        let resp = String::from_utf8_lossy(&raw);
        let (headers, resp_body) = resp.split_once("\r\n\r\n").ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "malformed HTTP response from local LLM server",
                false,
            )
        })?;
        let status_line = headers.lines().next().unwrap_or("");
        if !status_line.contains(" 200") {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("local LLM server returned '{status_line}'"),
                true,
            ));
        }

        let text = Self::parse_generate_response(resp_body)?;
        Ok(LlmResponse {
            text,
            model_id: self.model_id.clone(),
            locality: ModelLocality::Local,
            outbound_network_used: false,
        })
    }
}

/// Query a loopback-only Ollama-compatible `/api/tags` endpoint for installed model names.
///
/// Enforces strict loopback resolution (`127.0.0.1` / `localhost` / `::1`) and bounded reads.
pub fn probe_ollama_models(host: &str, port: u16, timeout: Duration) -> NexusResult<Vec<String>> {
    let endpoint = LoopbackEndpoint::parse(host, port, "/api/tags")?;
    let target = if endpoint.host.contains(':') {
        format!("[{}]:{}", endpoint.host, endpoint.port)
    } else {
        format!("{}:{}", endpoint.host, endpoint.port)
    };
    let addr = target
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.find(|a| a.ip().is_loopback()))
        .ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("Ollama endpoint '{target}' did not resolve to loopback"),
                false,
            )
        })?;
    let mut stream = std::net::TcpStream::connect_timeout(&addr, timeout).map_err(|e| {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("Ollama unavailable at {addr} ({e})"),
            true,
        )
    })?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let http = format!(
        "GET {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n\r\n",
        endpoint.path, endpoint.host, endpoint.port
    );
    stream.write_all(http.as_bytes()).map_err(|e| {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("failed probing Ollama /api/tags: {e}"),
            true,
        )
    })?;
    const MAX_TAGS_BYTES: usize = 2 * 1024 * 1024;
    let mut raw = Vec::new();
    stream
        .take(MAX_TAGS_BYTES as u64 + 1)
        .read_to_end(&mut raw)
        .map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("failed reading Ollama /api/tags: {e}"),
                true,
            )
        })?;
    if raw.len() > MAX_TAGS_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            "Ollama /api/tags response exceeded 2 MiB cap",
            false,
        ));
    }
    let resp = String::from_utf8_lossy(&raw);
    let (headers, body) = resp.split_once("\r\n\r\n").ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::CorruptData,
            "malformed HTTP response from Ollama /api/tags",
            false,
        )
    })?;
    let status_line = headers.lines().next().unwrap_or("");
    if !status_line.contains(" 200") {
        return Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("Ollama /api/tags returned '{status_line}'"),
            true,
        ));
    }
    Ok(parse_ollama_tags_body(body))
}

/// Extract model names from an Ollama `/api/tags` JSON payload (supports chunked or plain JSON).
pub fn parse_ollama_tags_body(body: &str) -> Vec<String> {
    let mut models = Vec::new();
    let mut rest = body;
    while let Some(idx) = rest.find("\"name\"") {
        let after_key = &rest[idx + "\"name\"".len()..];
        let Some(colon) = after_key.find(':') else {
            break;
        };
        let after_colon = after_key[colon + 1..].trim_start();
        if let Some(stripped) = after_colon.strip_prefix('"')
            && let Ok(name) = parse_json_string(stripped)
            && !name.trim().is_empty()
            && !models.contains(&name)
        {
            models.push(name);
        }
        rest = after_colon;
    }
    models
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
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_json_string(s: &str) -> NexusResult<String> {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Ok(out);
        }
        if c == '\\' {
            let esc = chars.next().ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::CorruptData,
                    "truncated escape sequence in LLM response JSON",
                    false,
                )
            })?;
            match esc {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if hex.len() != 4 {
                        return Err(NexusError::new(
                            NexusErrorCode::CorruptData,
                            "truncated \\u escape in LLM response JSON",
                            false,
                        ));
                    }
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                        NexusError::new(
                            NexusErrorCode::CorruptData,
                            "invalid \\u escape in LLM response JSON",
                            false,
                        )
                    })?;
                    if let Some(ch) = char::from_u32(code) {
                        out.push(ch);
                    }
                }
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Err(NexusError::new(
        NexusErrorCode::CorruptData,
        "unterminated string in LLM response JSON",
        false,
    ))
}
