//! Charging control adapters with strict input validation and polarity safety.

use crate::adapter::OplusChargerAdapter;
use crate::backend::ChargerBackend;
use crate::error::K_WRITE_ERROR;

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// `setPsyMmiChgEn(String)` (#90)
    ///
    /// OPlus polarity: `"1"` = enable charging, `"0"` = disable charging.
    /// Xiaomi `battery/input_suspend`: `"0"` = charging active, `"1"` = input suspended.
    /// Must invert `"1" -> suspend=false ("0")` and `"0" -> suspend=true ("1")`.
    pub fn set_psy_mmi_chg_en(&self, value: &str) -> i32 {
        let suspend = match value.trim() {
            "1" => false,
            "0" => true,
            _ => return K_WRITE_ERROR,
        };
        match self.backend.set_input_suspend(suspend) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `getChargerCoolDown()` (#18)
    pub fn get_charger_cool_down(&self) -> i32 {
        match self.backend.cool_mode() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `setChargerCoolDown(String)` (#82)
    pub fn set_charger_cool_down(&self, value: &str) -> i32 {
        let parsed = match value.trim().parse::<i32>() {
            Ok(v) if (0..=100).contains(&v) => v,
            _ => return K_WRITE_ERROR,
        };
        match self.backend.set_cool_mode(parsed) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `setSmartCoolDown(int, int, String)` (#95)
    pub fn set_smart_cool_down(&self, _level: i32, _scene: i32, value: &str) -> i32 {
        self.set_charger_cool_down(value)
    }

    /// `getPsyOtgSwitch()` (#44)
    pub fn get_psy_otg_switch(&self) -> i32 {
        match self.backend.otg_switch() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `setPsyOtgSwitch(String)` (#91)
    pub fn set_psy_otg_switch(&self, value: &str) -> i32 {
        let enable = match value.trim() {
            "1" => true,
            "0" => false,
            _ => return K_WRITE_ERROR,
        };
        match self.backend.set_otg_switch(enable) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `getSmartChgMode()` (#57)
    pub fn get_smart_chg_mode(&self) -> i32 {
        match self.backend.smart_chg() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `setSmartChgMode(String)` (#94)
    pub fn set_smart_chg_mode(&self, value: &str) -> i32 {
        let trimmed = value.trim();
        if trimmed.parse::<i32>().is_err() {
            return K_WRITE_ERROR;
        }
        match self.backend.set_smart_chg(trimmed) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `setPsySlowChgEn(String)` (#119) -> `battery/night_charging`.
    pub fn set_psy_slow_chg_en(&self, value: &str) -> i32 {
        let enable = match value.trim() {
            "1" => true,
            "0" => false,
            _ => return K_WRITE_ERROR,
        };
        match self.backend.set_night_charging(enable) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `nightstandby(int)` (#77)
    pub fn nightstandby(&self, mode: i32) -> i32 {
        let enable = match mode {
            0 => false,
            1 => true,
            _ => return K_WRITE_ERROR,
        };
        match self.backend.set_night_charging(enable) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `getChargingModeInGsmCall()` (#122)
    pub fn get_charging_mode_in_gsm_call(&self) -> i32 {
        match self.backend.gsm_call_state() {
            Ok(v) => v,
            Err(e) => e.to_read_sentinel(),
        }
    }

    /// `setChargingModeInGsmCall(String)` (#123)
    pub fn set_charging_mode_in_gsm_call(&self, value: &str) -> i32 {
        let trimmed = value.trim();
        if trimmed != "0" && trimmed != "1" {
            return K_WRITE_ERROR;
        }
        match self.backend.set_gsm_call_state(trimmed) {
            Ok(()) => 0,
            Err(e) => e.to_write_sentinel(),
        }
    }

    /// `setShipMode(String)` (#93) — explicitly unsupported for safety.
    /// Xiaomi `shipmode_count_reset` only resets a counter and is NOT ship mode.
    pub fn set_ship_mode(&self, _value: &str) -> i32 {
        K_WRITE_ERROR
    }
}
