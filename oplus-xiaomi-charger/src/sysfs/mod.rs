//! Safe sysfs access layer with bounded reads, path validation, and write allowlisting.

pub mod node;

pub use node::{SysfsStore, MAX_SYSFS_READ_BYTES};
