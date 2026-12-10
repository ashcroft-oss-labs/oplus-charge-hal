# Phase 1 — OPlus Charger HAL Reverse Engineering (`vendor.oplus.hardware.charger-V12-service`)

**Target Binary:** `/teamspace/studios/this_studio/port/x8/odm/bin/hw/vendor.oplus.hardware.charger-V12-service`  
**Interface Library:** `/teamspace/studios/this_studio/port/x8/odm/lib64/vendor.oplus.hardware.charger-V12-ndk.so`  
**Machine-Readable Inventory:** [01-oplus-interface-inventory.json](file:///teamspace/studios/this_studio/oss/charger-hal/research/01-oplus-interface-inventory.json)

---

## 1. Interface Identification

### 1.1 Exact AIDL Package, Interface, Version, and Hash
Reverse engineering of `vendor.oplus.hardware.charger-V12-ndk.so` (via ELF symbols, `BnCharger::createBinder`, `BnCharger::getInterfaceVersion`, `BnCharger::getInterfaceHash`, and `onTransact`) establishes:

| Field | Observed Value | Evidence |
|---|---|---|
| Package | `vendor.oplus.hardware.charger` | `manifest_oplus_charger_aidl.xml`, `ICharger::descriptor` |
| Interface Descriptor | `vendor.oplus.hardware.charger.ICharger` | `ICharger::descriptor` |
| Service Instance Name | `vendor.oplus.hardware.charger.ICharger/default` | `main()` (`AServiceManager_addService`) & `manifest_oplus_charger_aidl.xml` |
| Stability | `@VintfStability` | `BnCharger::createBinder()` calls `AIBinder_markVintfStability()` |
| Active AIDL Version | `12` (`0xc`) | `BnCharger::getInterfaceVersion` & `onTransact` (`0x00ffffff`) |
| Active Interface Hash | `868f0bbef40e886a9d0f2c16520c828858cc2980` | `BnCharger::getInterfaceHash` & `onTransact` (`0x00fffffe`) |
| AIDL Methods Count | `134` (transaction codes `1..134`) | Verified via `onTransact` (`1..0x86`) and `BpCharger` AArch64 `MOVZ W1, #imm16` |
| Parcelables | `vendor.oplus.hardware.charger.testKitFeatureTestResult` | `readFromParcel` / `writeToParcel` (`String` + `int32`) |
| Enum Parameters | `ChgFuncFlag` (`int32` backing type, `0..48` observed in `chgFuncMapInit`) | `getChgConfig` / `setChgConfig` |

### 1.2 Relationship Across `V9`, `V11`, `V12`, and `@1.0` Libraries
- **`V9-ndk.so`** (130 methods, hash `158dcbbfec4d4f60e5eef140694923c347514336`) and **`V11-ndk.so`** (130 methods, hash `046dfc7a9ca30bfca848ced6e9474f47437b0db7`) share **130/130 identical method signatures and transaction codes `1..130`** with `V12-ndk.so`.
- **`V12-ndk.so`** is strictly an **interface dependency** of `vendor.oplus.hardware.charger-V12-service` (`DT_NEEDED`). It appends 4 methods at transaction codes `131..134`:
  - `131`: `queryRgcpHboostInfo() -> String`
  - `132`: `setCV(int, int) -> String`
  - `133`: `getDeepSleepClustersSleepWake() -> String`
  - `134`: `getPowerbankInfo(String, int) -> String`
- **`V9-ndk.so`** is only a `DT_NEEDED` of camera libs (`libocam_mvgsat.so`, `mt6991/libocam_main_hal.so`) with zero imported charger symbols.
- **`vendor.oplus.hardware.charger@1.0.so`** (legacy HIDL, 123 methods) has **zero consumers** in `odm/` and is not declared in VINTF.
- **Wire Compatibility Note:** Because AIDL assigns transaction codes in declaration order and V12 preserves codes `1..130` identically to V9/V11, a V12 service is wire-compatible with V9, V11, and V12 clients on all shared methods (unless a client rejects the version/hash check).

### 1.3 Divergence from Reference Repository (`Xia-s-Projekt/oplus-charger-hal`)
| Aspect | `Xia-s-Projekt/oplus-charger-hal` | Shipped `port/x8` (`V12-service`) |
|---|---|---|
| AIDL Version | V6 (130 methods) | **V12 (134 methods)** |
| Interface Hash | V6 hash | **`868f0bbef40e886a9d0f2c16520c828858cc2980`** |
| Extra V12 Methods | Absent | Codes `131..134` (`queryRgcpHboostInfo`, `setCV`, `getDeepSleepClustersSleepWake`, `getPowerbankInfo`) |
| Internal Subsystems | Single-class C++/Rust sysfs reader | `ChargerInfo` cached map + `ChgFuncFlag` map (`0..48`) + AI/FG/EIS/BDD subsystems |
| Hardware Assumptions | Transsion / `/sys/class/oplus_chg/*` | OPlus MT6991 + dual-cell + proprietary kernel drivers (`/dev/oplus_chg`, `oplus_chg` sysfs) |

---

## 2. Runtime Architecture

### 2.1 Initialization & Binder Registration (`main()` at `0x160bf0`)
From Ghidra decompilation of `vendor.oplus.hardware.charger-V12-service`:
1. Calls `ABinderProcess_setThreadPoolMaxThreadCount(0)` (uses default threadpool behavior).
2. Constructs `Charger` (`0x15c0dc`), which inherits `BnCharger` and instantiates `ChargerInfo` (spawning `chargerInfoUpdateThread` to poll `/sys/class/oplus_chg/*` and `/sys/class/power_supply/*` cached nodes).
3. Calls `createAndStartDtAi()` (AI plug/dwell/deep-sleep subsystem; logs error and continues if unavailable).
4. Invokes initial health/config setup including `chgFuncMapInit()` (populates the `std::map<ChgFuncFlag, std::function<...>>` tables for `getChgConfig` / `setChgConfig`) and `chgDualCellsProtInit()`.
5. Instantiates ~13 background monitor/algorithm objects (`WlsDisconnectCheck`, `BmsHeatingCheck`, `ChgReserveCheck`, `ChargeTimeUpdate`, `ChgDetectionCheck`, `BatteryLogUpdate`, `BatteryChargeControl`, `BatterySiliconLoss`, `BatteryEIS`, `BatteryDischargeControl`, `BatteryEcoDesign`, `ChgAntiExpansionAlgorithm`, `BatteryDamageDetection`).
6. Builds service name `ICharger::descriptor + "/default"` (`"vendor.oplus.hardware.charger.ICharger/default"`).
7. Obtains `AIBinder*` via `BnCInterface<ICharger>::asBinder()` (internally `BnCharger::createBinder()` calls `AIBinder_new` + `AIBinder_markVintfStability()`).
8. Calls `AServiceManager_addService(binder, "vendor.oplus.hardware.charger.ICharger/default")`, logs `"registerChargerService %d"`, asserts if non-zero, then enters `ABinderProcess_joinThreadPool()`.

### 2.2 Error Handling & Sentinel Semantics
Decompilation of `Charger::*` methods shows:
- Methods return `AStatus_newOk()` (`STATUS_OK`) even when a sysfs node is missing or unreadable.
- Failed integer reads return **`i32::MIN` (`0x80000000`, `-2147483648`)** via the output pointer (`int*`).
- Failed writes typically return negative status (`-1` or `0x80000003` depending on helper) via the output `int*` while keeping Binder `ScopedAStatus` OK.
- `getChgConfig` with an unregistered `ChgFuncFlag` logs `"chgGetFuncMap ERR, Flag corresponding function is not loaded"`, assigns an empty string (or fallback), and returns `AStatus_newOk()`.

### 2.3 Init RC, VINTF, Permissions, and SELinux
- **Init RC** (`odm/etc/init/vendor.oplus.hardware.charger-V12-service.rc`):
  ```
  service oplus_charger_hal_service /odm/bin/hw/vendor.oplus.hardware.charger-V12-service
      interface aidl vendor.oplus.hardware.charger.ICharger/default
      class hal
      user system
      group system
  ```
  The RC also starts `wlschgd`, `gauged`, and `ufcsd` (`oneshot`), and runs extensive `chown system system` / `chmod` on `/sys/class/oplus_chg/*`, `/sys/class/power_supply/battery/{current_now,time_to_full_now}`, `/dev/oplus_batt_*_fg`, and `/proc/*` on `early-boot`, `init`, `boot`, `charger`, and `sys.boot_completed=1`.
- **VINTF** (`odm/etc/vintf/manifest/manifest_oplus_charger_aidl.xml`): Declares AIDL HAL `vendor.oplus.hardware.charger`, version `12`, `<fqname>ICharger/default</fqname>`.
- **Permissions** (`odm/etc/permissions/vendor-oplus-hardware-charger.xml`): Exposes Java AIDL libraries `vendor.oplus.hardware.charger-V1` and `vendor.oplus.hardware.charger` (`vendor.oplus.hardware.charger-V12-java.jar`).
- **SELinux** (`port/x8/config/odm_file_contexts`): Labels binary as `u:object_r:hal_charger_oplus_exec:s0`. The HAL requires binder registration (`servicemanager` AIDL `add` / `find` for `system_server` & `system_app`) and sysfs R/W permissions (`sysfs_battery_supply`, `sysfs_usb_supply`, `sysfs`).

---

## 3. Functional Behavior Classification (134 Methods + 48 `ChgFuncFlag`s)

### 3.1 Summary by Category
| Category | Count | Key Methods & Behavior |
|---|---:|---|
| **Battery state** | 24 | `getPsyBatteryLevel` (`chip_soc`), `getPsyBatteryTemp` (`temp`), `getBatteryVoltageNow` (`voltage_now`), `getPsyBatteryCurrentNow` (`current_now`), `getPsyBatteryCC` (`batt_cc`/`battery_cc`), `getPsyBatteryFcc`, `getPsyBatteryRm`, `getUIsohValue`, `getBattAuthenticate`, `getPsyBatterySN`, `healthd_update_ui_soc_decimal` (`/proc/ui_soc_decimal`) |
| **Charging state** | 10 | `getPsyBatteryStatus` (`battery/status`), `getPsyUsbOnline`, `getPsyAcOnline`, `getPsyUsbStatus`, `getPsyOtgOnline`, `getWiredOtgOnline`, `getPsyPcPortOnline`, `getPsyTypeOrientation`, `queryChargeInfo` (multi-line `key=value\n` summary) |
| **Adapter identification** | 5 | `getAcType` (`ac/type`), `getUsbPrimalType` (`usb/primal_type`), `setUsbPrimalType`, `getChargerIdVolt`, `getDevinfoFastchg` (`/proc/devinfo/fastchg`) |
| **Fast charging** | 7 | `getFastCharge` (`ChargerInfo` `"fastCharge"`), `getPsyFastChgType`, `getBattVoocChgIng`, `getBattPPSChgIng`, `getBattPPSChgPower`, `getQuickModeGain`, `setFastchgFwUpdate` |
| **Charging technology** | 2 | `getPsyChargeTech` (`battery/charge_technology`), `setCustomSelectChgMode` (plus `getCustomSelectChgMode` under Charging control/state) |
| **Current & voltage reporting** | 5 | `getUsbInputCurrentNow` (`usb/input_current_now`), `getPsyInputCurrent`, `getPsyQGVbatDeviation`, `getQgVbatDeviation`, `getCpVbatDeviation` |
| **Charging control** | 22 | `setPsyMmiChgEn` (`battery/mmi_charging_enable`), `getPsyOtgSwitch`/`setPsyOtgSwitch` (`usb/otg_switch`), `setPsySlowChgEn`, `setSmartChgMode`/`getSmartChgMode`, `setChargingModeInGsmCall`/`getChargingModeInGsmCall`, `setChargerControl`/`getChargerControl`, `setShipMode`, `setChargeEMMode`, `setChgConfig`/`getChgConfig` (`ChgFuncFlag` mux), `setCV` (V12) |
| **Thermal** | 6 | `getChargerCoolDown`/`setChargerCoolDown` (`battery/cool_down`), `setSmartCoolDown`, `setTbattPwrOff`, `getBmsHeatingStatus`, `getBmsHeatingRunningStatus` |
| **Bypass charging (via `ChgFuncFlag`)** | 2 flags | `ChgFuncFlag 24` (`getChgBypassStatus` via `ChargerInfo` `"bypassChgStatus"`), `ChgFuncFlag 25` (`setChgBypass` writing `/sys/class/oplus_chg/common/plc`) |
| **Wireless charging** | 27 | `getWireless*`, `setWireless*`, `getPsyWireless*`, `queryWlsPencilInfo`, `setWlsThirdPartitionInfo` |
| **Diagnostics & TestKit** | 17 | `testKitGetFeatureNum`/`Name`/`List`/`Test` (`/dev/chg_test_kit`), `getBcc*`, `setChgStatusToBcc`, `*ChargerLog*`, `setChgOlcConfig`/`getChgOlcConfig`, `setUsbEyeDiagram`/`getUsbCurrentEyeDiagram`, `getParallelChgMosTestResult` |
| **OPlus proprietary** | 9 | `chgExchangeMesgInit`, `chgExchangeSohMesgInit`, `chgDualCellsProtInit` (internal), `setChgRusConfig`, `notifyScreenStatus`, `getTimeZone` (unused by AIDL? — present as `Charger::` helper, not in 134 AIDL codes), `queryRgcpHboostInfo` (V12), `getDeepSleepClustersSleepWake` (V12 AI), `getPowerbankInfo` (V12) |

### 3.2 `ChgFuncFlag` Multiplexed Operations (`getChgConfig` / `setChgConfig`)
`Charger::chgFuncMapInit` (`0x15ae30`) registers **48 flag IDs** (`0..48`, skipping `7`) covering **49 handlers**:
- **UI & Power Display (`0..4`)**: `getUiChgIconType` (0), `getUiPowerValue` (1), `getDevicePowerValue` (2), `getAdapterPowerValue` (3), `getCpaPowerValue` (4).
- **Charging Limits & Battery Protection (`5, 13, 14, 17, 20`)**: `setChgUpLimitValue` (5), `setRechgSocEnableThreshold` (13), `setChgUpLimitState` (14), `getDeepDischgCountsValue` (17), `getPsyUICycleCount` (20).
- **Bypass Charging (`24, 25`)**: `getChgBypassStatus` (24), `setChgBypass` (25).
- **Capability Discovery (`31`)**: `checkFlagSupport` (31) — queries which `ChgFuncFlag` features are supported.
- **Charging Info & Path (`29, 30, 32`)**: `getChargerInfo` (29), `getChargerInfoUpdate` (30), `setChgPath` (32).
- **Other OPlus-Specific Flags**: `getIsSingleHyperSupport` (6), `getEcoDesignSupport` (8), `getPsyBattManuDate` (9), `getBattFirstUsageDate` (10/11), `clearBattDataAfter911` (12), `getBatteryStatusPmVph` (15), `getBatteryStatusPmVbat` (16), `getAntiExpansionInfo` (18/19), `getBatteryType` (21), `WirelessPencilQCali` (22), `getPsyBattGaugeType` (23), `RxDisable` (26/27), `getBatterySecIcTestStatus` (28), `getGaugeCarC` (33), `setBtInfo` (34), `getBddLeakCurr` (35), `ReverseChgInfo` (36/37), `setWlspenInfo` (38), `setWlspenDischgSoc` (39), `getVdmInfo` (40), `setPencilTxChargeDisable` (41), `BsBlindCfg` (42/43), `Powerbank` (44..47), `setFanThermalCurve` (48).

---

## 4. Framework Compatibility Classification

Because `~/port/x8/payload.bin` (`system` / `system_ext` containing `vendor.oplus.hardware.charger-V12-java.jar` and framework services) has not yet been extracted, requirement tiers below combine binary evidence with standard OPlus ColorOS/OxygenOS framework expectations (`?` denotes items to double-check once `system_ext` JARs or live ROM logs are inspected):

1. **Required Operations (28 methods + key `ChgFuncFlag`s)**:
   - Core battery/charger telemetry: `getPsyBatteryStatus`, `getPsyBatteryLevel`, `getPsyBatteryTemp`, `getBatteryVoltageNow`, `getPsyBatteryCurrentNow`, `getPsyUsbOnline`, `getPsyAcOnline`, `getUsbInputCurrentNow`, `getPsyInputCurrent`, `getPsyBatteryCC`, `getPsyBatteryFcc`, `getUIsohValue`, `getBattAuthenticate`, `healthd_update_ui_soc_decimal`.
   - Fast-charge & UI reporting: `getFastCharge`, `getPsyFastChgType`, `getPsyChargeTech`, `getAcType`, `getUsbPrimalType`, `queryChargeInfo`, `getChgConfig` / `setChgConfig` (especially `ChgFuncFlag 0..4, 5, 14, 20, 24, 25, 29, 30, 31`).
   - Core control: `setPsyMmiChgEn`, `getPsyOtgOnline`, `getPsyOtgSwitch`, `setPsyOtgSwitch`, `getChargerCoolDown`, `setChargerCoolDown`.
2. **Optional Operations (16 methods)**:
   - `getPsyBatteryRm`, `getPsyBatteryNotify`, `getWiredOtgOnline`, `getPsyPcPortOnline`, `getSmartChgMode`, `setSmartChgMode`, `setPsySlowChgEn`, `getChargingModeInGsmCall`, `setChargingModeInGsmCall`, `notifyScreenStatus`, `getPsyBatterySN`, `getBattPPSChgIng`, `getBattPPSChgPower`, `getBattVoocChgIng`, `getChargerControl`, `setChargerControl`.
3. **Unsupported Operations on `emerald` Hardware (56 methods)**:
   - All 27 wireless/pencil methods (no wireless coil/IC on `emerald`).
   - OPlus-proprietary kernel/IC/AI/partition operations: `VolDividerIcWorkModeSet`, `setBobStatus`, `setCV`, `queryRgcpHboostInfo`, `getDeepSleepClustersSleepWake`, `getPowerbankInfo`, `getBcc*`, `setChgStatusToBcc`, `getBmsHeating*`, `getParallelChgMosTestResult`, `getPsyBatteryShort*`, `getBattShortIcOtpStatus`, `getBattSubCurrent`, `get*VbatDeviation`, `setUsbEyeDiagram`, `getUsbCurrentEyeDiagram`, `setSuperEndurance*`, `updateUiSohToPartion`, `chgExchange*`, `setFastchgFwUpdate`, `setUisohDebugInfo`, `getUisohDebugParameterInfo`.
4. **Unknown / Needs Framework Verification (34 methods)**:
   - Methods such as `getBattParamNoplug`, `getChargerIdVolt`, `getChargerLog`, `setChargerLog`, `getChargerCriticalLog`, `setChargerCriticalLog`, `getCustomSelectChgMode`, `setCustomSelectChgMode`, `getDevinfoFastchg`, `getPsyBatteryHmac`, `getPsyBatteryPchg`, `getPsyBatteryPchgResetCount`, `getPsyTypeOrientation`, `getPsyUsbStatus`, `getQuickModeGain`, `getReserveSocDebug`, `setReserveSocDebug`, `setChargerCycle`, `setChargeEMMode`, `setChargerFactoryModeTest`, `setShipMode`, `setSmartCoolDown`, `setTbattPwrOff`, `setUsbPrimalType`, `setBatteryLogPush`, `setChgOlcConfig`, `getChgOlcConfig`, `setChgRusConfig`, `nightstandby`, and `testKit*` (4 methods). Whether the ported ROM framework invokes any of these at boot or in Settings/GameSpace should be checked against `system_ext` or `logcat` during bringup.
