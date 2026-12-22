//! Integration tests for loopback-only HTTP embedding provider (`S5-P5.1-01`).

use nexus_kernel::{CancelToken, NexusErrorCode};
use nexus_semantic::{EmbeddingProvider, LoopbackEmbeddingProvider, LoopbackEndpoint};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

#[test]
fn loopback_endpoint_blocks_external_hosts_and_allows_local_loopback() {
    for bad in [
        "api.openai.com",
        "example.com",
        "10.0.0.5",
        "192.168.1.10",
        "8.8.8.8",
    ] {
        assert_eq!(
            LoopbackEndpoint::parse(bad, 11434, "/api/embed")
                .unwrap_err()
                .code,
            NexusErrorCode::PermissionDenied,
            "external host '{bad}' MUST be rejected"
        );
    }
    assert!(LoopbackEndpoint::parse("127.0.0.1", 11434, "/api/embed").is_ok());
    assert!(LoopbackEndpoint::parse("localhost", 11434, "/api/embed").is_ok());
    assert!(LoopbackEndpoint::parse("::1", 11434, "/api/embed").is_ok());
}

#[test]
fn loopback_provider_round_trips_real_local_http_and_validates_dims() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let port = listener.local_addr().expect("addr").port();

    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut req = [0u8; 1024];
        let _ = stream.read(&mut req);
        let body = r#"{"embeddings":[[1.0,0.0,0.0],[0.0,1.0,0.0]]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).expect("write resp");
    });

    let ep = LoopbackEndpoint::parse("127.0.0.1", port, "/api/embed").expect("ep");
    let provider =
        LoopbackEmbeddingProvider::new(ep, "nomic-embed-text", 3, Duration::from_secs(3))
            .expect("provider");
    let vecs = provider
        .embed_batch(
            &["hello \"nexus\"", "second line\ntext"],
            &CancelToken::new(),
        )
        .expect("embed batch");
    handle.join().expect("join");

    assert_eq!(vecs.len(), 2);
    assert_eq!(vecs[0], vec![1.0, 0.0, 0.0]);
    assert_eq!(vecs[1], vec![0.0, 1.0, 0.0]);

    // Parser rejects dim mismatch & non-finite floats cleanly
    assert_eq!(
        LoopbackEmbeddingProvider::parse_embeddings_json(r#"{"embeddings":[[1.0,2.0]]}"#, 1, 3)
            .unwrap_err()
            .code,
        NexusErrorCode::CorruptData
    );
    assert_eq!(
        LoopbackEmbeddingProvider::parse_embeddings_json(r#"{"embeddings":[[NaN,0.0,0.0]]}"#, 1, 3)
            .unwrap_err()
            .code,
        NexusErrorCode::CorruptData
    );
}

#[test]
fn unreachable_loopback_port_reports_model_unavailable_honestly() {
    // Bind and immediately drop to obtain an unbound loopback port.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    drop(listener);

    let ep = LoopbackEndpoint::parse("127.0.0.1", port, "/api/embed").expect("ep");
    let provider = LoopbackEmbeddingProvider::new(ep, "test-model", 3, Duration::from_millis(200))
        .expect("provider");
    assert_eq!(
        provider
            .embed_batch(&["hello"], &CancelToken::new())
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );
}
