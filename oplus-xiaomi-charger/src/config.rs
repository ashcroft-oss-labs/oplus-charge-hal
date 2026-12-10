//! Runtime configuration for the OPlus-to-Xiaomi Charger HAL bridge.

use std::path::PathBuf;

/// Controls how non-VOOC fast chargers (e.g., PD/PPS/QC on emerald) are
/// presented in OPlus-specific UI icon/technology queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FastChargeUiPolicy {
    /// Report standard PD/PPS/QC/DCP protocols honestly without fabricating VOOC/SuperVOOC.
    #[default]
    HonestStandard,
    /// Opt-in UI compatibility mode: maps high-wattage PD/PPS/QC to OPlus fast-charge
    /// display tiers for ROM UI indicators that only recognize VOOC/SVOOC codes.
    OplusCompatIcon,
}

impl FastChargeUiPolicy {
    /// Parses `OPLUS_CHARGER_UI_POLICY` (`honest` | `oplus_compat`).
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "oplus_compat" | "compat" => Self::OplusCompatIcon,
            _ => Self::HonestStandard,
        }
    }
}

/// Top-level runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargerConfig {
    /// Root filesystem prefix for sysfs access (`"/"` on device, temp dir in host tests).
    pub sysfs_root: PathBuf,
    /// AIDL instance suffix (`"default"` -> `vendor.oplus.hardware.charger.ICharger/default`).
    pub service_instance: String,
    /// Enables `ChgFuncFlag 24/25` bypass charging via `battery/input_suspend`.
    /// Disabled by default until hardware validation confirms VBUS pass-through behavior.
    pub allow_bypass_via_input_suspend: bool,
    /// Policy for `getPsyChargeTech` / `ChgFuncFlag 0` / `getBattVoocChgIng`.
    pub fast_charge_ui_policy: FastChargeUiPolicy,
    /// Rated device maximum charging power in Watts (emerald: 67W).
    pub device_max_power_w: i32,
    /// Enables verbose debug logging.
    pub debug_logging: bool,
    /// Skips `AIBinder_markVintfStability` when `OPLUS_CHARGER_NO_VINTF=1` (test-only).
    pub skip_vintf_stability_for_test: bool,
}

impl Default for ChargerConfig {
    fn default() -> Self {
        Self {
            sysfs_root: PathBuf::from("/"),
            service_instance: "default".to_string(),
            allow_bypass_via_input_suspend: false,
            fast_charge_ui_policy: FastChargeUiPolicy::HonestStandard,
            device_max_power_w: 67,
            debug_logging: false,
            skip_vintf_stability_for_test: false,
        }
    }
}

impl ChargerConfig {
    /// Builds configuration from process environment variables with safe defaults.
    pub fn from_env() -> Self {
        let mut cfg = Self::default();
        if let Ok(v) = std::env::var("OPLUS_CHARGER_SYSFS_ROOT") {
            if !v.trim().is_empty() {
                cfg.sysfs_root = PathBuf::from(v);
            }
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_INSTANCE") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                cfg.service_instance = trimmed.trim_start_matches('/').to_string();
            }
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_ALLOW_BYPASS") {
            cfg.allow_bypass_via_input_suspend = matches!(v.trim(), "1" | "true" | "TRUE");
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_UI_POLICY") {
            cfg.fast_charge_ui_policy = FastChargeUiPolicy::parse(&v);
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_DEVICE_MAX_W") {
            if let Ok(watts) = v.trim().parse::<i32>() {
                if (5..=240).contains(&watts) {
                    cfg.device_max_power_w = watts;
                }
            }
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_DEBUG") {
            cfg.debug_logging = matches!(v.trim(), "1" | "true" | "TRUE");
        }
        if let Ok(v) = std::env::var("OPLUS_CHARGER_NO_VINTF") {
            cfg.skip_vintf_stability_for_test = matches!(v.trim(), "1" | "true" | "TRUE");
        }
        cfg
    }

    /// Convenience constructor for host tests targeting a temporary sysfs root.
    pub fn with_sysfs_root(sysfs_root: PathBuf) -> Self {
        Self {
            sysfs_root,
            ..Self::default()
        }
    }

    /// Full service name passed to `AServiceManager_addService`.
    pub fn service_fqname(&self, descriptor: &str) -> String {
        format!("{descriptor}/{}", self.service_instance)
    }
}
