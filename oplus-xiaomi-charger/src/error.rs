//! Error types and OPlus HAL sentinel constants.

use std::fmt;

/// Sentinel returned for integer getters when a sysfs node is missing or cannot be parsed.
pub const K_READ_ERROR: i32 = i32::MIN; // 0x8000_0000

/// Sentinel returned for integer getters on low-level I/O read failures.
pub const K_IO_ERROR: i32 = i32::MIN + 2; // 0x8000_0002

/// Sentinel returned for integer setters on failure or unsupported operations.
pub const K_WRITE_ERROR: i32 = -1;

/// Binder NDK `STATUS_OK`.
pub const STATUS_OK: i32 = 0;

/// Binder NDK `STATUS_BAD_VALUE`.
pub const STATUS_BAD_VALUE: i32 = -22;

/// Binder NDK `STATUS_UNKNOWN_TRANSACTION`.
pub const STATUS_UNKNOWN_TRANSACTION: i32 = -2147483645;

/// Errors returned by Layer C (`sysfs` / `backend`) and Layer B (`adapter`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    /// Target sysfs node does not exist.
    NotFound(String),
    /// Insufficient permissions to access the sysfs node.
    PermissionDenied(String),
    /// Underlying OS I/O failure.
    Io(String),
    /// Node value could not be parsed into the expected type.
    InvalidData(String),
    /// Caller supplied an invalid argument or out-of-range value.
    InvalidArgument(String),
    /// Operation or node is unsupported on this hardware/configuration.
    Unsupported(&'static str),
}

impl BackendError {
    /// Maps a backend failure to the OPlus integer read sentinel (`K_IO_ERROR` or `K_READ_ERROR`).
    pub fn to_read_sentinel(&self) -> i32 {
        match self {
            BackendError::Io(_) => K_IO_ERROR,
            _ => K_READ_ERROR,
        }
    }

    /// Maps a backend failure to the OPlus integer write sentinel (`-1`).
    pub fn to_write_sentinel(&self) -> i32 {
        K_WRITE_ERROR
    }
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackendError::NotFound(p) => write!(f, "node not found: {p}"),
            BackendError::PermissionDenied(p) => write!(f, "permission denied: {p}"),
            BackendError::Io(msg) => write!(f, "i/o error: {msg}"),
            BackendError::InvalidData(msg) => write!(f, "invalid data: {msg}"),
            BackendError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            BackendError::Unsupported(reason) => write!(f, "unsupported: {reason}"),
        }
    }
}

impl std::error::Error for BackendError {}
