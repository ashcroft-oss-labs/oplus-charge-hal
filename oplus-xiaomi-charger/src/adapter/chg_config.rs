//! `ChgFuncFlag` multiplexed operations (`getChgConfig` #128 / `setChgConfig` #127).

use crate::adapter::fastcharge::OplusFastChgTier;
use crate::adapter::OplusChargerAdapter;
use crate::aidl::chg_func_flag as f;
use crate::backend::ChargerBackend;
use crate::error::K_WRITE_ERROR;

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// Returns `true` ONLY for flags backed by verified emerald nodes / policy.
    pub fn is_flag_supported(&self, flag: i32) -> bool {
        match flag {
            f::GET_UI_CHG_ICON_TYPE
            | f::GET_UI_POWER_VALUE
            | f::GET_DEVICE_POWER_VALUE
            | f::GET_ADAPTER_POWER_VALUE
            | f::GET_CPA_POWER_VALUE
            | f::GET_BATTERY_STATUS_PM_VBAT
            | f::GET_PSY_UI_CYCLE_COUNT
            | f::GET_PSY_BATT_GAUGE_TYPE
            | f::GET_BATTERY_SEC_IC_TEST_STATUS
            | f::GET_CHARGER_INFO
            | f::GET_CHARGER_INFO_UPDATE
            | f::CHECK_FLAG_SUPPORT => true,
            f::SET_CHG_UP_LIMIT_VALUE => self.backend.has_smart_chg(),
            f::SET_CHG_UP_LIMIT_STATE => {
                self.backend.has_smart_chg() || self.backend.has_night_charging()
            }
            f::GET_CHG_BYPASS_STATUS | f::SET_CHG_BYPASS => {
                self.config.allow_bypass_via_input_suspend && self.backend.has_input_suspend()
            }
            _ => false,
        }
    }

    /// `getChgConfig(ChgFuncFlag, String, int) -> String` (#128)
    pub fn get_chg_config(&self, flag: i32, param: &str, extra: i32) -> String {
        match flag {
            f::GET_UI_CHG_ICON_TYPE => {
                let s = self.snapshot_adapter();
                match s.fast_tier {
                    OplusFastChgTier::SuperVooc => "3".to_string(),
                    OplusFastChgTier::Vooc => "2".to_string(),
                    OplusFastChgTier::NormalFast => "1".to_string(),
                    OplusFastChgTier::None => "0".to_string(),
                }
            }
            f::GET_UI_POWER_VALUE | f::GET_ADAPTER_POWER_VALUE => {
                self.snapshot_adapter().power_max_w.to_string()
            }
            f::GET_DEVICE_POWER_VALUE => self.config.device_max_power_w.to_string(),
            f::GET_CPA_POWER_VALUE => {
                let s = self.snapshot_adapter();
                let w = if s.apdo_max_w > 0 {
                    s.apdo_max_w
                } else {
                    s.power_max_w
                };
                w.to_string()
            }
            f::GET_BATTERY_STATUS_PM_VBAT => self.get_battery_voltage_now().to_string(),
            f::GET_PSY_UI_CYCLE_COUNT => self.get_psy_battery_cc().to_string(),
            f::GET_BATTERY_TYPE => self.backend.battery_technology().unwrap_or_default(),
            f::GET_PSY_BATT_GAUGE_TYPE => "mt6358-gauge".to_string(),
            f::GET_CHG_BYPASS_STATUS => {
                if !self.config.allow_bypass_via_input_suspend {
                    return "0".to_string();
                }
                match self.backend.input_suspend() {
                    Ok(1) => "1".to_string(),
                    _ => "0".to_string(),
                }
            }
            f::GET_BATTERY_SEC_IC_TEST_STATUS => match self.backend.battery_authentic() {
                Ok(v) => v.to_string(),
                Err(_) => "0".to_string(),
            },
            f::GET_CHARGER_INFO | f::GET_CHARGER_INFO_UPDATE => self.query_charge_info(),
            f::CHECK_FLAG_SUPPORT => {
                let queried = param.trim().parse::<i32>().unwrap_or(extra);
                if self.is_flag_supported(queried) {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            _ => String::new(),
        }
    }

    /// `setChgConfig(ChgFuncFlag, String, int) -> int` (#127)
    pub fn set_chg_config(&self, flag: i32, param: &str, _extra: i32) -> i32 {
        match flag {
            f::SET_CHG_UP_LIMIT_VALUE => {
                let trimmed = param.trim();
                if trimmed.parse::<i32>().is_err() {
                    return K_WRITE_ERROR;
                }
                match self.backend.set_smart_chg(trimmed) {
                    Ok(()) => 0,
                    Err(e) => e.to_write_sentinel(),
                }
            }
            f::SET_CHG_UP_LIMIT_STATE => match param.trim() {
                "0" => self
                    .backend
                    .set_night_charging(false)
                    .map(|_| 0)
                    .unwrap_or(K_WRITE_ERROR),
                "1" => self
                    .backend
                    .set_night_charging(true)
                    .map(|_| 0)
                    .unwrap_or(K_WRITE_ERROR),
                _ => K_WRITE_ERROR,
            },
            f::SET_CHG_BYPASS => {
                if !self.config.allow_bypass_via_input_suspend {
                    return K_WRITE_ERROR;
                }
                let enable_bypass = match param.trim() {
                    "1" => true,
                    "0" => false,
                    _ => return K_WRITE_ERROR,
                };
                match self.backend.set_input_suspend(enable_bypass) {
                    Ok(()) => 0,
                    Err(e) => e.to_write_sentinel(),
                }
            }
            _ => K_WRITE_ERROR,
        }
    }
}
