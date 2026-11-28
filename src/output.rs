//! Status, statistics and error types shared by every command.

use serde::Serialize;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Search finished over the requested scope and found results.
    Complete,
    /// Search finished over the requested scope and found nothing.
    Empty,
    InvalidQuery,
    Unsupported,
    /// The file changed since the caller's `rev` was taken; nothing was written.
    Conflict,
}

impl Status {
    /// The process exit code: 0 done, 1 nothing found, 2 refused or invalid.
    pub fn exit_code(self) -> u8 {
        match self {
            Status::Complete => 0,
            Status::Empty => 1,
            _ => 2,
        }
    }
}

#[derive(Serialize, Default, Debug, Clone)]
pub struct Stats {
    pub files_considered: usize,
    pub files_searched: usize,
    pub files_matched: usize,
    pub binary_skipped: usize,
    pub read_errors: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_candidates: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale_files: Option<usize>,
    pub elapsed_ms: f64,
}

#[derive(Serialize, Debug, Clone)]
pub struct ErrorInfo {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<usize>,
}

/// Why a command refused, with the status that decides the exit code.
#[derive(Debug)]
pub struct Refusal {
    pub status: Status,
    pub message: String,
}

impl Refusal {
    pub fn new(status: Status, message: impl Into<String>) -> Self {
        Refusal {
            status,
            message: message.into(),
        }
    }
}

/// Standard base64 (RFC 4648, with padding): MCP image content, ripgrep JSON `bytes`.
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            s.push(if i <= c.len() {
                T[(n >> shift & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    s
}
