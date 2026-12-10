//! Adapter identification, wattage calculation, and fast-charge technology classification.

use crate::adapter::status::{normalize_current_ma, normalize_voltage_mv};
use crate::adapter::OplusChargerAdapter;
use crate::backend::ChargerBackend;
use crate::config::FastChargeUiPolicy;

/// OPlus `ChargeTechnology` enum values (`getPsyChargeTech` / `charge_technology`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum OplusChargeTech {
    Unknown = 0,
    Vooc = 1,
    Svooc = 2,
    Pd = 3,
    Qc = 4,
    Pps = 5,
    Ufcs = 6,
}

/// OPlus `getPsyFastChgType` return tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum OplusFastChgTier {
    None = 0,
    NormalFast = 1,
    Vooc = 2,
    SuperVooc = 3,
}

/// Normalized adapter classification snapshot derived from Xiaomi sysfs nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterSnapshot {
    pub online: bool,
    pub real_type: String,
    pub quick_charge_type: i32,
    pub fastcharge_mode: i32,
    pub apdo_max_w: i32,
    pub power_max_w: i32,
    pub tech: OplusChargeTech,
    pub fast_tier: OplusFastChgTier,
}

fn normalize_watts(raw: i32) -> i32 {
    if raw <= 0 {
        0
    } else if raw > 1000 {
        // Handle mW values if a kernel exposes milliwatts.
        raw / 1000
    } else {
        raw
    }
}

fn classify_real_type(real_type: &str, apdo_max_w: i32, qc_type: i32) -> OplusChargeTech {
    let u = real_type.trim().to_ascii_uppercase();
    if u.is_empty() || u == "NONE" || u == "UNKNOWN" {
        if qc_type >= 2 && apdo_max_w > 0 {
            OplusChargeTech::Pps
        } else if qc_type > 0 {
            OplusChargeTech::Qc
        } else {
            OplusChargeTech::Unknown
        }
    } else if u.contains("UFCS") {
        OplusChargeTech::Ufcs
    } else if u.contains("PPS") || (u.contains("PD") && (apdo_max_w > 0 || qc_type >= 3)) {
        OplusChargeTech::Pps
    } else if u.contains("PD") {
        OplusChargeTech::Pd
    } else if u.contains("HVDCP") || u.contains("QC") {
        OplusChargeTech::Qc
    } else if qc_type >= 2 && apdo_max_w > 0 {
        OplusChargeTech::Pps
    } else if qc_type > 0 {
        OplusChargeTech::Qc
    } else {
        OplusChargeTech::Unknown
    }
}

impl<B: ChargerBackend> OplusChargerAdapter<B> {
    /// Reads and classifies the currently attached wired adapter without fabricating capabilities.
    pub fn snapshot_adapter(&self) -> AdapterSnapshot {
        let usb_on = self.backend.usb_online().unwrap_or(0) == 1;
        let ac_on = self.backend.ac_online().unwrap_or(0) == 1;
        let online = usb_on || ac_on;

        if !online {
            return AdapterSnapshot {
                online: false,
                real_type: "Unknown".to_string(),
                quick_charge_type: 0,
                fastcharge_mode: 0,
                apdo_max_w: 0,
                power_max_w: 0,
                tech: OplusChargeTech::Unknown,
                fast_tier: OplusFastChgTier::None,
            };
        }

        let real_type = self.backend.usb_real_type().unwrap_or_default();
        let qc_type = self.backend.quick_charge_type().unwrap_or(0).max(0);
        let fastcharge_mode = self.backend.fastcharge_mode().unwrap_or(0).max(0);
        let apdo_max_w = normalize_watts(self.backend.pd_apdo_max().unwrap_or(0));
        let raw_power_max = normalize_watts(self.backend.charging_power_max().unwrap_or(0));

        let computed_w = if raw_power_max > 0 {
            raw_power_max
        } else if apdo_max_w > 0 {
            apdo_max_w
        } else {
            let v_mv = self
                .backend
                .usb_voltage_raw()
                .map(normalize_voltage_mv)
                .unwrap_or(0);
            let i_ma = self
                .backend
                .usb_input_current_raw()
                .map(normalize_current_ma)
                .unwrap_or(0);
            if v_mv > 0 && i_ma > 0 {
                (v_mv * i_ma) / 1_000_000
            } else {
                0
            }
        };

        let std_tech = classify_real_type(&real_type, apdo_max_w, qc_type);
        let is_fast = fastcharge_mode == 1 || qc_type > 0 || computed_w >= 18;

        let (tech, fast_tier) = match self.config.fast_charge_ui_policy {
            FastChargeUiPolicy::HonestStandard => {
                let tier = if is_fast {
                    OplusFastChgTier::NormalFast
                } else {
                    OplusFastChgTier::None
                };
                (std_tech, tier)
            }
            FastChargeUiPolicy::OplusCompatIcon => {
                if computed_w >= 45 {
                    (OplusChargeTech::Svooc, OplusFastChgTier::SuperVooc)
                } else if computed_w >= 30 || fastcharge_mode == 1 {
                    (OplusChargeTech::Vooc, OplusFastChgTier::Vooc)
                } else if is_fast {
                    (std_tech, OplusFastChgTier::NormalFast)
                } else {
                    (std_tech, OplusFastChgTier::None)
                }
            }
        };

        AdapterSnapshot {
            online,
            real_type,
            quick_charge_type: qc_type,
            fastcharge_mode,
            apdo_max_w,
            power_max_w: computed_w,
            tech,
            fast_tier,
        }
    }

    /// `getFastCharge()` (#24)
    pub fn get_fast_charge(&self) -> i32 {
        let s = self.snapshot_adapter();
        if s.online && (s.fastcharge_mode == 1 || s.quick_charge_type > 0 || s.power_max_w >= 18) {
            1
        } else {
            0
        }
    }

    /// `getPsyChargeTech()` (#40)
    pub fn get_psy_charge_tech(&self) -> i32 {
        self.snapshot_adapter().tech as i32
    }

    /// `getPsyFastChgType()` (#41)
    pub fn get_psy_fast_chg_type(&self) -> i32 {
        self.snapshot_adapter().fast_tier as i32
    }

    /// `getAcType()` (#4) — classifies attached AC/USB adapter string into OPlus integer code.
    pub fn get_ac_type(&self) -> i32 {
        let s = self.snapshot_adapter();
        if !s.online {
            return 0;
        }
        let u = s.real_type.trim().to_ascii_uppercase();
        if u.is_empty() || u == "NONE" || u == "UNKNOWN" {
            return 0;
        }
        if u.contains("PD") || u.contains("PPS") {
            3
        } else if u.contains("HVDCP") || u.contains("QC") {
            4
        } else if u.contains("DCP") || self.get_psy_ac_online() == 1 {
            1
        } else if u.contains("CDP") {
            2
        } else {
            0
        }
    }

    /// `getUsbPrimalType()` (#61)
    pub fn get_usb_primal_type(&self) -> i32 {
        let s = self.snapshot_adapter();
        if !s.online {
            return 0;
        }
        let u = s.real_type.trim().to_ascii_uppercase();
        if u.is_empty() || u == "NONE" || u == "UNKNOWN" {
            return 0;
        }
        if u.contains("SDP") || u == "USB" {
            1
        } else if u.contains("CDP") {
            2
        } else if u.contains("DCP") {
            3
        } else if u.contains("PPS") {
            5
        } else if u.contains("PD") {
            4
        } else if u.contains("HVDCP") || u.contains("QC") {
            6
        } else {
            0
        }
    }

    /// `getBattVoocChgIng()` (#11)
    pub fn get_batt_vooc_chg_ing(&self) -> i32 {
        let s = self.snapshot_adapter();
        match self.config.fast_charge_ui_policy {
            FastChargeUiPolicy::HonestStandard => 0,
            FastChargeUiPolicy::OplusCompatIcon => match s.fast_tier {
                OplusFastChgTier::Vooc | OplusFastChgTier::SuperVooc => 1,
                _ => 0,
            },
        }
    }

    /// `getBattPPSChgIng()` (#6)
    pub fn get_batt_pps_chg_ing(&self) -> i32 {
        let s = self.snapshot_adapter();
        if s.online && (s.tech == OplusChargeTech::Pps || s.apdo_max_w > 0) {
            1
        } else {
            0
        }
    }

    /// `getBattPPSChgPower()` (#7)
    pub fn get_batt_pps_chg_power(&self) -> i32 {
        let s = self.snapshot_adapter();
        if s.apdo_max_w > 0 {
            s.apdo_max_w
        } else if s.online && s.tech == OplusChargeTech::Pps {
            s.power_max_w
        } else {
            0
        }
    }
}
