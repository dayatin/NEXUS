//! NEXUS Stage 0 P0.2/S2 — Minimal versioned C-ABI bridge spike.
//! All `extern "C"` functions catch panics and return explicit status codes.

use serde::{Deserialize, Serialize};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::slice;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ABI_VERSION: u32 = 1;

pub const STATUS_OK: i32 = 0;
pub const STATUS_INVALID_ARG: i32 = 1;
pub const STATUS_CANCELLED: i32 = 2;
pub const STATUS_PANIC: i32 = 3;
pub const STATUS_ERROR: i32 = 4;

#[repr(C)]
pub struct NexusBytes {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}

impl NexusBytes {
    pub fn empty() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            cap: 0,
        }
    }

    pub fn from_vec(mut v: Vec<u8>) -> Self {
        let len = v.len();
        let cap = v.capacity();
        let ptr = v.as_mut_ptr();
        std::mem::forget(v);
        Self { ptr, len, cap }
    }
}

#[derive(Debug, Deserialize)]
pub struct BatchQueryRequest {
    pub query: String,
    pub limit: usize,
    #[serde(default)]
    pub should_panic: bool,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileSummary {
    pub id: u64,
    pub filename: String,
    pub size_bytes: u64,
    pub tag: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BatchQueryResponse {
    pub query_echo: String,
    pub items: Vec<FileSummary>,
}

const SAMPLE_NAMES: &[&str] = &[
    "architecture_spec.md",
    "café_résumé.pdf",
    "年度报告_财务.xlsx",
    "تقرير_المشروع.docx",
    "notes_🚀_2026.txt",
];

#[inline]
unsafe fn write_bytes(slot: *mut NexusBytes, bytes: Vec<u8>) {
    if !slot.is_null() {
        unsafe {
            *slot = NexusBytes::from_vec(bytes);
        }
    }
}

unsafe fn write_err(slot: *mut NexusBytes, msg: &str) {
    unsafe { write_bytes(slot, msg.as_bytes().to_vec()) };
}

fn guard_ffi(err_out: *mut NexusBytes, f: impl FnOnce() -> i32) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(code) => code,
        Err(_) => {
            unsafe { write_err(err_out, "rust panic contained at FFI boundary") };
            STATUS_PANIC
        }
    }
}

/// Core pure-Rust logic (shared with WASM / unit tests).
pub fn handle_query_batch(req: &BatchQueryRequest) -> BatchQueryResponse {
    assert!(!req.should_panic, "intentional panic test");
    let count = req.limit.min(500);
    let items = (0..count)
        .map(|i| FileSummary {
            id: i as u64 + 1,
            filename: format!("{}_{}", i + 1, SAMPLE_NAMES[i % SAMPLE_NAMES.len()]),
            size_bytes: 1024 * (i as u64 + 1),
            tag: "work".to_string(),
        })
        .collect();
    BatchQueryResponse {
        query_echo: req.query.clone(),
        items,
    }
}

pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_bridge_abi_version() -> u32 {
    ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_bytes_free(buf: NexusBytes) {
    if !buf.ptr.is_null() && buf.cap > 0 {
        unsafe {
            let _ = Vec::from_raw_parts(buf.ptr, buf.len, buf.cap);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_query_batch(
    req_ptr: *const u8,
    req_len: usize,
    out_buf: *mut NexusBytes,
    err_buf: *mut NexusBytes,
) -> i32 {
    guard_ffi(err_buf, || {
        if out_buf.is_null() || (req_ptr.is_null() && req_len > 0) {
            unsafe { write_err(err_buf, "null pointer argument") };
            return STATUS_INVALID_ARG;
        }
        unsafe {
            *out_buf = NexusBytes::empty();
            if !err_buf.is_null() {
                *err_buf = NexusBytes::empty();
            }
        }
        let input = if req_len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(req_ptr, req_len) }
        };
        let req: BatchQueryRequest = match serde_json::from_slice(input) {
            Ok(r) => r,
            Err(e) => {
                unsafe { write_err(err_buf, &format!("invalid json request: {e}")) };
                return STATUS_INVALID_ARG;
            }
        };
        let resp = handle_query_batch(&req);
        match serde_json::to_vec(&resp) {
            Ok(bytes) => {
                unsafe { write_bytes(out_buf, bytes) };
                STATUS_OK
            }
            Err(e) => {
                unsafe { write_err(err_buf, &format!("serialize error: {e}")) };
                STATUS_ERROR
            }
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_fake_thumbnail(
    size: usize,
    out_buf: *mut NexusBytes,
    err_buf: *mut NexusBytes,
) -> i32 {
    unsafe {
        if !out_buf.is_null() {
            *out_buf = NexusBytes::empty();
        }
        if !err_buf.is_null() {
            *err_buf = NexusBytes::empty();
        }
    }
    guard_ffi(err_buf, || {
        if out_buf.is_null() || size > 16 * 1024 * 1024 {
            unsafe { write_err(err_buf, "invalid thumbnail size or null out_buf") };
            return STATUS_INVALID_ARG;
        }
        let mut data = Vec::with_capacity(size);
        for i in 0..size {
            data.push(((i.wrapping_mul(31) ^ 0x5A) & 0xFF) as u8);
        }
        unsafe { write_bytes(out_buf, data) };
        STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_fnv1a(ptr: *const u8, len: usize) -> u64 {
    if ptr.is_null() && len > 0 {
        return 0;
    }
    let slice = if len == 0 {
        &[][..]
    } else {
        unsafe { slice::from_raw_parts(ptr, len) }
    };
    fnv1a_64(slice)
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_token_new() -> *mut AtomicBool {
    Box::into_raw(Box::new(AtomicBool::new(false)))
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_token_cancel(token: *mut AtomicBool) {
    if !token.is_null() {
        unsafe { (*token).store(true, Ordering::SeqCst) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_token_free(token: *mut AtomicBool) {
    if !token.is_null() {
        unsafe { drop(Box::from_raw(token)) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_cancellable_work(
    token: *const AtomicBool,
    steps: u64,
    out_completed: *mut u64,
) -> i32 {
    if out_completed.is_null() {
        return STATUS_INVALID_ARG;
    }
    let mut done = 0u64;
    for i in 0..steps {
        if !token.is_null() && unsafe { (*token).load(Ordering::Relaxed) } {
            unsafe { *out_completed = done };
            return STATUS_CANCELLED;
        }
        done = i + 1;
    }
    unsafe { *out_completed = done };
    STATUS_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn nexus_stream_chunks(
    count: u32,
    cb: Option<extern "C" fn(u32, u32) -> i32>,
) -> i32 {
    let Some(callback) = cb else {
        return STATUS_INVALID_ARG;
    };
    for i in 0..count {
        if callback(i, count) != 0 {
            return STATUS_CANCELLED;
        }
    }
    STATUS_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_batch_preserves_unicode() {
        let req = BatchQueryRequest {
            query: "café 年度报告 🚀".to_string(),
            limit: 5,
            should_panic: false,
        };
        let resp = handle_query_batch(&req);
        assert_eq!(resp.query_echo, "café 年度报告 🚀");
        assert_eq!(resp.items.len(), 5);
        assert!(resp.items.iter().any(|f| f.filename.contains("年度报告")));
        assert!(resp.items.iter().any(|f| f.filename.contains("تقرير")));
    }

    #[test]
    fn panic_is_contained_at_ffi_boundary() {
        let json = br#"{"query":"boom","limit":1,"should_panic":true}"#;
        let mut out = NexusBytes::empty();
        let mut err = NexusBytes::empty();
        let code = nexus_query_batch(json.as_ptr(), json.len(), &mut out, &mut err);
        assert_eq!(code, STATUS_PANIC);
        assert!(err.len > 0);
        let msg = unsafe {
            let s = slice::from_raw_parts(err.ptr, err.len);
            std::str::from_utf8(s).unwrap().to_string()
        };
        assert!(msg.contains("panic contained"));
        nexus_bytes_free(out);
        nexus_bytes_free(err);
    }

    #[test]
    fn cancellation_stops_work() {
        let tok = nexus_token_new();
        nexus_token_cancel(tok);
        let mut done = 999u64;
        let code = nexus_cancellable_work(tok, 1000, &mut done);
        assert_eq!(code, STATUS_CANCELLED);
        assert_eq!(done, 0);
        nexus_token_free(tok);
    }
}
