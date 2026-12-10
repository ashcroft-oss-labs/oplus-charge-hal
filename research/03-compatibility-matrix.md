# Phase 3 — OPlus-to-Xiaomi Compatibility Matrix

**Source Interfaces:** `vendor.oplus.hardware.charger.ICharger` (V12, 134 methods + 48 `ChgFuncFlag`s) vs. `vendor.xiaomi.hardware.micharge@1.0::IMiCharge` & verified `emerald` `/sys/class/power_supply/*` nodes.

**Rule:** Never fabricate hardware capabilities. Unsupported hardware operations fail safely or return documented sentinel/fallback values.

## 1. Summary Statistics (134 AIDL Methods)

- **Direct:** 7

- **Adapter (translation / unit conversion / composition):** 30

- **Fallback (safe default / degraded semantics):** 12

- **Unsupported (absent hardware or OPlus-only feature):** 85

- **Status:** Verified=86, Unknown (needs live `emerald` sysfs or `system_ext` JAR check)=44, Unverified=4


## 2. Full `ICharger` V12 Method Matrix (Codes 1–134)

OPlus operation | Xiaomi equivalent | Mapping | Status
---|---|---|---
`#1 VolDividerIcWorkModeSet` | No equivalent found (charge pump work mode is kernel-managed on emerald) | Unsupported | Verified
`#2 chgExchangeMesgInit` | No equivalent found (OPlus dual-cell/exchange protocol) | Unsupported | Verified
`#3 chgExchangeSohMesgInit` | No equivalent found (OPlus SOH exchange protocol) | Unsupported | Verified
`#4 getAcType` | `/sys/class/power_supply/ac/type` (or `usb/real_type`) | Adapter | Unknown
`#5 getBattAuthenticate` | `/sys/class/power_supply/bms/authentic` (MiCharge `getBatteryAuthentic`) | Direct | Verified
`#6 getBattPPSChgIng` | `/sys/class/power_supply/usb/real_type` + `usb/apdo_max` | Adapter | Unknown
`#7 getBattPPSChgPower` | `/sys/class/power_supply/usb/apdo_max` (MiCharge `getPdApdoMax`) | Adapter | Unknown
`#8 getBattParamNoplug` | No equivalent found (`/proc/batt_param_noplug` OPlus-only) | Unsupported | Verified
`#9 getBattShortIcOtpStatus` | No equivalent found (OPlus short-circuit IC) | Unsupported | Verified
`#10 getBattSubCurrent` | No equivalent found (single-cell battery on emerald) | Unsupported | Verified
`#11 getBattVoocChgIng` | `/sys/class/power_supply/usb/quick_charge_type` + `bms/fastcharge_mode` (policy-gated) | Fallback | Unknown
`#12 getBatteryVoltageNow` | `/sys/class/power_supply/battery/voltage_now` (MiCharge `getBatteryVbat`) | Adapter | Unknown
`#13 getBccCsvData` | No equivalent found (OPlus BCC logging) | Unsupported | Verified
`#14 getBccExpStatus` | No equivalent found (OPlus BCC exception) | Unsupported | Verified
`#15 getBmsHeatingRunningStatus` | No equivalent found (OPlus BMS heating) | Unsupported | Verified
`#16 getBmsHeatingStatus` | No equivalent found (OPlus BMS heating) | Unsupported | Verified
`#17 getChargerControl` | No equivalent found (`/proc/charger/chg_ctl` OPlus-only) | Unsupported | Unverified
`#18 getChargerCoolDown` | `/sys/class/power_supply/main/cool_mode` or `battery/charge_control_limit` | Adapter | Unknown
`#19 getChargerCriticalLog` | No equivalent found (`/proc/charger_critical_log`) | Unsupported | Verified
`#20 getChargerIdVolt` | No equivalent found (OPlus VOOC adapter ID voltage) | Unsupported | Verified
`#21 getChargerLog` | No equivalent found (`/proc/charger_log`) | Unsupported | Verified
`#22 getCustomSelectChgMode` | No equivalent found (OPlus custom select mode) | Unsupported | Unverified
`#23 getDevinfoFastchg` | No equivalent found (`/proc/devinfo/fastchg`) | Unsupported | Verified
`#24 getFastCharge` | `/sys/class/power_supply/bms/fastcharge_mode` + `usb/quick_charge_type` | Adapter | Unknown
`#25 getParallelChgMosTestResult` | No equivalent found (OPlus parallel MOS factory test) | Unsupported | Verified
`#26 getPsyAcOnline` | `/sys/class/power_supply/ac/online` (standard Linux PSY) | Adapter | Unknown
`#27 getPsyBatteryCC` | `/sys/class/power_supply/battery/cycle_count` (MiCharge `getBatteryCycleCount`) | Direct | Verified
`#28 getPsyBatteryCurrentNow` | `/sys/class/power_supply/battery/current_now` (MiCharge `getBatteryIbat`) | Adapter | Unknown
`#29 getPsyBatteryFcc` | `/sys/class/power_supply/battery/charge_full` (MiCharge `getBatteryChargeFull`) | Adapter | Unknown
`#30 getPsyBatteryHmac` | `/sys/class/power_supply/bms/authentic` (fallback) or Unsupported | Fallback | Unknown
`#31 getPsyBatteryLevel` | `/sys/class/power_supply/battery/capacity` (MiCharge `getBatteryCapacity`) | Direct | Verified
`#32 getPsyBatteryNotify` | No equivalent found (OPlus notify bitmask); return `0` | Fallback | Unknown
`#33 getPsyBatteryPchg` | No equivalent found (`/proc/charger/passedchg`) | Unsupported | Verified
`#34 getPsyBatteryPchgResetCount` | No equivalent found (`/proc/charger/passedchg_reset_count`) | Unsupported | Verified
`#35 getPsyBatteryRm` | `/sys/class/power_supply/battery/charge_now` (if present) or Unsupported | Fallback | Unknown
`#36 getPsyBatteryShortFeature` | No equivalent found (OPlus short-circuit hardware) | Unsupported | Verified
`#37 getPsyBatteryShortStatus` | No equivalent found (OPlus short-circuit status) | Unsupported | Verified
`#38 getPsyBatteryStatus` | `/sys/class/power_supply/battery/status` (standard Linux PSY) | Direct | Unknown
`#39 getPsyBatteryTemp` | `/sys/class/power_supply/battery/temp` (MiCharge `getBatteryTbat`) | Direct | Verified
`#40 getPsyChargeTech` | `/sys/class/power_supply/usb/real_type` + `usb/quick_charge_type` + `usb/power_max` | Adapter | Unknown
`#41 getPsyFastChgType` | `/sys/class/power_supply/usb/quick_charge_type` + `usb/power_max` | Adapter | Unknown
`#42 getPsyInputCurrent` | `/sys/class/power_supply/usb/input_current_now` (MiCharge `getUsbCurrent`) | Adapter | Unknown
`#43 getPsyOtgOnline` | `/sys/class/power_supply/otg/online` or `usb/typec_mode` (verify on emerald) | Adapter | Unknown
`#44 getPsyOtgSwitch` | `/sys/class/power_supply/battery/otg_ui_support` or `usb/otg_switch` (verify) | Adapter | Unknown
`#45 getPsyPcPortOnline` | `/sys/class/power_supply/usb/real_type` (`SDP`/`CDP`) | Adapter | Unknown
`#46 getPsyQGVbatDeviation` | No equivalent found (QCOM gauge deviation) | Unsupported | Verified
`#47 getPsyTypeOrientation` | `/sys/class/power_supply/usb/typec_cc_orientation` (if present) or Fallback | Fallback | Unknown
`#48 getPsyUsbOnline` | `/sys/class/power_supply/usb/online` (standard Linux PSY) | Direct | Unknown
`#49 getPsyUsbStatus` | `/sys/class/power_supply/usb/online` + `usb/real_type` | Adapter | Unknown
`#50 getPsyWirelessRX` | No wireless hardware on emerald | Unsupported | Verified
`#51 getPsyWirelessRxVersion` | No wireless hardware on emerald | Unsupported | Verified
`#52 getPsyWirelessTX` | No wireless hardware on emerald | Unsupported | Verified
`#53 getPsyWirelessTxVersion` | No wireless hardware on emerald | Unsupported | Verified
`#54 getQgVbatDeviation` | No equivalent found | Unsupported | Verified
`#55 getQuickModeGain` | No equivalent found | Unsupported | Verified
`#56 getReserveSocDebug` | No equivalent found (`/proc/charger/reserve_soc_debug`) | Unsupported | Verified
`#57 getSmartChgMode` | `/sys/class/power_supply/battery/smart_chg` (verify format) | Adapter | Unknown
`#58 getUIsohValue` | `/sys/class/power_supply/bms/soh` (MiCharge `getBatterySoh`) | Direct | Unknown
`#59 getUisohDebugParameterInfo` | No equivalent found | Unsupported | Verified
`#60 getUsbInputCurrentNow` | `/sys/class/power_supply/usb/input_current_now` (fallback `usb/current_now`) | Adapter | Unknown
`#61 getUsbPrimalType` | `/sys/class/power_supply/usb/real_type` (MiCharge `getBatteryChargeType`) | Adapter | Unknown
`#62 getWiredOtgOnline` | `/sys/class/power_supply/otg/online` (verify) | Adapter | Unknown
`#63 getWirelessAdapterPower` | No wireless hardware on emerald | Unsupported | Verified
`#64 getWirelessCapacity` | No wireless hardware on emerald | Unsupported | Verified
`#65 getWirelessChargePumpEn` | No wireless hardware on emerald | Unsupported | Verified
`#66 getWirelessCurrentNow` | No wireless hardware on emerald | Unsupported | Verified
`#67 getWirelessDeviated` | No wireless hardware on emerald | Unsupported | Verified
`#68 getWirelessOnline` | No wireless hardware on emerald | Unsupported | Verified
`#69 getWirelessPenPresent` | No wireless hardware on emerald | Unsupported | Verified
`#70 getWirelessPtmcId` | No wireless hardware on emerald | Unsupported | Verified
`#71 getWirelessRXEnable` | No wireless hardware on emerald | Unsupported | Verified
`#72 getWirelessRealType` | No wireless hardware on emerald | Unsupported | Verified
`#73 getWirelessTXEnable` | No wireless hardware on emerald | Unsupported | Verified
`#74 getWirelessUserSleepMode` | No wireless hardware on emerald | Unsupported | Verified
`#75 getWirelessVoltageNow` | No wireless hardware on emerald | Unsupported | Verified
`#76 healthd_update_ui_soc_decimal` | `/sys/class/power_supply/bms/soc_decimal` (MiCharge `getSocDecimal`) | Adapter | Unknown
`#77 nightstandby` | `/sys/class/power_supply/battery/night_charging` (verify semantics) | Fallback | Unknown
`#78 notifyScreenStatus` | No direct MiCharge node (OPlus internal state) | Fallback | Unknown
`#79 queryChargeInfo` | Composite of emerald `battery`/`usb`/`ac`/`bms` sysfs nodes formatted as `key=value\n` | Adapter | Unknown
`#80 setChargeEMMode` | No equivalent found (OPlus engineering mode) | Unsupported | Verified
`#81 setChargerControl` | No equivalent found (`/proc/charger/chg_ctl`) | Unsupported | Unverified
`#82 setChargerCoolDown` | `/sys/class/power_supply/main/cool_mode` or `battery/charge_control_limit` | Adapter | Unknown
`#83 setChargerCriticalLog` | No equivalent found | Unsupported | Verified
`#84 setChargerCycle` | No equivalent found (`/proc/charger_cycle`) | Unsupported | Verified
`#85 setChargerFactoryModeTest` | No equivalent found | Unsupported | Verified
`#86 setChargerLog` | No equivalent found (`/proc/charger_log`) | Unsupported | Verified
`#87 setChgStatusToBcc` | No equivalent found (OPlus BCC) | Unsupported | Verified
`#88 setCustomSelectChgMode` | No equivalent found | Unsupported | Unverified
`#89 setFastchgFwUpdate` | No equivalent found (`/proc/fastchg_fw_update`) | Unsupported | Verified
`#90 setPsyMmiChgEn` | `/sys/class/power_supply/battery/input_suspend` (**INVERTED**: `1->0`, `0->1`) | Adapter | Unknown
`#91 setPsyOtgSwitch` | `/sys/class/power_supply/battery/cc_toggle` or `usb/otg_switch` (verify) | Adapter | Unknown
`#92 setReserveSocDebug` | No equivalent found | Unsupported | Verified
`#93 setShipMode` | No safe equivalent (`shipmode_count_reset` only resets counter; do NOT alias) | Unsupported | Verified
`#94 setSmartChgMode` | `/sys/class/power_supply/battery/smart_chg` (verify format) | Adapter | Unknown
`#95 setSmartCoolDown` | `/sys/class/power_supply/main/cool_mode` (partial) or Unsupported | Fallback | Unknown
`#96 setTbattPwrOff` | No equivalent found (`/proc/tbatt_pwroff`) | Unsupported | Verified
`#97 setUisohDebugInfo` | No equivalent found | Unsupported | Verified
`#98 setUsbPrimalType` | Read-only on Xiaomi; no writable equivalent | Unsupported | Verified
`#99 setWirelessChargePumpEn` | No wireless hardware on emerald | Unsupported | Verified
`#100 setWirelessFtmMode` | No wireless hardware on emerald | Unsupported | Verified
`#101 setWirelessIconDelay` | No wireless hardware on emerald | Unsupported | Verified
`#102 setWirelessIdtAdcTest` | No wireless hardware on emerald | Unsupported | Verified
`#103 setWirelessPenSoc` | No wireless hardware on emerald | Unsupported | Verified
`#104 setWirelessRXEnable` | No wireless hardware on emerald | Unsupported | Verified
`#105 setWirelessTXEnable` | No wireless hardware on emerald | Unsupported | Verified
`#106 setWirelessUserSleepMode` | No wireless hardware on emerald | Unsupported | Verified
`#107 setWlsThirdPartitionInfo` | No wireless hardware on emerald | Unsupported | Verified
`#108 testKitFeatureTest` | No `/dev/chg_test_kit` equivalent | Unsupported | Verified
`#109 testKitGetFeatureList` | No `/dev/chg_test_kit` equivalent | Unsupported | Verified
`#110 testKitGetFeatureName` | No `/dev/chg_test_kit` equivalent | Unsupported | Verified
`#111 testKitGetFeatureNum` | No `/dev/chg_test_kit` equivalent (return `0`) | Fallback | Verified
`#112 updateUiSohToPartion` | No `oplusreserve1` partition on emerald | Unsupported | Verified
`#113 queryWlsPencilInfo` | No wireless hardware on emerald | Unsupported | Verified
`#114 getChgOlcConfig` | No equivalent found (OPlus OLC logging) | Unsupported | Verified
`#115 setChgOlcConfig` | No equivalent found (OPlus OLC logging) | Unsupported | Verified
`#116 setSuperEnduranceStatus` | No equivalent found (OPlus super endurance) | Unsupported | Verified
`#117 setSuperEnduranceCount` | No equivalent found (OPlus super endurance) | Unsupported | Verified
`#118 setBobStatus` | No equivalent found (OPlus BOB) | Unsupported | Verified
`#119 setPsySlowChgEn` | `/sys/class/power_supply/battery/night_charging` or `smart_chg` (verify) | Fallback | Unknown
`#120 getCpVbatDeviation` | No equivalent found | Unsupported | Verified
`#121 setBatteryLogPush` | No equivalent found | Unsupported | Verified
`#122 getChargingModeInGsmCall` | `/sys/devices/platform/battery/Charging_CallState` (check perms/SELinux) | Adapter | Unknown
`#123 setChargingModeInGsmCall` | `/sys/devices/platform/battery/Charging_CallState` (check perms/SELinux) | Adapter | Unknown
`#124 setChgRusConfig` | No equivalent found (OPlus RUS) | Unsupported | Verified
`#125 getPsyBatterySN` | No equivalent in MiCharge (check `battery/serial_number` on emerald) | Fallback | Unknown
`#126 getBattGaugeInfo` | Composite of `mt6358-gauge` / `battery` sysfs or Fallback | Fallback | Unknown
`#127 setChgConfig` | Multiplexed via `ChgFuncFlag` (see Section 3) | Adapter | Unknown
`#128 getChgConfig` | Multiplexed via `ChgFuncFlag` (see Section 3) | Adapter | Unknown
`#129 setUsbEyeDiagram` | No equivalent found (OPlus USB eye diagram) | Unsupported | Verified
`#130 getUsbCurrentEyeDiagram` | No equivalent found (OPlus USB eye diagram) | Unsupported | Verified
`#131 queryRgcpHboostInfo` | No equivalent found (OPlus boost IC, V12) | Unsupported | Verified
`#132 setCV` | No equivalent found (OPlus boost CV, V12) | Unsupported | Verified
`#133 getDeepSleepClustersSleepWake` | No equivalent found (OPlus DT AI, V12) | Unsupported | Verified
`#134 getPowerbankInfo` | No equivalent found (OPlus powerbank, V12) | Unsupported | Verified

## 3. `ChgFuncFlag` Matrix (`getChgConfig` / `setChgConfig`, Flags 0–48)

OPlus operation | Xiaomi equivalent | Mapping | Status
---|---|---|---
`ChgFuncFlag 0` (`getUiChgIconType`) | Derived from `usb/quick_charge_type` + `usb/power_max` + `usb/real_type` | Adapter | Unknown
`ChgFuncFlag 1` (`getUiPowerValue`) | Derived from `usb/power_max` or `usb/voltage_now * usb/input_current_now` | Adapter | Unknown
`ChgFuncFlag 2` (`getDevicePowerValue`) | Emerald max rated charging wattage (verify 33W/67W DTBO limit) | Adapter | Unknown
`ChgFuncFlag 3` (`getAdapterPowerValue`) | `/sys/class/power_supply/usb/power_max` (absolute path fix) | Adapter | Unknown
`ChgFuncFlag 4` (`getCpaPowerValue`) | Derived from `usb/apdo_max` or `usb/power_max` | Adapter | Unknown
`ChgFuncFlag 5` (`setChgUpLimitValue`) | Candidate: `/sys/class/power_supply/battery/smart_chg` (verify format) | Adapter | Unknown
`ChgFuncFlag 6` (`getIsSingleHyperSupport`) | No equivalent (single-cell non-VOOC) | Unsupported | Verified
`ChgFuncFlag 8` (`getEcoDesignSupport`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 9` (`getPsyBattManuDate`) | No equivalent in MiCharge | Unsupported | Verified
`ChgFuncFlag 10` (`getBattFirstUsageDate`) | No equivalent in MiCharge | Unsupported | Verified
`ChgFuncFlag 11` (`setBattFirstUsageDate`) | No equivalent in MiCharge | Unsupported | Verified
`ChgFuncFlag 12` (`clearBattDataAfter911`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 13` (`setRechgSocEnableThreshold`) | No equivalent in MiCharge | Unsupported | Verified
`ChgFuncFlag 14` (`setChgUpLimitState`) | Candidate: `/sys/class/power_supply/battery/smart_chg` / `night_charging` | Adapter | Unknown
`ChgFuncFlag 15` (`getBatteryStatusPmVph`) | No QCOM PMIC `pmic_ftm_vph` on MT6789 | Unsupported | Verified
`ChgFuncFlag 16` (`getBatteryStatusPmVbat`) | Fallback to `/sys/class/power_supply/battery/voltage_now` if needed | Fallback | Unknown
`ChgFuncFlag 17` (`getDeepDischgCountsValue`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 18` (`getAntiExpansionInfo`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 19` (`setAntiExpansionInfo`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 20` (`getPsyUICycleCount`) | `/sys/class/power_supply/battery/cycle_count` | Direct | Verified
`ChgFuncFlag 21` (`getBatteryType`) | No equivalent in MiCharge (check `battery/technology`) | Fallback | Unknown
`ChgFuncFlag 22` (`get/setWirelessPencilQCali`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 23` (`getPsyBattGaugeType`) | Static/probed `mt6358-gauge` or Fallback | Fallback | Unknown
`ChgFuncFlag 24` (`getChgBypassStatus`) | Candidate: `/sys/class/power_supply/battery/input_suspend` (verify pass-through vs cut!) | Adapter | Unknown
`ChgFuncFlag 25` (`setChgBypass`) | Candidate: `/sys/class/power_supply/battery/input_suspend` (verify pass-through vs cut!) | Adapter | Unknown
`ChgFuncFlag 26` (`getRxDisableStatus`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 27` (`setRxDisable`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 28` (`getBatterySecIcTestStatus`) | `/sys/class/power_supply/bms/authentic` (read-only status) | Fallback | Unknown
`ChgFuncFlag 29` (`getChargerInfo`) | Adapter over emerald PSY nodes | Adapter | Unknown
`ChgFuncFlag 30` (`getChargerInfoUpdate`) | Adapter refresh over emerald PSY nodes | Adapter | Unknown
`ChgFuncFlag 31` (`checkFlagSupport`) | Returns `"1"` only for verified supported `ChgFuncFlag`s, `"0"` otherwise | Adapter | Verified
`ChgFuncFlag 32` (`setChgPath`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 33` (`getGaugeCarC`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 34` (`setBtInfo`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 35` (`getBddLeakCurr`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 36` (`setReverseChgInfo`) | No wireless reverse charging on emerald | Unsupported | Verified
`ChgFuncFlag 37` (`getReverseChgInfo`) | No wireless reverse charging on emerald | Unsupported | Verified
`ChgFuncFlag 38` (`setWlspenInfo`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 39` (`setWlspenDischgSoc`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 40` (`getVdmInfo`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 41` (`setPencilTxChargeDisable`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 42` (`setBsBlindCfg`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 43` (`getBsBlindCfg`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 44` (`getPowerbankStatus`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 45` (`getWlsPowerbankInfo`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 46` (`getWlsPowerbankStatus`) | No wireless hardware on emerald | Unsupported | Verified
`ChgFuncFlag 47` (`getPowerbankInfoCFG`) | No equivalent | Unsupported | Verified
`ChgFuncFlag 48` (`setFanThermalCurve`) | No active cooling fan on emerald | Unsupported | Verified

## 4. Critical Translation & Safety Rules

1. **Error Sentinels (No Exception Throwing for Missing Nodes):**
   - Match OPlus `Charger` behavior: return AIDL `STATUS_OK`, and place `i32::MIN` (`0x80000000`) in integer read out-params or `-1` (`0xffffffff`) in integer write result out-params when a sysfs node is unavailable.
2. **Polarity Inversion (`setPsyMmiChgEn` <-> `input_suspend`):**
   - OPlus `setPsyMmiChgEn("1")` = **enable** charging; `"0"` = **disable** charging.
   - Xiaomi `/sys/class/power_supply/battery/input_suspend` `"0"` = **charging active**; `"1"` = **input suspended**.
   - Adapter MUST invert `"1" -> "0"` and `"0" -> "1"` and reject invalid payloads without writing.
3. **Bypass Charging (`ChgFuncFlag 24/25`) Safety:**
   - Do **not** blindly claim bypass charging works via `input_suspend`: on some PMICs `input_suspend` suspends the buck input completely (draining battery instead of powering the system from VBUS). Live `emerald` testing must check battery current (`battery/current_now`) while `input_suspend=1` on USB/AC before enabling `ChgFuncFlag 25` in `checkFlagSupport` (`ChgFuncFlag 31`).
4. **`setShipMode` Safety:**
   - Xiaomi `shipmode_count_reset` only resets a counter; OPlus `setShipMode` disconnects the battery for shipping. Never map `setShipMode` to `shipmode_count_reset`.
5. **Unit Normalization (`voltage_now`, `current_now`, `charge_full`, `temp`, `power_max`):**
   - Standard Linux `power_supply` reports µV / µA / µAh / 0.1 °C, whereas some OPlus framework callers expect mV / mA / mAh or µV / µA depending on the method. Verify both `emerald` kernel sysfs units and `vendor.oplus.hardware.charger-V12-java.jar` caller expectations.
6. **Charging Technology & Wattage Reporting:**
   - Map `emerald` `usb/real_type`, `usb/quick_charge_type`, `usb/power_max` (using absolute path `/sys/class/power_supply/usb/power_max`), and `usb/apdo_max` without fabricating unsupported protocols. Whether non-VOOC PD/PPS/QC adapters should map to OPlus `getPsyChargeTech` / `ChgFuncFlag 0` UI icons is a documented adapter policy to confirm with framework UI testing.

## 5. Runtime Verification Checklist Required on `emerald`

Before locking conversion constants in Phase 5, collect on a booted `emerald` device:
1. `ls -laZ /sys/class/power_supply/*/ /sys/devices/platform/battery/`
2. `head -n 1 /sys/class/power_supply/{battery,bms,usb,ac,main}/* 2>/dev/null` across: (a) unplugged, (b) 5V SDP/DCP, (c) PD/PPS/QC fast charger.
3. Observe `battery/current_now` & `usb/online` when writing `1` to `battery/input_suspend` (bypass vs full cut check).
4. Inspect `vendor.oplus.hardware.charger-V12-java.jar` (once `system_ext` is extracted or via `logcat` on test boot) to confirm exact unit/string expectations of `OplusBatteryService` & SystemUI.
