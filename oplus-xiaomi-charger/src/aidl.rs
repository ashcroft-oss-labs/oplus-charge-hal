//! OPlus AIDL V12 interface constants, parcel traits, and wire types.

/// AIDL interface descriptor for `vendor.oplus.hardware.charger.ICharger`.
pub const INTERFACE_DESCRIPTOR: &str = "vendor.oplus.hardware.charger.ICharger";

/// Active VINTF-stable AIDL interface version (`12`).
pub const INTERFACE_VERSION: i32 = 12;

/// Active VINTF-stable AIDL interface hash from `vendor.oplus.hardware.charger-V12-ndk.so`.
pub const INTERFACE_HASH: &str = "868f0bbef40e886a9d0f2c16520c828858cc2980";

/// Reserved AIDL transaction code for `getInterfaceVersion()`.
pub const TX_GET_INTERFACE_VERSION: u32 = 0x00ff_ffff;

/// Reserved AIDL transaction code for `getInterfaceHash()`.
pub const TX_GET_INTERFACE_HASH: u32 = 0x00ff_fffe;

/// AIDL `testKitFeatureTestResult` parcelable.
///
/// Verified against `vendor.oplus.hardware.charger-V12-ndk.so` (`0x12c2f0` `writeToParcel`):
/// wire order is `result_str` (`String`) FIRST, `result_code` (`int32`) SECOND.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestKitFeatureTestResult {
    pub result_str: String,
    pub result_code: i32,
}

/// `ChgFuncFlag` IDs extracted from `Charger::chgFuncMapInit` (`0x15ae30`).
pub mod chg_func_flag {
    pub const GET_UI_CHG_ICON_TYPE: i32 = 0;
    pub const GET_UI_POWER_VALUE: i32 = 1;
    pub const GET_DEVICE_POWER_VALUE: i32 = 2;
    pub const GET_ADAPTER_POWER_VALUE: i32 = 3;
    pub const GET_CPA_POWER_VALUE: i32 = 4;
    pub const SET_CHG_UP_LIMIT_VALUE: i32 = 5;
    pub const GET_IS_SINGLE_HYPER_SUPPORT: i32 = 6;
    pub const GET_ECO_DESIGN_SUPPORT: i32 = 8;
    pub const GET_PSY_BATT_MANU_DATE: i32 = 9;
    pub const GET_BATT_FIRST_USAGE_DATE: i32 = 10;
    pub const SET_BATT_FIRST_USAGE_DATE: i32 = 11;
    pub const CLEAR_BATT_DATA_AFTER_911: i32 = 12;
    pub const SET_RECHG_SOC_ENABLE_THRESHOLD: i32 = 13;
    pub const SET_CHG_UP_LIMIT_STATE: i32 = 14;
    pub const GET_BATTERY_STATUS_PM_VPH: i32 = 15;
    pub const GET_BATTERY_STATUS_PM_VBAT: i32 = 16;
    pub const GET_DEEP_DISCHG_COUNTS_VALUE: i32 = 17;
    pub const GET_ANTI_EXPANSION_INFO: i32 = 18;
    pub const SET_ANTI_EXPANSION_INFO: i32 = 19;
    pub const GET_PSY_UI_CYCLE_COUNT: i32 = 20;
    pub const GET_BATTERY_TYPE: i32 = 21;
    pub const WIRELESS_PENCIL_Q_CALI: i32 = 22;
    pub const GET_PSY_BATT_GAUGE_TYPE: i32 = 23;
    pub const GET_CHG_BYPASS_STATUS: i32 = 24;
    pub const SET_CHG_BYPASS: i32 = 25;
    pub const GET_RX_DISABLE_STATUS: i32 = 26;
    pub const SET_RX_DISABLE: i32 = 27;
    pub const GET_BATTERY_SEC_IC_TEST_STATUS: i32 = 28;
    pub const GET_CHARGER_INFO: i32 = 29;
    pub const GET_CHARGER_INFO_UPDATE: i32 = 30;
    pub const CHECK_FLAG_SUPPORT: i32 = 31;
    pub const SET_CHG_PATH: i32 = 32;
    pub const GET_GAUGE_CAR_C: i32 = 33;
    pub const SET_BT_INFO: i32 = 34;
    pub const GET_BDD_LEAK_CURR: i32 = 35;
    pub const SET_REVERSE_CHG_INFO: i32 = 36;
    pub const GET_REVERSE_CHG_INFO: i32 = 37;
    pub const SET_WLSPEN_INFO: i32 = 38;
    pub const SET_WLSPEN_DISCHG_SOC: i32 = 39;
    pub const GET_VDM_INFO: i32 = 40;
    pub const SET_PENCIL_TX_CHARGE_DISABLE: i32 = 41;
    pub const SET_BS_BLIND_CFG: i32 = 42;
    pub const GET_BS_BLIND_CFG: i32 = 43;
    pub const GET_POWERBANK_STATUS: i32 = 44;
    pub const GET_WLS_POWERBANK_INFO: i32 = 45;
    pub const GET_WLS_POWERBANK_STATUS: i32 = 46;
    pub const GET_POWERBANK_INFO_CFG: i32 = 47;
    pub const SET_FAN_THERMAL_CURVE: i32 = 48;
}

/// Abstract parcel reader allowing the V12 dispatcher to run against both `AParcel` and host mocks.
pub trait ParcelReader {
    fn read_i32(&self) -> Result<i32, ()>;
    fn read_bool(&self) -> Result<bool, ()>;
    fn read_string(&self) -> Result<String, ()>;
}

/// Abstract parcel writer allowing the V12 dispatcher to run against both `AParcel` and host mocks.
pub trait ParcelWriter {
    fn write_status_ok(&mut self) -> bool;
    fn write_i32(&mut self, value: i32) -> bool;
    fn write_string(&mut self, value: &str) -> bool;
    fn data_position(&self) -> i32;
    fn set_data_position(&mut self, pos: i32) -> bool;
}

/// Serializes `TestKitFeatureTestResult` using exact AIDL NDK V12 parcelable framing:
/// non-null marker (`1`), 4-byte size placeholder, `result_str`, `result_code`, then backpatched size.
pub fn write_testkit_result<W: ParcelWriter>(out: &mut W, res: &TestKitFeatureTestResult) -> bool {
    if !out.write_i32(1) {
        return false;
    }
    let start = out.data_position();
    if !out.write_i32(0) {
        return false;
    }
    if !out.write_string(&res.result_str) {
        return false;
    }
    if !out.write_i32(res.result_code) {
        return false;
    }
    let end = out.data_position();
    if !out.set_data_position(start) {
        return false;
    }
    if !out.write_i32(end - start) {
        return false;
    }
    out.set_data_position(end)
}
