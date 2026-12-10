//! OPlus-to-Xiaomi Charger HAL compatibility bridge crate.

pub mod adapter;
pub mod aidl;
pub mod backend;
#[cfg(target_os = "android")]
pub mod binder;
pub mod config;
pub mod error;
pub mod log;
pub mod service;
pub mod sysfs;
