//! Formats OPlus `queryChargeInfo()` multi-line `key=value\n` telemetry string.

use std::fmt::Write;

use crate::adapter::OplusChargerAdapter;
use crate::backend::ChargerBackend;

fn map_battery_status_code(status: &str) -> i32 {
    match status.trim() {
        "Charging" => 2,
        "Discharging" => 3,
        "Not charging" => 4,
        "Full" => 5,
        _ => 1,
    }
}

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// `queryChargeInfo()` (#79)
    ///
    /// Emits `key=value\n` lines matching the keys observed in `Charger::queryChargeInfo` (`0x1564f8`).
    pub fn query_charge_info(&self) -> String {
        let mut out = String::with_capacity(512);
        let cap = self.get_psy_battery_level();
        let vbat = self.get_battery_voltage_now();
        let temp = self.get_psy_battery_temp();
        let ibat = self.get_psy_battery_current_now();
        let status_str = self.get_psy_battery_status();
        let status_code = map_battery_status_code(&status_str);
        let usb_in = self.get_usb_input_current_now();
        let auth = self.get_batt_authenticate();
        let tech = self.get_psy_charge_tech();
        let fast_type = self.get_psy_fast_chg_type();
        let pps_ing = self.get_batt_pps_chg_ing();
        let pps_pwr = self.get_batt_pps_chg_power();
        let usb_on = if self.get_psy_usb_online() == 1 {
            "true"
        } else {
            "false"
        };
        let ac_on = if self.get_psy_ac_online() == 1 {
            "true"
        } else {
            "false"
        };
        let snap = self.snapshot_adapter();
        let uisoh = self.get_ui_soh_value();

        let _ = writeln!(out, "battery_capacity={cap}");
        let _ = writeln!(out, "battery_voltage_now={vbat}");
        let _ = writeln!(out, "battery_temp={temp}");
        let _ = writeln!(out, "battery_current_now={ibat}");
        let _ = writeln!(out, "battery_status={status_code}");
        let _ = writeln!(out, "usb_input_current_now={usb_in}");
        let _ = writeln!(out, "battery_authenticate={auth}");
        let _ = writeln!(out, "battery_charge_technology={tech}");
        let _ = writeln!(out, "usb_fast_chg_type={fast_type}");
        let _ = writeln!(out, "battery_ppschg_ing={pps_ing}");
        let _ = writeln!(out, "battery_ppschg_power={pps_pwr}");
        let _ = writeln!(out, "chargerUSBOnline={usb_on}");
        let _ = writeln!(out, "chargerAcOnline={ac_on}");
        let _ = writeln!(out, "chargerWirelessOnline=false");
        let _ = writeln!(out, "charger_type={}", snap.real_type);
        let _ = writeln!(out, "battery_uisoh={uisoh}");
        out
    }
}
