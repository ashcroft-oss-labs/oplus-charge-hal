//! Layer B: Compatibility adapter translating OPlus V12 operations onto Xiaomi `emerald`.

pub mod chg_config;
pub mod control;
pub mod fastcharge;
pub mod query_info;
pub mod status;

use std::sync::atomic::{AtomicI32, Ordering};

use crate::aidl::TestKitFeatureTestResult;
use crate::backend::{CapabilityReport, ChargerBackend};
use crate::config::ChargerConfig;
use crate::error::{K_READ_ERROR, K_WRITE_ERROR};

/// Compatibility adapter bridging OPlus `ICharger` V12 semantics to a `ChargerBackend`.
pub struct OplusChargerAdapter<B: ChargerBackend> {
    pub(crate) backend: B,
    pub(crate) config: ChargerConfig,
    pub(crate) screen_status: AtomicI32,
}

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// Creates a new adapter wrapping `backend` and `config`.
    pub fn new(backend: B, config: ChargerConfig) -> Self {
        Self {
            backend,
            config,
            screen_status: AtomicI32::new(1),
        }
    }

    /// Probes underlying Xiaomi sysfs node availability at startup.
    pub fn probe_capabilities(&self) -> CapabilityReport {
        self.backend.probe_capabilities()
    }

    /// Accesses runtime configuration.
    pub fn config(&self) -> &ChargerConfig {
        &self.config
    }

    /// Accesses the underlying backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    // --- Safe unsupported defaults (never fabricate hardware capability or fake writes) ---

    /// Safe `i32` sentinel for unsupported hardware telemetry (`K_READ_ERROR`).
    pub fn unsupported_read_i32(&self) -> i32 {
        K_READ_ERROR
    }

    /// Safe `0` for absent wireless/feature boolean-int indicators.
    pub fn unsupported_zero_i32(&self) -> i32 {
        0
    }

    /// Safe `i32` sentinel for unsupported write/control operations (`-1`).
    pub fn unsupported_write_i32(&self) -> i32 {
        K_WRITE_ERROR
    }

    /// Safe empty string for unsupported string telemetry.
    pub fn unsupported_empty_string(&self) -> String {
        String::new()
    }

    /// `notifyScreenStatus(int)` (#78) — records screen state in memory; returns `0`.
    pub fn notify_screen_status(&self, status: i32) -> i32 {
        self.screen_status.store(status, Ordering::Relaxed);
        0
    }

    /// `testKitGetFeatureNum()` (#111) — `/dev/chg_test_kit` is absent on `emerald`, returns `0`.
    pub fn testkit_get_feature_num(&self) -> i32 {
        0
    }

    /// `testKitFeatureTest(int)` (#108) — reports unsupported cleanly.
    pub fn testkit_feature_test(&self, _feature_id: i32) -> TestKitFeatureTestResult {
        TestKitFeatureTestResult {
            result_str: "UNSUPPORTED".to_string(),
            result_code: K_WRITE_ERROR,
        }
    }

    /// `setCV(int, int)` (#132, V12) — boost CV IC absent on `emerald`, returns `"FAIL"`.
    pub fn set_cv(&self, _cv_mv: i32, _flag: i32) -> String {
        "FAIL".to_string()
    }
}
