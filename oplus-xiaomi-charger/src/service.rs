//! Layer A: AIDL V12 transaction dispatcher (`1..=134`, `0x00fffffe`, `0x00ffffff`).

use std::fmt::Write;

use crate::adapter::OplusChargerAdapter;
use crate::aidl::{
    write_testkit_result, ParcelReader, ParcelWriter, INTERFACE_HASH, INTERFACE_VERSION,
    TX_GET_INTERFACE_HASH, TX_GET_INTERFACE_VERSION,
};
use crate::backend::ChargerBackend;
use crate::error::{STATUS_BAD_VALUE, STATUS_OK, STATUS_UNKNOWN_TRANSACTION};

fn reply_i32<W: ParcelWriter>(out_p: &mut W, value: i32) -> i32 {
    if out_p.write_status_ok() && out_p.write_i32(value) {
        STATUS_OK
    } else {
        STATUS_BAD_VALUE
    }
}

fn reply_string<W: ParcelWriter>(out_p: &mut W, value: &str) -> i32 {
    if out_p.write_status_ok() && out_p.write_string(value) {
        STATUS_OK
    } else {
        STATUS_BAD_VALUE
    }
}

/// Dispatches an incoming `ICharger` V12 transaction by exact AIDL transaction code.
pub fn dispatch<B: ChargerBackend, R: ParcelReader, W: ParcelWriter>(
    adapter: &OplusChargerAdapter<B>,
    code: u32,
    in_p: &R,
    out_p: &mut W,
) -> i32 {
    match code {
        // --- Reserved @VintfStability transactions ---
        TX_GET_INTERFACE_VERSION => reply_i32(out_p, INTERFACE_VERSION),
        TX_GET_INTERFACE_HASH => reply_string(out_p, INTERFACE_HASH),

        // --- ICharger V12 methods 1..=134 (strictly ordered to match V12-ndk.so) ---
        // 1: VolDividerIcWorkModeSet(String) -> int
        1 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 2: chgExchangeMesgInit() -> int
        2 => reply_i32(out_p, adapter.unsupported_write_i32()),
        // 3: chgExchangeSohMesgInit() -> int
        3 => reply_i32(out_p, adapter.unsupported_write_i32()),
        // 4: getAcType() -> int
        4 => reply_i32(out_p, adapter.get_ac_type()),
        // 5: getBattAuthenticate() -> int
        5 => reply_i32(out_p, adapter.get_batt_authenticate()),
        // 6: getBattPPSChgIng() -> int
        6 => reply_i32(out_p, adapter.get_batt_pps_chg_ing()),
        // 7: getBattPPSChgPower() -> int
        7 => reply_i32(out_p, adapter.get_batt_pps_chg_power()),
        // 8: getBattParamNoplug() -> String
        8 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 9: getBattShortIcOtpStatus() -> int
        9 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 10: getBattSubCurrent() -> int
        10 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 11: getBattVoocChgIng() -> int
        11 => reply_i32(out_p, adapter.get_batt_vooc_chg_ing()),
        // 12: getBatteryVoltageNow() -> int
        12 => reply_i32(out_p, adapter.get_battery_voltage_now()),
        // 13: getBccCsvData() -> String
        13 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 14: getBccExpStatus() -> int
        14 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 15: getBmsHeatingRunningStatus() -> String
        15 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 16: getBmsHeatingStatus() -> int
        16 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 17: getChargerControl() -> String
        17 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 18: getChargerCoolDown() -> int
        18 => reply_i32(out_p, adapter.get_charger_cool_down()),
        // 19: getChargerCriticalLog() -> int
        19 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 20: getChargerIdVolt() -> int
        20 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 21: getChargerLog() -> int
        21 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 22: getCustomSelectChgMode() -> int
        22 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 23: getDevinfoFastchg() -> String
        23 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 24: getFastCharge() -> int
        24 => reply_i32(out_p, adapter.get_fast_charge()),
        // 25: getParallelChgMosTestResult() -> int
        25 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 26: getPsyAcOnline() -> int
        26 => reply_i32(out_p, adapter.get_psy_ac_online()),
        // 27: getPsyBatteryCC() -> int
        27 => reply_i32(out_p, adapter.get_psy_battery_cc()),
        // 28: getPsyBatteryCurrentNow() -> int
        28 => reply_i32(out_p, adapter.get_psy_battery_current_now()),
        // 29: getPsyBatteryFcc() -> int
        29 => reply_i32(out_p, adapter.get_psy_battery_fcc()),
        // 30: getPsyBatteryHmac() -> int
        30 => reply_i32(out_p, adapter.get_psy_battery_hmac()),
        // 31: getPsyBatteryLevel() -> int
        31 => reply_i32(out_p, adapter.get_psy_battery_level()),
        // 32: getPsyBatteryNotify() -> int
        32 => reply_i32(out_p, adapter.get_psy_battery_notify()),
        // 33: getPsyBatteryPchg() -> int
        33 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 34: getPsyBatteryPchgResetCount() -> int
        34 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 35: getPsyBatteryRm() -> int
        35 => reply_i32(out_p, adapter.get_psy_battery_rm()),
        // 36: getPsyBatteryShortFeature() -> int
        36 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 37: getPsyBatteryShortStatus() -> int
        37 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 38: getPsyBatteryStatus() -> String
        38 => reply_string(out_p, &adapter.get_psy_battery_status()),
        // 39: getPsyBatteryTemp() -> int
        39 => reply_i32(out_p, adapter.get_psy_battery_temp()),
        // 40: getPsyChargeTech() -> int
        40 => reply_i32(out_p, adapter.get_psy_charge_tech()),
        // 41: getPsyFastChgType() -> int
        41 => reply_i32(out_p, adapter.get_psy_fast_chg_type()),
        // 42: getPsyInputCurrent() -> int
        42 => reply_i32(out_p, adapter.get_psy_input_current()),
        // 43: getPsyOtgOnline() -> int
        43 => reply_i32(out_p, adapter.get_psy_otg_online()),
        // 44: getPsyOtgSwitch() -> int
        44 => reply_i32(out_p, adapter.get_psy_otg_switch()),
        // 45: getPsyPcPortOnline() -> int
        45 => reply_i32(out_p, adapter.get_psy_pc_port_online()),
        // 46: getPsyQGVbatDeviation() -> int
        46 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 47: getPsyTypeOrientation() -> int
        47 => reply_i32(out_p, adapter.get_psy_type_orientation()),
        // 48: getPsyUsbOnline() -> int
        48 => reply_i32(out_p, adapter.get_psy_usb_online()),
        // 49: getPsyUsbStatus() -> int
        49 => reply_i32(out_p, adapter.get_psy_usb_status()),
        // 50: getPsyWirelessRX() -> String
        50 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 51: getPsyWirelessRxVersion() -> String
        51 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 52: getPsyWirelessTX() -> String
        52 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 53: getPsyWirelessTxVersion() -> String
        53 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 54: getQgVbatDeviation() -> int
        54 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 55: getQuickModeGain() -> String
        55 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 56: getReserveSocDebug() -> String
        56 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 57: getSmartChgMode() -> int
        57 => reply_i32(out_p, adapter.get_smart_chg_mode()),
        // 58: getUIsohValue() -> int
        58 => reply_i32(out_p, adapter.get_ui_soh_value()),
        // 59: getUisohDebugParameterInfo() -> String
        59 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 60: getUsbInputCurrentNow() -> int
        60 => reply_i32(out_p, adapter.get_usb_input_current_now()),
        // 61: getUsbPrimalType() -> int
        61 => reply_i32(out_p, adapter.get_usb_primal_type()),
        // 62: getWiredOtgOnline() -> int
        62 => reply_i32(out_p, adapter.get_wired_otg_online()),
        // 63..=75: wireless getters (absent hardware on emerald)
        63 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessAdapterPower
        64 => reply_i32(out_p, adapter.unsupported_read_i32()), // getWirelessCapacity
        65 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessChargePumpEn
        66 => reply_i32(out_p, adapter.unsupported_read_i32()), // getWirelessCurrentNow
        67 => reply_string(out_p, &adapter.unsupported_empty_string()), // getWirelessDeviated
        68 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessOnline
        69 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessPenPresent
        70 => reply_i32(out_p, adapter.unsupported_read_i32()), // getWirelessPtmcId
        71 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessRXEnable
        72 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessRealType
        73 => reply_string(out_p, &adapter.unsupported_empty_string()), // getWirelessTXEnable
        74 => reply_i32(out_p, adapter.unsupported_zero_i32()), // getWirelessUserSleepMode
        75 => reply_i32(out_p, adapter.unsupported_read_i32()), // getWirelessVoltageNow
        // 76: healthd_update_ui_soc_decimal() -> String
        76 => reply_string(out_p, &adapter.healthd_update_ui_soc_decimal()),
        // 77: nightstandby(int) -> int
        77 => {
            let Ok(mode) = in_p.read_i32() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.nightstandby(mode))
        }
        // 78: notifyScreenStatus(int) -> int
        78 => {
            let Ok(status) = in_p.read_i32() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.notify_screen_status(status))
        }
        // 79: queryChargeInfo() -> String
        79 => reply_string(out_p, &adapter.query_charge_info()),
        // 80: setChargeEMMode(String) -> int
        80 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 81: setChargerControl(String) -> int
        81 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 82: setChargerCoolDown(String) -> int
        82 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_charger_cool_down(&val))
        }
        // 83..=86: unsupported string setters
        83..=86 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 87: setChgStatusToBcc(int) -> int
        87 => {
            if in_p.read_i32().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 88: setCustomSelectChgMode(int, bool) -> int
        88 => {
            if in_p.read_i32().is_err() || in_p.read_bool().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 89: setFastchgFwUpdate(String) -> int
        89 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 90: setPsyMmiChgEn(String) -> int
        90 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_psy_mmi_chg_en(&val))
        }
        // 91: setPsyOtgSwitch(String) -> int
        91 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_psy_otg_switch(&val))
        }
        // 92: setReserveSocDebug(String) -> int
        92 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 93: setShipMode(String) -> int
        93 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_ship_mode(&val))
        }
        // 94: setSmartChgMode(String) -> int
        94 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_smart_chg_mode(&val))
        }
        // 95: setSmartCoolDown(int, int, String) -> int
        95 => {
            let (Ok(a), Ok(b), Ok(val)) = (in_p.read_i32(), in_p.read_i32(), in_p.read_string())
            else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_smart_cool_down(a, b, &val))
        }
        // 96..=107: unsupported string setters (thermal pwroff, uisoh, primal, wireless)
        96..=107 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 108: testKitFeatureTest(int) -> testKitFeatureTestResult
        108 => {
            let Ok(fid) = in_p.read_i32() else {
                return STATUS_BAD_VALUE;
            };
            let res = adapter.testkit_feature_test(fid);
            if !out_p.write_status_ok() || !write_testkit_result(out_p, &res) {
                return STATUS_BAD_VALUE;
            }
            STATUS_OK
        }
        // 109: testKitGetFeatureList() -> String
        109 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 110: testKitGetFeatureName(int) -> String
        110 => {
            if in_p.read_i32().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_string(out_p, &adapter.unsupported_empty_string())
        }
        // 111: testKitGetFeatureNum() -> int
        111 => reply_i32(out_p, adapter.testkit_get_feature_num()),
        // 112: updateUiSohToPartion() -> int
        112 => reply_i32(out_p, adapter.unsupported_write_i32()),
        // 113: queryWlsPencilInfo() -> String
        113 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 114: getChgOlcConfig() -> String
        114 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 115..=118: setChgOlcConfig / setSuperEnduranceStatus / setSuperEnduranceCount / setBobStatus
        115..=118 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 119: setPsySlowChgEn(String) -> int
        119 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_psy_slow_chg_en(&val))
        }
        // 120: getCpVbatDeviation() -> int
        120 => reply_i32(out_p, adapter.unsupported_read_i32()),
        // 121: setBatteryLogPush(String) -> int
        121 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 122: getChargingModeInGsmCall() -> int
        122 => reply_i32(out_p, adapter.get_charging_mode_in_gsm_call()),
        // 123: setChargingModeInGsmCall(String) -> int
        123 => {
            let Ok(val) = in_p.read_string() else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_charging_mode_in_gsm_call(&val))
        }
        // 124: setChgRusConfig(String) -> int
        124 => {
            if in_p.read_string().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 125: getPsyBatterySN() -> String
        125 => reply_string(out_p, &adapter.get_psy_battery_sn()),
        // 126: getBattGaugeInfo() -> String
        126 => reply_string(out_p, &adapter.get_batt_gauge_info()),
        // 127: setChgConfig(ChgFuncFlag, String, int) -> int
        127 => {
            let (Ok(flag), Ok(param), Ok(extra)) =
                (in_p.read_i32(), in_p.read_string(), in_p.read_i32())
            else {
                return STATUS_BAD_VALUE;
            };
            reply_i32(out_p, adapter.set_chg_config(flag, &param, extra))
        }
        // 128: getChgConfig(ChgFuncFlag, String, int) -> String
        128 => {
            let (Ok(flag), Ok(param), Ok(extra)) =
                (in_p.read_i32(), in_p.read_string(), in_p.read_i32())
            else {
                return STATUS_BAD_VALUE;
            };
            reply_string(out_p, &adapter.get_chg_config(flag, &param, extra))
        }
        // 129: setUsbEyeDiagram(int, String, bool) -> int
        129 => {
            if in_p.read_i32().is_err() || in_p.read_string().is_err() || in_p.read_bool().is_err()
            {
                return STATUS_BAD_VALUE;
            }
            reply_i32(out_p, adapter.unsupported_write_i32())
        }
        // 130: getUsbCurrentEyeDiagram(int) -> String
        130 => {
            if in_p.read_i32().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_string(out_p, &adapter.unsupported_empty_string())
        }
        // 131: queryRgcpHboostInfo() -> String (V12)
        131 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 132: setCV(int, int) -> String (V12)
        132 => {
            let (Ok(cv), Ok(flag)) = (in_p.read_i32(), in_p.read_i32()) else {
                return STATUS_BAD_VALUE;
            };
            reply_string(out_p, &adapter.set_cv(cv, flag))
        }
        // 133: getDeepSleepClustersSleepWake() -> String (V12)
        133 => reply_string(out_p, &adapter.unsupported_empty_string()),
        // 134: getPowerbankInfo(String, int) -> String (V12)
        134 => {
            if in_p.read_string().is_err() || in_p.read_i32().is_err() {
                return STATUS_BAD_VALUE;
            }
            reply_string(out_p, &adapter.unsupported_empty_string())
        }

        _ => STATUS_UNKNOWN_TRANSACTION,
    }
}

/// Generates a human-readable diagnostic summary for `dumpsys` and `--dump`.
pub fn dump_summary<B: ChargerBackend>(adapter: &OplusChargerAdapter<B>) -> String {
    let caps = adapter.probe_capabilities();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "oplus-xiaomi-charger AIDL v{INTERFACE_VERSION} hash={INTERFACE_HASH}"
    );
    let _ = writeln!(
        out,
        "sysfs_root={} present_nodes={} missing_nodes={} bypass_enabled={}",
        adapter.config().sysfs_root.display(),
        caps.present_nodes.len(),
        caps.missing_nodes.len(),
        adapter.config().allow_bypass_via_input_suspend
    );
    let _ = write!(out, "{}", adapter.query_charge_info());
    out
}
