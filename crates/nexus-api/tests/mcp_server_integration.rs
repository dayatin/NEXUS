//! Integration tests for consent-gated loopback-only local MCP server (`Subphase 6.3.2`).

use nexus_api::{
    EngineSession, MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE, handle_mcp_jsonrpc,
    validate_loopback_bind_addr,
};
use serde_json::Value;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("nexus_mcp_{tag}_{nanos}"))
}

#[test]
fn mcp_rejects_non_loopback_bind_addresses() {
    assert!(validate_loopback_bind_addr("127.0.0.1:47470").is_ok());
    assert!(validate_loopback_bind_addr("[::1]:47470").is_ok());
    assert!(validate_loopback_bind_addr("0.0.0.0:47470").is_err());
    assert!(validate_loopback_bind_addr("192.168.1.42:47470").is_err());
}

#[test]
fn mcp_is_default_off_and_enforces_root_allowlist() {
    let base = temp_dir("allowlist");
    let allowed_dir = base.join("allowed");
    let secret_dir = base.join("secret");
    fs::create_dir_all(&allowed_dir).unwrap();
    fs::create_dir_all(&secret_dir).unwrap();
    fs::write(allowed_dir.join("public_notes.txt"), "Allowed project note").unwrap();
    fs::write(secret_dir.join("private_tax.txt"), "Confidential tax file").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine
        .add_root("r-allowed", "Allowed", &allowed_dir)
        .unwrap();
    engine.add_root("r-secret", "Secret", &secret_dir).unwrap();
    engine.index_root("r-allowed", true, None).unwrap();
    engine.index_root("r-secret", true, None).unwrap();
    engine.sync_search_outbox(100).unwrap();

    let allowed_file_id = engine
        .exact_path_lookup("public_notes.txt")
        .unwrap()
        .expect("allowed file");
    let secret_file_id = engine
        .exact_path_lookup("private_tax.txt")
        .unwrap()
        .expect("secret file");
    let allowlist = vec!["r-allowed".to_owned()];

    // 1. Default-OFF: both tools/list and tools/call are denied with -32001.
    let status = engine.mcp_status(allowlist.clone()).unwrap();
    assert!(!status.enabled);

    let denied_resp: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    ))
    .unwrap();
    assert_eq!(denied_resp["error"]["code"], -32001);

    // 2. Enable explicit consent grant.
    let enabled_status = engine.set_mcp_enabled(true, allowlist.clone()).unwrap();
    assert!(enabled_status.enabled);
    assert!(
        engine
            .is_consent_granted(MCP_CONSENT_PROVIDER, MCP_CONSENT_SCOPE)
            .unwrap()
    );

    // 3. nexus_list_roots only returns allowlisted root.
    let roots_resp: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nexus_list_roots","arguments":{}}}"#,
    ))
    .unwrap();
    let roots_txt = roots_resp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(roots_txt.contains("r-allowed"));
    assert!(!roots_txt.contains("r-secret"));

    // 4. nexus_search hides secret root even on empty query.
    let search_resp: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"nexus_search","arguments":{"query":""}}}"#,
    ))
    .unwrap();
    let search_txt = search_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(search_txt.contains("public_notes.txt"));
    assert!(!search_txt.contains("private_tax.txt"));

    // 5. nexus_read_preview allows allowed file and denies secret file (-32003).
    let ok_preview: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        &format!(
            r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"nexus_read_preview","arguments":{{"file_id":{allowed_file_id}}}}}}}"#
        ),
    ))
    .unwrap();
    assert!(
        ok_preview["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Allowed project note")
    );

    let blocked_preview: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        &format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"nexus_read_preview","arguments":{{"file_id":{secret_file_id}}}}}}}"#
        ),
    ))
    .unwrap();
    assert_eq!(blocked_preview["error"]["code"], -32003);

    // 6. nexus_graph_neighbors denies out-of-allowlist center file.
    let blocked_graph: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        &format!(
            r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"nexus_graph_neighbors","arguments":{{"center_file_id":"{secret_file_id}"}}}}}}"#
        ),
    ))
    .unwrap();
    assert_eq!(blocked_graph["error"]["code"], -32003);

    // 7. Revoking consent immediately disables MCP again.
    let disabled_status = engine.set_mcp_enabled(false, allowlist.clone()).unwrap();
    assert!(!disabled_status.enabled);
    let after_revoke: Value = serde_json::from_str(&handle_mcp_jsonrpc(
        &engine,
        &allowlist,
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"nexus_list_roots","arguments":{}}}"#,
    ))
    .unwrap();
    assert_eq!(after_revoke["error"]["code"], -32001);

    let _ = fs::remove_dir_all(&base);
}
