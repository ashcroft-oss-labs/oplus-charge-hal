# Phase 2 — Xiaomi MiCharge Reverse Engineering (`vendor.xiaomi.hardware.micharge@1.0`)

**Target Service:** `/teamspace/studios/this_studio/emerald/vendor/bin/hw/vendor.xiaomi.hardware.micharge@1.0-service`  
**Implementation Library:** `/teamspace/studios/this_studio/emerald/vendor/lib64/hw/vendor.xiaomi.hardware.micharge@1.0-impl.so`  
**Interface Library:** `/teamspace/studios/this_studio/emerald/vendor/lib64/vendor.xiaomi.hardware.micharge@1.0.so`  
**Scope:** Userspace HAL binary, HIDL interface, and referenced sysfs paths only (no kernel driver reverse engineering).

---

## 1. Interface Identification

| Property | Observed Value | Evidence |
|---|---|---|
| HIDL Package & Interface | `vendor.xiaomi.hardware.micharge@1.0::IMiCharge` | `IMiCharge::descriptor`, VINTF manifest |
| Inherited Interface | `android.hidl.base@1.0::IBase` | `_ZTC...MiChargeE0_N7android4hidl4base4V1_05IBaseE` |
| Transport | `hwbinder` | `vendor.xiaomi.hardware.micharge@1.0.xml` |
| Service Instance | `default` | `IMiCharge::registerAsService("default")` & VINTF |
| Exposed Methods | `50` HIDL methods (`BnHwMiCharge::_hidl_*`) | `nm -DC` on `vendor.xiaomi.hardware.micharge@1.0.so` |

### 1.1 Complete Method Inventory (`1..50`)
In `BnHwMiCharge` order:
1. `getBatteryCycleCount() -> (string)`
2. `getBatterySoh() -> (string)`
3. `getBatteryChargeFull() -> (string)`
4. `getBatteryChargeType() -> (string)`
5. `getUsbVoltage() -> (string)`
6. `getUsbCurrent() -> (string)`
7. `getTxAdapt() -> (string)`
8. `getPdAuthentication() -> (string)`
9. `getPdApdoMax() -> (string)`
10. `getBatteryVbat() -> (string)`
11. `getBatteryCapacity() -> (string)`
12. `getBatteryIbat() -> (string)`
13. `getBatteryTbat() -> (string)`
14. `getBatteryResistance() -> (string)`
15. `getBatteryThermaLevel() -> (string)`
16. `getQuickChargeType() -> (string)`
17. `getWirelessReverseStatus() -> (string)`
18. `isBatteryLifeFunctionSupported() -> (bool)`
19. `getInputSuspendState() -> (string)`
20. `setInputSuspendState(string) -> (int32)`
21. `isWirelessChargingSupported() -> (bool)`
22. `setWirelessChargingEnabled(bool) -> (int32)`
23. `getWirelessChargingStatus() -> (string)`
24. `setBtState(string) -> (int32)`
25. `setRxCr(string) -> (int32)`
26. `getFastChargeModeStatus() -> (string)`
27. `getSocDecimal() -> (string)`
28. `getSocDecimalRate() -> (string)`
29. `getCoolModeState() -> (string)`
30. `setCoolModeState(string) -> (int32)`
31. `getBatteryAuthentic() -> (string)`
32. `getNightChargingState() -> (string)`
33. `setNightChargingState(string) -> (int32)`
34. `getBtTransferStartState() -> (string)`
35. `setBtTransferStartState(string) -> (int32)`
36. `getChargingPowerMax() -> (string)`
37. `setWlsTxSpeed(string) -> (int32)`
38. `getCarChargingType() -> (string)`
39. `isWiressFwUpdateSupported() -> (bool)`
40. `getWirelessFwStatus() -> (string)`
41. `setUpdateWirelessFw(string) -> (int32)`
42. `getSBState() -> (string)`
43. `setSBState(string) -> (int32)`
44. `getPSValue() -> (string)`
45. `setSmCountReset(string) -> (int32)`
46. `setMiChargePath(string pathSuffix, string value) -> (int32)`
47. `getMiChargePath(string pathSuffix) -> (string)`
48. `isFunctionSupported(string pathSuffix) -> (bool)`
49. `isUSB32() -> (bool)`
50. `isDPConnected() -> (bool)`

---

## 2. Binary & Runtime Analysis

### 2.1 Service Startup & Binding
Ghidra decompilation of `vendor.xiaomi.hardware.micharge@1.0-service` (`main()` at `0x109e24`) shows:
1. `android::hardware::configureRpcThreadpool(10, true)`
2. Allocates and constructs `MiCharge` (`0x20` bytes) directly inside the service binary (binderized service, does not `dlopen` `-impl.so`).
3. Calls `IMiCharge::registerAsService("default")`; asserts `"Could not register MiChargeService"` on failure.
4. Calls `android::hardware::joinRpcThreadpool()`.

### 2.2 Critical Platform Branching (`MiCharge::MiCharge()`)
Decompilation of `MiCharge::MiCharge()` (`0x7014`) reveals a single `bool` member at `this+8` (`is_qcom_adsp`):
- Reads `property_get("ro.board.platform", ...)`.
- Sets `this[8] = 1` **only** if `ro.board.platform` matches one of: `"lahaina"`, `"taro"`, `"kalama"`, `"pineapple"`, `"holi"`, `"bengal"`, `"parrot"`.
- On **`emerald`** (MediaTek MT6789, `ro.board.platform=common`), **`this[8]` is always `0`**.
- Therefore, **all `/sys/class/qcom-battery/*` code paths are inactive on `emerald`**; MiCharge uses `/sys/class/power_supply/*` exclusively (except `getQuickChargeType`, which checks `/sys/class/qcom-battery/quick_charge_type` first via `access()` and falls back to `/sys/class/power_supply/usb/quick_charge_type`).

### 2.3 Stateless I/O Helpers & Observed Binary Defects
- **Stateless Design:** `MiCharge` maintains zero caching threads, zero state machines, and zero business-logic conversions. Every getter calls `readFilePathValue()` (`std::ifstream` / `fopen(..., "r")`, returning raw file text or `""` on error), and every setter calls `writeToFile()` (`open(..., O_RDWR|O_CREAT? [0x802])` / `write()`, returning `0` on success or `-1` on failure).
- **Generic Pass-Throughs:** `getMiChargePath(suffix)` and `setMiChargePath(suffix, val)` simply concatenate `"/sys/class/power_supply/battery/" + suffix` (since `this[8] == 0`), and `isFunctionSupported(suffix)` checks `access(prefix + suffix, F_OK) == 0`.
- **Observed Relative-Path Bugs in Shipped Xiaomi Binary:** Four global `hidl_string` constants initialized in `_GLOBAL__sub_I_MiCharge_cpp` omit the leading `/`:
  - `"sys/class/power_supply/usb/power_max"` (`getChargingPowerMax`)
  - `"sys/class/power_supply/wireless/wls_car_adapter"` (`getCarChargingType`)
  - `"sys/class/power_supply/usb/has_dp"` (`isDPConnected`)
  - `"sys/devices/platform/soc/a600000.ssusb/super_speed"` (`isUSB32`)
  - (Plus QCOM-only `"sys/class/qcom-battery/reverse_chg_mode"` in `setWirelessChargingEnabled` / `getWirelessChargingStatus`).
  Because service CWD is `/` on Android init, these may resolve from `/`, or fail if CWD differs; our Rust backend must always use canonical absolute `/` paths.

### 2.4 Init RC, VINTF, and SELinux
- **Init RC** (`vendor.xiaomi.hardware.micharge@1.0-service.rc`):
  - Runs as `user system`, `group system`, `class hal`.
  - Runs `chown system system` & `chmod 0660`/`0440` on `power_supply/battery/*` (`input_suspend`, `smart_batt`, `shipmode_count_reset`, `cc_toggle`, `otg_ui_support`, `cid_status`, `lpd_update_en`, `smart_chg`, `sport_mode`, `hifi_connect`), `power_supply/main/cool_mode`, `power_supply/battery/night_charging`, and `power_supply/wireless/*`.
- **Other Emerald Init Rules (`init.mt6789.rc`, `init.batterysecret.rc`)**:
  - `init.mt6789.rc`: `chmod 0666 /sys/class/power_supply/battery/input_suspend` + `chown system system`; `chown radio radio /sys/devices/platform/battery/Charging_CallState`; `write /sys/devices/platform/charger/fast_chg_indicator ...`.
  - `init.batterysecret.rc`: `chmod 0664` on `/sys/class/power_supply/bms/verify_digest`, `/sys/class/power_supply/usb/real_type`, `/sys/class/power_supply/bms/authentic`.
- **SELinux (`vendor_sepolicy.cil`)**:
  - Process domain `hal_micharge_default` (`hal_micharge_default_exec`), hwservice `hal_micharge_hwservice`.
  - Allowed R/W on `sysfs_31_0`, `sysfs_battery_supply`, `sysfs_usb_supply`, `sysfs_batteryinfo_31_0`.

---

## 3. Functional Behavior & Userspace Sysfs Dependency Table

Every sysfs path referenced by `MiCharge` (with `this[8] == 0` active on `emerald`) plus additional `emerald` init-declared charging nodes:

| Sysfs Path | R/W | Expected Data Format | MiCharge Method(s) | Confidence | Safe to Reproduce |
|---|---|---|---|---|---|
| `/sys/class/power_supply/battery/capacity` | R | Integer string (`0..100`, %) | `getBatteryCapacity` | High | Yes (read-only) |
| `/sys/class/power_supply/battery/voltage_now` | R | Integer string (typically µV on Linux PSY; verify scale on `emerald`) | `getBatteryVbat` | High (unit needs live check) | Yes (read-only) |
| `/sys/class/power_supply/battery/current_now` | R | Signed integer string (typically µA; verify sign & scale on `emerald`) | `getBatteryIbat` | High (unit/sign needs live check) | Yes (read-only) |
| `/sys/class/power_supply/battery/temp` | R | Signed integer string (tenths of °C, e.g. `305` = 30.5 °C) | `getBatteryTbat` | High (verify on `emerald`) | Yes (read-only) |
| `/sys/class/power_supply/battery/cycle_count` | R | Non-negative integer string | `getBatteryCycleCount` | High | Yes (read-only) |
| `/sys/class/power_supply/battery/charge_full` | R | Integer string (typically µAh; verify scale on `emerald`) | `getBatteryChargeFull` | High (unit needs live check) | Yes (read-only) |
| `/sys/class/power_supply/battery/charge_control_limit` | R | Integer thermal/charge control level | `getBatteryThermaLevel` | Medium (verify node presence on MTK) | Yes (read-only) |
| `/sys/class/power_supply/battery/input_suspend` | R/W | `"0"` (charging active) / `"1"` (input suspended). Confirmed `0666 system:system` in `init.mt6789.rc` | `getInputSuspendState`, `setInputSuspendState` | High | Caution (disables charging; validate behavior on `emerald`) |
| `/sys/class/power_supply/battery/night_charging` | R/W | `"0"` / `"1"` (night charging limit) | `getNightChargingState`, `setNightChargingState` | Medium (verify node presence on `emerald`) | Caution (alters charge limit) |
| `/sys/class/power_supply/battery/smart_batt` | R/W | Integer / mode string | `getSBState`, `setSBState` | Medium (format unknown) | Caution (validate format) |
| `/sys/class/power_supply/battery/shipmode_count_reset` | W | `"1"` / reset token (resets shipmode counter, NOT entering ship mode) | `setSmCountReset` | Medium | No unless needed |
| `/sys/class/power_supply/main/cool_mode` | R/W | `"0"` / `"1"` or thermal level | `getCoolModeState`, `setCoolModeState` | Medium (verify `main/cool_mode` exists on `emerald`) | Caution |
| `/sys/class/power_supply/bms/soh` | R | Integer percentage (`0..100`) | `getBatterySoh`, `isBatteryLifeFunctionSupported` | Medium (verify `bms/` exists on MT6358 gauge) | Yes (read-only) |
| `/sys/class/power_supply/bms/resistance` | R | Integer (mΩ or µΩ; verify) | `getBatteryResistance` | Medium | Yes (read-only) |
| `/sys/class/power_supply/bms/authentic` | R | `"0"` / `"1"` (confirmed `0664` in `init.batterysecret.rc`) | `getBatteryAuthentic` | High | Yes (read-only) |
| `/sys/class/power_supply/bms/fastcharge_mode` | R | `"0"` / `"1"` | `getFastChargeModeStatus` | Medium | Yes (read-only) |
| `/sys/class/power_supply/bms/soc_decimal` | R | Integer decimal fraction (e.g. `0..99`) | `getSocDecimal` | Medium | Yes (read-only) |
| `/sys/class/power_supply/bms/soc_decimal_rate` | R | Integer update interval / rate | `getSocDecimalRate` | Medium | Yes (read-only) |
| `/sys/class/power_supply/usb/real_type` | R | String enum (e.g., `SDP`, `DCP`, `CDP`, `PD`, `USB_PD`, `USB_HVDCP*`; `0664` in `init.batterysecret.rc`) | `getBatteryChargeType` | High (exact strings need live dump) | Yes (read-only) |
| `/sys/class/power_supply/usb/voltage_now` | R | Integer string (µV or mV; verify) | `getUsbVoltage` | High (unit needs live check) | Yes (read-only) |
| `/sys/class/power_supply/usb/input_current_now` | R | Integer string (µA or mA; verify) | `getUsbCurrent` | High (unit needs live check) | Yes (read-only) |
| `/sys/class/power_supply/usb/quick_charge_type` | R | Integer enum (`0`=none, `1`=QC/fast, `2`/`3`/`4`=turbo/super, etc. — verify on `emerald`) | `getQuickChargeType` (fallback from `qcom-battery`) | High (enum values need live check) | Yes (read-only) |
| `/sys/class/power_supply/usb/pd_authentication` | R | `"0"` / `"1"` | `getPdAuthentication` | Medium | Yes (read-only) |
| `/sys/class/power_supply/usb/apdo_max` | R | Integer (max PPS/APDO power or watts) | `getPdApdoMax` | Medium | Yes (read-only) |
| `/sys/class/power_supply/usb/power_max` *(binary bug omits `/`)* | R | Integer max negotiated power (W or mW; verify) | `getChargingPowerMax` | Medium | Yes (read-only) |
| `/sys/class/power_supply/usb/has_dp` *(binary bug omits `/`)* | R | `"0"` / `"1"` | `isDPConnected` | Low (MT6789 lacks DP over Type-C) | Yes (read-only) |
| `/sys/devices/platform/soc/a600000.ssusb/super_speed` *(bug omits `/`)* | R | `"true"` / `"false"` | `isUSB32` | Low (QCOM USB path; MT6789 is USB 2.0) | Yes (read-only) |
| `/sys/class/power_supply/wireless/*` (`tx_adapter`, `reverse_chg_mode`, `bt_state`, `rx_cr`, `reverse_pen_soc`, `wls_car_adapter`) | R/W | Various | `getTxAdapt`, `getWirelessReverseStatus`, `isWirelessChargingSupported`, `setWirelessChargingEnabled`, `getWirelessChargingStatus`, `setBtState`, `setRxCr`, `getCarChargingType`, `getPSValue` | High that nodes are **absent** on `emerald` | N/A (do not expose) |
| `/sys/class/qcom-battery/*` (`bt_transfer_start`, `wls_tx_speed`, `wls_fw_state`, `wireless_chip_fw`) | R/W | QCOM ADSP only | `get/setBtTransferStartState`, `setWlsTxSpeed`, `isWiressFwUpdateSupported`, `getWirelessFwStatus`, `setUpdateWirelessFw` | High that QCOM nodes are **absent** on `emerald` | N/A (do not expose) |
| `/sys/class/power_supply/battery/<suffix>` | R/W | Arbitrary via `getMiChargePath` / `setMiChargePath` / `isFunctionSupported` | Generic pass-throughs (`smart_chg`, `cc_toggle`, `otg_ui_support`, `cid_status`, `lpd_update_en`, `sport_mode`, `hifi_connect` in RC) | High | Read-only safe; writes only to allowlisted nodes |
| `/sys/devices/platform/battery/Charging_CallState` *(from `init.mt6789.rc`)* | R/W | `"0"` / `"1"` (`chown radio radio`) | Not in `IMiCharge`; used by telephony/init | Medium | Check permissions (`system` vs `radio`) |

---

## 4. Key Takeaways for the Compatibility Bridge

1. **No Hidden Xiaomi State:** `vendor.xiaomi.hardware.micharge@1.0-service` does not manage a background charging loop, state machine, or proprietary IPC—it is purely a sysfs read/write facade.
2. **Additional Standard Linux `power_supply` Nodes:** Standard Linux/Android `health@2.1` nodes on `emerald` (e.g., `/sys/class/power_supply/battery/status`, `usb/online`, `ac/online`, `usb/type`) are not exposed via `IMiCharge`, meaning direct sysfs access in Rust covers **more** required OPlus data than `IMiCharge` alone.
3. **Runtime Verification Required:** Exact node existence under `/sys/class/power_supply/{battery,bms,usb,ac,main}` and exact units (µV vs mV, µA vs mA, `current_now` sign, `quick_charge_type` & `power_max` values) MUST be captured on a booted `emerald` device before locking conversion constants.
