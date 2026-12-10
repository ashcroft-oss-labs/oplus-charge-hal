//! Vendor logging abstraction targeting Android `liblog` on device and stderr on host.

use std::sync::atomic::{AtomicBool, Ordering};

static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);

/// Configures whether debug/info log messages are emitted.
pub fn set_debug_enabled(enabled: bool) {
    DEBUG_ENABLED.store(enabled, Ordering::Relaxed);
}

/// Returns whether verbose debug logging is enabled.
pub fn is_debug_enabled() -> bool {
    DEBUG_ENABLED.load(Ordering::Relaxed)
}

#[cfg(target_os = "android")]
mod platform {
    use std::ffi::CString;
    use std::os::raw::c_char;

    const ANDROID_LOG_INFO: i32 = 4;
    const ANDROID_LOG_WARN: i32 = 5;
    const ANDROID_LOG_ERROR: i32 = 6;
    const TAG: &[u8] = b"vendor.oplus.hardware.charger-V12-service\0";
    const FMT: &[u8] = b"%s\0";

    #[link(name = "log")]
    extern "C" {
        fn __android_log_print(prio: i32, tag: *const c_char, fmt: *const c_char, ...) -> i32;
    }

    fn write(prio: i32, msg: &str) {
        if let Ok(c_msg) = CString::new(msg) {
            // SAFETY: TAG and FMT are static NUL-terminated strings; c_msg is NUL-terminated and alive for the call.
            unsafe {
                __android_log_print(
                    prio,
                    TAG.as_ptr() as *const c_char,
                    FMT.as_ptr() as *const c_char,
                    c_msg.as_ptr(),
                );
            }
        }
    }

    pub fn info(msg: &str) {
        write(ANDROID_LOG_INFO, msg);
    }

    pub fn warn(msg: &str) {
        write(ANDROID_LOG_WARN, msg);
    }

    pub fn error(msg: &str) {
        write(ANDROID_LOG_ERROR, msg);
    }
}

#[cfg(not(target_os = "android"))]
mod platform {
    pub fn info(msg: &str) {
        eprintln!("[INFO][charger-hal] {msg}");
    }

    pub fn warn(msg: &str) {
        eprintln!("[WARN][charger-hal] {msg}");
    }

    pub fn error(msg: &str) {
        eprintln!("[ERR][charger-hal] {msg}");
    }
}

/// Logs an informational message only when debug logging is enabled.
pub fn debug(msg: &str) {
    if is_debug_enabled() {
        platform::info(msg);
    }
}

/// Logs a warning unconditionally.
pub fn warn(msg: &str) {
    platform::warn(msg);
}

/// Logs an error unconditionally.
pub fn error(msg: &str) {
    platform::error(msg);
}
