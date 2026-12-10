//! Xiaomi `emerald` (MT6789) userspace sysfs backend.
//!
//! Uses only canonical `/sys/class/power_supply/*` and `/sys/devices/platform/battery/*`
//! paths verified from `vendor.xiaomi.hardware.micharge@1.0-impl.so`, `init.mt6789.rc`,
//! and `vendor.xiaomi.hardware.micharge@1.0-service.rc` (avoiding QCOM-only paths and
//! fixing the 4 missing-leading-slash paths observed in the Xiaomi binary).

use std::path::PathBuf;

use crate::backend::{CapabilityReport, ChargerBackend};
use crate::error::BackendError;
use crate::sysfs::SysfsStore;

// Canonical sysfs node paths
pub const PATH_BATTERY_STATUS: &str = "/sys/class/power_supply/battery/status";
pub const PATH_BATTERY_CAPACITY: &str = "/sys/class/power_supply/battery/capacity";
pub const PATH_BATTERY_TEMP: &str = "/sys/class/power_supply/battery/temp";
pub const PATH_BATTERY_VOLTAGE_NOW: &str = "/sys/class/power_supply/battery/voltage_now";
pub const PATH_BATTERY_CURRENT_NOW: &str = "/sys/class/power_supply/battery/current_now";
pub const PATH_BATTERY_CYCLE_COUNT: &str = "/sys/class/power_supply/battery/cycle_count";
pub const PATH_BATTERY_CHARGE_FULL: &str = "/sys/class/power_supply/battery/charge_full";
pub const PATH_BATTERY_CHARGE_COUNTER: &str = "/sys/class/power_supply/battery/charge_counter";
pub const PATH_BATTERY_CHARGE_NOW: &str = "/sys/class/power_supply/battery/charge_now";
pub const PATH_BATTERY_SOC_DECIMAL: &str = "/sys/class/power_supply/battery/soc_decimal";
pub const PATH_BATTERY_CHARGE_CONTROL_LIMIT: &str =
    "/sys/class/power_supply/battery/charge_control_limit";
pub const PATH_BATTERY_INPUT_SUSPEND: &str = "/sys/class/power_supply/battery/input_suspend";
pub const PATH_BATTERY_NIGHT_CHARGING: &str = "/sys/class/power_supply/battery/night_charging";
pub const PATH_BATTERY_SMART_CHG: &str = "/sys/class/power_supply/battery/smart_chg";
pub const PATH_BATTERY_OTG_UI_SUPPORT: &str = "/sys/class/power_supply/battery/otg_ui_support";
pub const PATH_BATTERY_CC_TOGGLE: &str = "/sys/class/power_supply/battery/cc_toggle";
pub const PATH_BATTERY_SERIAL_NUMBER: &str = "/sys/class/power_supply/battery/serial_number";
pub const PATH_BATTERY_TECHNOLOGY: &str = "/sys/class/power_supply/battery/technology";

pub const PATH_BMS_AUTHENTIC: &str = "/sys/class/power_supply/bms/authentic";
pub const PATH_BMS_SOH: &str = "/sys/class/power_supply/bms/soh";
pub const PATH_BMS_SOC_DECIMAL: &str = "/sys/class/power_supply/bms/soc_decimal";
pub const PATH_BMS_FASTCHARGE_MODE: &str = "/sys/class/power_supply/bms/fastcharge_mode";

pub const PATH_USB_ONLINE: &str = "/sys/class/power_supply/usb/online";
pub const PATH_USB_REAL_TYPE: &str = "/sys/class/power_supply/usb/real_type";
pub const PATH_USB_TYPE: &str = "/sys/class/power_supply/usb/type";
pub const PATH_USB_VOLTAGE_NOW: &str = "/sys/class/power_supply/usb/voltage_now";
pub const PATH_USB_INPUT_CURRENT_NOW: &str = "/sys/class/power_supply/usb/input_current_now";
pub const PATH_USB_CURRENT_NOW: &str = "/sys/class/power_supply/usb/current_now";
pub const PATH_USB_QUICK_CHARGE_TYPE: &str = "/sys/class/power_supply/usb/quick_charge_type";
pub const PATH_USB_APDO_MAX: &str = "/sys/class/power_supply/usb/apdo_max";
pub const PATH_USB_POWER_MAX: &str = "/sys/class/power_supply/usb/power_max";
pub const PATH_USB_OTG_SWITCH: &str = "/sys/class/power_supply/usb/otg_switch";
pub const PATH_USB_TYPEC_ORIENTATION: &str = "/sys/class/power_supply/usb/typec_cc_orientation";

pub const PATH_AC_ONLINE: &str = "/sys/class/power_supply/ac/online";
pub const PATH_AC_TYPE: &str = "/sys/class/power_supply/ac/type";
pub const PATH_MAIN_COOL_MODE: &str = "/sys/class/power_supply/main/cool_mode";
pub const PATH_OTG_ONLINE: &str = "/sys/class/power_supply/otg/online";
pub const PATH_GSM_CALL_STATE: &str = "/sys/devices/platform/battery/Charging_CallState";

const ALL_PROBED_PATHS: &[&str] = &[
    PATH_BATTERY_STATUS,
    PATH_BATTERY_CAPACITY,
    PATH_BATTERY_TEMP,
    PATH_BATTERY_VOLTAGE_NOW,
    PATH_BATTERY_CURRENT_NOW,
    PATH_BATTERY_CYCLE_COUNT,
    PATH_BATTERY_CHARGE_FULL,
    PATH_BATTERY_CHARGE_COUNTER,
    PATH_BATTERY_CHARGE_NOW,
    PATH_BATTERY_SOC_DECIMAL,
    PATH_BATTERY_CHARGE_CONTROL_LIMIT,
    PATH_BATTERY_INPUT_SUSPEND,
    PATH_BATTERY_NIGHT_CHARGING,
    PATH_BATTERY_SMART_CHG,
    PATH_BATTERY_OTG_UI_SUPPORT,
    PATH_BATTERY_CC_TOGGLE,
    PATH_BATTERY_SERIAL_NUMBER,
    PATH_BATTERY_TECHNOLOGY,
    PATH_BMS_AUTHENTIC,
    PATH_BMS_SOH,
    PATH_BMS_SOC_DECIMAL,
    PATH_BMS_FASTCHARGE_MODE,
    PATH_USB_ONLINE,
    PATH_USB_REAL_TYPE,
    PATH_USB_TYPE,
    PATH_USB_VOLTAGE_NOW,
    PATH_USB_INPUT_CURRENT_NOW,
    PATH_USB_CURRENT_NOW,
    PATH_USB_QUICK_CHARGE_TYPE,
    PATH_USB_APDO_MAX,
    PATH_USB_POWER_MAX,
    PATH_USB_OTG_SWITCH,
    PATH_USB_TYPEC_ORIENTATION,
    PATH_AC_ONLINE,
    PATH_AC_TYPE,
    PATH_MAIN_COOL_MODE,
    PATH_OTG_ONLINE,
    PATH_GSM_CALL_STATE,
];

const WRITABLE_ALLOWLIST: &[&str] = &[
    PATH_BATTERY_INPUT_SUSPEND,
    PATH_MAIN_COOL_MODE,
    PATH_BATTERY_SMART_CHG,
    PATH_BATTERY_NIGHT_CHARGING,
    PATH_USB_OTG_SWITCH,
    PATH_BATTERY_CC_TOGGLE,
    PATH_GSM_CALL_STATE,
];

/// Sysfs-backed Xiaomi `emerald` hardware backend.
#[derive(Debug, Clone)]
pub struct XiaomiEmeraldBackend {
    store: SysfsStore,
}

impl XiaomiEmeraldBackend {
    /// Creates a backend targeting `sysfs_root` (usually `"/"` on Android).
    pub fn new(sysfs_root: PathBuf) -> Self {
        Self {
            store: SysfsStore::new(sysfs_root, WRITABLE_ALLOWLIST.to_vec()),
        }
    }

    /// Exposes the underlying `SysfsStore` for diagnostic inspection.
    pub fn store(&self) -> &SysfsStore {
        &self.store
    }

    fn read_first_i64(&self, paths: &[&str]) -> Result<i64, BackendError> {
        let mut last_err = BackendError::NotFound("no candidate paths".to_string());
        for p in paths {
            match self.store.read_i64(p) {
                Ok(v) => return Ok(v),
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }

    fn read_first_i32(&self, paths: &[&str]) -> Result<i32, BackendError> {
        let mut last_err = BackendError::NotFound("no candidate paths".to_string());
        for p in paths {
            match self.store.read_i32(p) {
                Ok(v) => return Ok(v),
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }

    fn read_first_string(&self, paths: &[&str]) -> Result<String, BackendError> {
        let mut last_err = BackendError::NotFound("no candidate paths".to_string());
        for p in paths {
            match self.store.read_string(p) {
                Ok(v) if !v.is_empty() => return Ok(v),
                Ok(_) => last_err = BackendError::InvalidData(format!("empty value at {p}")),
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }
}

impl ChargerBackend for XiaomiEmeraldBackend {
    fn probe_capabilities(&self) -> CapabilityReport {
        let mut report = CapabilityReport::default();
        for &path in ALL_PROBED_PATHS {
            if self.store.exists(path) {
                report.present_nodes.push(path);
            } else {
                report.missing_nodes.push(path);
            }
        }
        report
    }

    fn battery_status(&self) -> Result<String, BackendError> {
        self.store.read_string(PATH_BATTERY_STATUS)
    }

    fn battery_capacity(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_CAPACITY)
    }

    fn battery_temp(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_TEMP)
    }

    fn battery_voltage_raw(&self) -> Result<i64, BackendError> {
        self.store.read_i64(PATH_BATTERY_VOLTAGE_NOW)
    }

    fn battery_current_raw(&self) -> Result<i64, BackendError> {
        self.store.read_i64(PATH_BATTERY_CURRENT_NOW)
    }

    fn battery_cycle_count(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_CYCLE_COUNT)
    }

    fn battery_charge_full_raw(&self) -> Result<i64, BackendError> {
        self.store.read_i64(PATH_BATTERY_CHARGE_FULL)
    }

    fn battery_charge_now_raw(&self) -> Result<i64, BackendError> {
        self.read_first_i64(&[PATH_BATTERY_CHARGE_NOW, PATH_BATTERY_CHARGE_COUNTER])
    }

    fn battery_authentic(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BMS_AUTHENTIC)
    }

    fn battery_soh(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BMS_SOH)
    }

    fn battery_soc_decimal(&self) -> Result<i32, BackendError> {
        let batt = self.store.read_i32(PATH_BATTERY_SOC_DECIMAL);
        let bms = self.store.read_i32(PATH_BMS_SOC_DECIMAL);
        match (batt, bms) {
            (Ok(v), _) if v > 0 => Ok(v),
            (_, Ok(v)) if v > 0 => Ok(v),
            (Ok(v), _) => Ok(v),
            (_, Ok(v)) => Ok(v),
            (Err(e), Err(_)) => Err(e),
        }
    }

    fn battery_serial_number(&self) -> Result<String, BackendError> {
        self.store.read_string(PATH_BATTERY_SERIAL_NUMBER)
    }

    fn battery_technology(&self) -> Result<String, BackendError> {
        self.store.read_string(PATH_BATTERY_TECHNOLOGY)
    }

    fn usb_online(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_USB_ONLINE)
    }

    fn ac_online(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_AC_ONLINE)
    }

    fn ac_type(&self) -> Result<String, BackendError> {
        self.read_first_string(&[PATH_AC_TYPE, PATH_USB_REAL_TYPE, PATH_USB_TYPE])
    }

    fn usb_real_type(&self) -> Result<String, BackendError> {
        self.read_first_string(&[PATH_USB_REAL_TYPE, PATH_USB_TYPE])
    }

    fn usb_voltage_raw(&self) -> Result<i64, BackendError> {
        self.store.read_i64(PATH_USB_VOLTAGE_NOW)
    }

    fn usb_input_current_raw(&self) -> Result<i64, BackendError> {
        self.read_first_i64(&[PATH_USB_INPUT_CURRENT_NOW, PATH_USB_CURRENT_NOW])
    }

    fn quick_charge_type(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_USB_QUICK_CHARGE_TYPE)
    }

    fn pd_apdo_max(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_USB_APDO_MAX)
    }

    fn charging_power_max(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_USB_POWER_MAX)
    }

    fn fastcharge_mode(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BMS_FASTCHARGE_MODE)
    }

    fn typec_orientation(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_USB_TYPEC_ORIENTATION)
    }

    fn otg_online(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_OTG_ONLINE)
    }

    fn otg_switch(&self) -> Result<i32, BackendError> {
        self.read_first_i32(&[PATH_USB_OTG_SWITCH, PATH_BATTERY_OTG_UI_SUPPORT, PATH_BATTERY_CC_TOGGLE])
    }

    fn set_otg_switch(&self, enable: bool) -> Result<(), BackendError> {
        let val = if enable { "1" } else { "0" };
        if self.store.exists(PATH_USB_OTG_SWITCH) {
            return self.store.write_string(PATH_USB_OTG_SWITCH, val);
        }
        if self.store.exists(PATH_BATTERY_CC_TOGGLE) {
            return self.store.write_string(PATH_BATTERY_CC_TOGGLE, val);
        }
        Err(BackendError::NotFound(PATH_USB_OTG_SWITCH.to_string()))
    }

    fn input_suspend(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_INPUT_SUSPEND)
    }

    fn set_input_suspend(&self, suspend: bool) -> Result<(), BackendError> {
        self.store
            .write_string(PATH_BATTERY_INPUT_SUSPEND, if suspend { "1" } else { "0" })
    }

    fn cool_mode(&self) -> Result<i32, BackendError> {
        self.read_first_i32(&[PATH_MAIN_COOL_MODE, PATH_BATTERY_CHARGE_CONTROL_LIMIT])
    }

    fn set_cool_mode(&self, value: i32) -> Result<(), BackendError> {
        self.store
            .write_string(PATH_MAIN_COOL_MODE, &value.to_string())
    }

    fn charge_control_limit(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_CHARGE_CONTROL_LIMIT)
    }

    fn smart_chg(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_SMART_CHG)
    }

    fn set_smart_chg(&self, value: &str) -> Result<(), BackendError> {
        self.store.write_string(PATH_BATTERY_SMART_CHG, value)
    }

    fn night_charging(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_BATTERY_NIGHT_CHARGING)
    }

    fn set_night_charging(&self, enable: bool) -> Result<(), BackendError> {
        self.store
            .write_string(PATH_BATTERY_NIGHT_CHARGING, if enable { "1" } else { "0" })
    }

    fn gsm_call_state(&self) -> Result<i32, BackendError> {
        self.store.read_i32(PATH_GSM_CALL_STATE)
    }

    fn set_gsm_call_state(&self, value: &str) -> Result<(), BackendError> {
        self.store.write_string(PATH_GSM_CALL_STATE, value)
    }

    fn has_input_suspend(&self) -> bool {
        self.store.exists(PATH_BATTERY_INPUT_SUSPEND)
    }

    fn has_smart_chg(&self) -> bool {
        self.store.exists(PATH_BATTERY_SMART_CHG)
    }

    fn has_night_charging(&self) -> bool {
        self.store.exists(PATH_BATTERY_NIGHT_CHARGING)
    }

    fn has_cool_mode(&self) -> bool {
        self.store.exists(PATH_MAIN_COOL_MODE)
    }
}
