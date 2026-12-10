//! Safe bounded sysfs node reader and allowlisted writer.

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::error::BackendError;

/// Maximum bytes read from a single sysfs attribute to prevent unbounded allocations.
pub const MAX_SYSFS_READ_BYTES: usize = 4096;

/// Abstraction over a sysfs root directory (default `"/"` on device, temp dir on host tests).
#[derive(Debug, Clone)]
pub struct SysfsStore {
    root: PathBuf,
    writable_allowlist: Vec<&'static str>,
}

impl SysfsStore {
    /// Creates a new `SysfsStore` rooted at `root` with an explicit writable path allowlist.
    pub fn new(root: PathBuf, writable_allowlist: Vec<&'static str>) -> Self {
        Self {
            root,
            writable_allowlist,
        }
    }

    /// Returns the configured sysfs root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolves a canonical absolute sysfs path (e.g. `"/sys/class/power_supply/battery/capacity"`)
    /// relative to `self.root`, rejecting relative paths and `..` traversal components.
    pub fn resolve(&self, canonical_path: &str) -> Result<PathBuf, BackendError> {
        if !canonical_path.starts_with('/') {
            return Err(BackendError::InvalidArgument(format!(
                "sysfs path must be absolute: {canonical_path}"
            )));
        }
        let rel = canonical_path.trim_start_matches('/');
        if rel.is_empty() {
            return Err(BackendError::InvalidArgument(
                "sysfs path cannot be '/'".to_string(),
            ));
        }
        let rel_path = Path::new(rel);
        for comp in rel_path.components() {
            match comp {
                Component::Normal(_) => {}
                _ => {
                    return Err(BackendError::InvalidArgument(format!(
                        "unsafe component in sysfs path: {canonical_path}"
                    )));
                }
            }
        }
        Ok(self.root.join(rel_path))
    }

    /// Returns `true` if the resolved sysfs node exists.
    pub fn exists(&self, canonical_path: &str) -> bool {
        self.resolve(canonical_path)
            .map(|p| p.exists())
            .unwrap_or(false)
    }

    /// Reads up to `MAX_SYSFS_READ_BYTES` from `canonical_path` and trims trailing whitespace.
    pub fn read_string(&self, canonical_path: &str) -> Result<String, BackendError> {
        let resolved = self.resolve(canonical_path)?;
        let file = File::open(&resolved).map_err(|e| map_io_err(canonical_path, e))?;
        let mut buf = Vec::with_capacity(64);
        let mut limited = file.take(MAX_SYSFS_READ_BYTES as u64);
        limited
            .read_to_end(&mut buf)
            .map_err(|e| map_io_err(canonical_path, e))?;
        let text = String::from_utf8(buf).map_err(|_| {
            BackendError::InvalidData(format!("non-UTF8 sysfs value at {canonical_path}"))
        })?;
        Ok(text.trim().to_string())
    }

    /// Reads and parses a base-10 `i32` from `canonical_path`.
    pub fn read_i32(&self, canonical_path: &str) -> Result<i32, BackendError> {
        let s = self.read_string(canonical_path)?;
        s.parse::<i32>().map_err(|_| {
            BackendError::InvalidData(format!("expected i32 at {canonical_path}, got '{s}'"))
        })
    }

    /// Reads and parses a base-10 `i64` from `canonical_path`.
    pub fn read_i64(&self, canonical_path: &str) -> Result<i64, BackendError> {
        let s = self.read_string(canonical_path)?;
        s.parse::<i64>().map_err(|_| {
            BackendError::InvalidData(format!("expected i64 at {canonical_path}, got '{s}'"))
        })
    }

    /// Writes `value` to an allowlisted existing sysfs node without creating new files.
    pub fn write_string(&self, canonical_path: &str, value: &str) -> Result<(), BackendError> {
        if !self.writable_allowlist.contains(&canonical_path) {
            return Err(BackendError::Unsupported(
                "sysfs path is not in the writable allowlist",
            ));
        }
        if value.contains('\0') {
            return Err(BackendError::InvalidArgument(
                "sysfs write value contains NUL byte".to_string(),
            ));
        }
        let resolved = self.resolve(canonical_path)?;
        let mut file = OpenOptions::new()
            .write(true)
            .open(&resolved)
            .map_err(|e| map_io_err(canonical_path, e))?;
        file.write_all(value.as_bytes())
            .map_err(|e| map_io_err(canonical_path, e))?;
        Ok(())
    }
}

fn map_io_err(path: &str, err: std::io::Error) -> BackendError {
    match err.kind() {
        ErrorKind::NotFound => BackendError::NotFound(path.to_string()),
        ErrorKind::PermissionDenied => BackendError::PermissionDenied(path.to_string()),
        _ => BackendError::Io(format!("{path}: {err}")),
    }
}
