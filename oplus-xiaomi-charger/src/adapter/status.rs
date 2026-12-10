//! Battery, power supply online, current, voltage, SOH, and authentication adapters.

use crate::adapter::OplusChargerAdapter;
use crate::backend::ChargerBackend;

/// Normalizes Linux power_supply voltage (µV when > 100_000, or mV directly) to millivolts.
pub fn normalize_voltage_mv(raw: i64) -> i32 {
    if raw.abs() > 100_000 {
        (raw / 1000) as i32
    } else {
        raw as i32
    }
}

/// Normalizes Linux power_supply current (µA when |raw| > 50_000, or mA directly) to milliamps.
pub fn normalize_current_ma(raw: i64) -> i32 {
    if raw.abs() > 50_000 {
        (raw / 1000) as i32
    } else {
        raw as i32
    }
}

/// Normalizes charge capacity (µAh when > 100_000, or mAh directly) to mAh.
pub fn normalize_charge_mah(raw: i64) -> i32 {
    if raw > 100_000 {
        (raw / 1000) as i32
    } else {
        raw as i32
    }
}

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// `getPsyBatteryStatus()` (#38)
    pub fn get_psy_battery_status(&self) -> String {
        self.backend.battery_status().unwrap_or_default()
    }

    /// `getPsyBatteryLevel()` (#31)
    pub fn get_psy_battery_level(&self) -> i32 {
        match self.backend.battery_capacity() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryTemp()` (#39) — tenths of °C.
    pub fn get_psy_battery_temp(&self) -> i32 {
        match self.backend.battery_temp() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getBatteryVoltageNow()` (#12) — mV.
    pub fn get_battery_voltage_now(&self) -> i32 {
        match self.backend.battery_voltage_raw() {
            Ok(v) => normalize_voltage_mv(v),
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryCurrentNow()` (#28) — mA.
    pub fn get_psy_battery_current_now(&self) -> i32 {
        match self.backend.battery_current_raw() {
            Ok(v) => normalize_current_ma(v),
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryCC()` (#27) — cycle count.
    pub fn get_psy_battery_cc(&self) -> i32 {
        match self.backend.battery_cycle_count() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryFcc()` (#29) — full charge capacity (mAh).
    pub fn get_psy_battery_fcc(&self) -> i32 {
        match self.backend.battery_charge_full_raw() {
            Ok(v) => normalize_charge_mah(v),
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryRm()` (#35) — remaining charge capacity (mAh) if exposed.
    pub fn get_psy_battery_rm(&self) -> i32 {
        match self.backend.battery_charge_now_raw() {
            Ok(v) => normalize_charge_mah(v),
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getUIsohValue()` (#58) — battery state of health (%).
    pub fn get_ui_soh_value(&self) -> i32 {
        match self.backend.battery_soh() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getBattAuthenticate()` (#5)
    pub fn get_batt_authenticate(&self) -> i32 {
        match self.backend.battery_authentic() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyBatteryHmac()` (#30) — falls back to `bms/authentic` when present.
    pub fn get_psy_battery_hmac(&self) -> i32 {
        self.get_batt_authenticate()
    }

    /// `getPsyBatteryNotify()` (#32) — returns `0` (no fault bits) as safe fallback.
    pub fn get_psy_battery_notify(&self) -> i32 {
        0
    }

    /// `getPsyUsbOnline()` (#48)
    pub fn get_psy_usb_online(&self) -> i32 {
        match self.backend.usb_online() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyAcOnline()` (#26)
    pub fn get_psy_ac_online(&self) -> i32 {
        match self.backend.ac_online() {
            Ok(v) => v,
            Err(_) => {
                // If ac/online is absent on MTK, infer AC presence when usb is online with non-PC type.
                if self.backend.usb_online().unwrap_or(0) == 1 {
                    let rt = self.backend.usb_real_type().unwrap_or_default();
                    let upper = rt.to_ascii_uppercase();
                    if matches!(upper.as_str(), "SDP" | "USB" | "CDP" | "USB_CDP" | "NONE" | "UNKNOWN") || upper.is_empty() {
                        0
                    } else {
                        1
                    }
                } else {
                    0
                }
            }
        }
    }

    /// `getPsyUsbStatus()` (#49)
    pub fn get_psy_usb_status(&self) -> i32 {
        self.get_psy_usb_online()
    }

    /// `getPsyPcPortOnline()` (#45) — `1` when USB `real_type` is SDP/CDP, else `0`.
    pub fn get_psy_pc_port_online(&self) -> i32 {
        if self.backend.usb_online().unwrap_or(0) != 1 {
            return 0;
        }
        let rt = self.backend.usb_real_type().unwrap_or_default();
        match rt.to_ascii_uppercase().as_str() {
            "SDP" | "USB" | "CDP" | "USB_CDP" => 1,
            _ => 0,
        }
    }

    /// `getPsyOtgOnline()` (#43)
    pub fn get_psy_otg_online(&self) -> i32 {
        match self.backend.otg_online() {
            Ok(v) => v,
            Err(_) => 0,
        }
    }

    /// `getWiredOtgOnline()` (#62)
    pub fn get_wired_otg_online(&self) -> i32 {
        self.get_psy_otg_online()
    }

    /// `getPsyTypeOrientation()` (#47)
    pub fn get_psy_type_orientation(&self) -> i32 {
        match self.backend.typec_orientation() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getUsbInputCurrentNow()` (#60) — mA.
    pub fn get_usb_input_current_now(&self) -> i32 {
        match self.backend.usb_input_current_raw() {
            Ok(v) => normalize_current_ma(v),
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `getPsyInputCurrent()` (#42) — mA.
    pub fn get_psy_input_current(&self) -> i32 {
        self.get_usb_input_current_now()
    }

    /// `healthd_update_ui_soc_decimal()` (#76) — exposes `bms/soc_decimal` as string.
    pub fn healthd_update_ui_soc_decimal(&self) -> String {
        match self.backend.battery_soc_decimal() {
            Ok(v) => v.to_string(),
            Err(_) => String::new(),
        }
    }

    /// `getPsyBatterySN()` (#125)
    pub fn get_psy_battery_sn(&self) -> String {
        self.backend.battery_serial_number().unwrap_or_default()
    }

    /// `getBattGaugeInfo()` (#126) — concise summary of gauge metrics available on emerald.
    pub fn get_batt_gauge_info(&self) -> String {
        let vbat = self.get_battery_voltage_now();
        let ibat = self.get_psy_battery_current_now();
        let temp = self.get_psy_battery_temp();
        let soc = self.get_psy_battery_level();
        let cc = self.get_psy_battery_cc();
        format!("gauge=mt6358-gauge,vbat={vbat},ibat={ibat},tbat={temp},soc={soc},cc={cc}")
    }
}
