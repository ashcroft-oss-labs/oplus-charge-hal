# Known Limitations and Unsupported Features

## 1. Hardware Features Absent on Xiaomi `emerald` (MT6789)
All operations below are intentionally unsupported and return safe sentinels (`0`, `K_READ_ERROR`, `K_WRITE_ERROR`, `""`, or `"FAIL"`) rather than fabricating hardware state:
- **Wireless Charging & Wireless Stylus/Pencil (27 AIDL methods + `ChgFuncFlag 22, 26, 27, 34, 36..39, 41, 45, 46`)**: `emerald` has no wireless charging IC or coil.
- **Dual-Cell / Split-Cell Battery Features**: `getBattSubCurrent`, `chgExchangeMesgInit`, `chgExchangeSohMesgInit`, `getIsSingleHyperSupport` (`ChgFuncFlag 6`).
- **OPlus Proprietary Charging ICs & Partitions**:
  - `VolDividerIcWorkModeSet`, `setBobStatus`, `setCV` (V12), `queryRgcpHboostInfo` (V12)
  - `getBcc*` / `setChgStatusToBcc`, `getBmsHeating*`, `getParallelChgMosTestResult`
  - `getPsyBatteryShort*`, `getBattShortIcOtpStatus`, `get*VbatDeviation`
  - `testKit*` (`/dev/chg_test_kit` absent)
  - `updateUiSohToPartion` (`oplusreserve1` absent), `getDeepSleepClustersSleepWake` (V12 AI subsystem absent), `getPowerbankInfo` (V12)
  - `setUsbEyeDiagram` / `getUsbCurrentEyeDiagram`
- **Ship Mode (`setShipMode`)**: Explicitly returns `-1`. Xiaomi `shipmode_count_reset` only resets a counter and is **not** equivalent to disconnecting battery power.
- **Bypass Charging via `input_suspend` (`ChgFuncFlag 24/25`)**: **Verified unsupported via `input_suspend` on `emerald`.** Live hardware testing confirmed `battery/input_suspend=1` suspends input power completely and drains the battery (`+454 mA` discharging) rather than passing VBUS through to the system. Keep `OPLUS_CHARGER_ALLOW_BYPASS=0` unless a separate charge-disable / VBUS pass-through node is discovered in `/sys/class/power_supply/battery/`.

## 2. Runtime Items Requiring On-Device Confirmation
1. **Sysfs Unit Scaling**: `adapter::status` normalizes µV/µA/µAh (`> 100_000` / `> 50_000`) to mV/mA/mAh. Confirm whether the ported OPlus `system_ext` framework (`vendor.oplus.hardware.charger-V12-java.jar`) expects mV/mA or µV/µA on every getter.
2. **UI Fast-Charge Policy**: Default `HonestStandard` reports `PD`/`PPS`/`QC` accurately; if ColorOS/OxygenOS SystemUI requires VOOC/SuperVOOC codes to show fast-charging animations, enable `OPLUS_CHARGER_UI_POLICY=oplus_compat`.
3. **Live Binder/Framework Integration**: The AArch64 PIE binary is built (`dist/odm/bin/hw/vendor.oplus.hardware.charger-V12-service`, linked against `libbinder_ndk.so`), and live Binder service registration + OPlus framework client testing on `emerald` remains to be executed on the ported ROM.
