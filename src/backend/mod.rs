//! Backend trait decoupling Layer B (adapter) from Layer C (Xiaomi sysfs hardware).

pub mod xiaomi;

use crate::error::BackendError;

pub use xiaomi::XiaomiEmeraldBackend;

/// Startup summary of probed sysfs nodes on the host or target device.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapabilityReport {
    pub present_nodes: Vec<&'static str>,
    pub missing_nodes: Vec<&'static str>,
}

/// Hardware abstraction for reading and controlling Xiaomi `emerald` charging nodes.
pub trait ChargerBackend: Send + Sync {
    /// Probes all known nodes and reports availability without failing startup.
    fn probe_capabilities(&self) -> CapabilityReport;

    // --- Battery state ---
    fn battery_status(&self) -> Result<String, BackendError>;
    fn battery_capacity(&self) -> Result<i32, BackendError>;
    fn battery_temp(&self) -> Result<i32, BackendError>;
    fn battery_voltage_raw(&self) -> Result<i64, BackendError>;
    fn battery_current_raw(&self) -> Result<i64, BackendError>;
    fn battery_cycle_count(&self) -> Result<i32, BackendError>;
    fn battery_charge_full_raw(&self) -> Result<i64, BackendError>;
    fn battery_charge_now_raw(&self) -> Result<i64, BackendError>;
    fn battery_authentic(&self) -> Result<i32, BackendError>;
    fn battery_soh(&self) -> Result<i32, BackendError>;
    fn battery_soc_decimal(&self) -> Result<i32, BackendError>;
    fn battery_serial_number(&self) -> Result<String, BackendError>;
    fn battery_technology(&self) -> Result<String, BackendError>;

    // --- USB / AC / Fast Charge ---
    fn usb_online(&self) -> Result<i32, BackendError>;
    fn ac_online(&self) -> Result<i32, BackendError>;
    fn ac_type(&self) -> Result<String, BackendError>;
    fn usb_real_type(&self) -> Result<String, BackendError>;
    fn usb_voltage_raw(&self) -> Result<i64, BackendError>;
    fn usb_input_current_raw(&self) -> Result<i64, BackendError>;
    fn quick_charge_type(&self) -> Result<i32, BackendError>;
    fn pd_apdo_max(&self) -> Result<i32, BackendError>;
    fn charging_power_max(&self) -> Result<i32, BackendError>;
    fn fastcharge_mode(&self) -> Result<i32, BackendError>;
    fn typec_orientation(&self) -> Result<i32, BackendError>;
    fn otg_online(&self) -> Result<i32, BackendError>;
    fn otg_switch(&self) -> Result<i32, BackendError>;
    fn set_otg_switch(&self, enable: bool) -> Result<(), BackendError>;

    // --- Charging & Thermal Control ---
    fn input_suspend(&self) -> Result<i32, BackendError>;
    fn set_input_suspend(&self, suspend: bool) -> Result<(), BackendError>;
    fn cool_mode(&self) -> Result<i32, BackendError>;
    fn set_cool_mode(&self, value: i32) -> Result<(), BackendError>;
    fn charge_control_limit(&self) -> Result<i32, BackendError>;
    fn smart_chg(&self) -> Result<i32, BackendError>;
    fn set_smart_chg(&self, value: &str) -> Result<(), BackendError>;
    fn night_charging(&self) -> Result<i32, BackendError>;
    fn set_night_charging(&self, enable: bool) -> Result<(), BackendError>;
    fn gsm_call_state(&self) -> Result<i32, BackendError>;
    fn set_gsm_call_state(&self, value: &str) -> Result<(), BackendError>;

    // --- Availability helpers for capability discovery ---
    fn has_input_suspend(&self) -> bool;
    fn has_smart_chg(&self) -> bool;
    fn has_night_charging(&self) -> bool;
    fn has_cool_mode(&self) -> bool;
}
