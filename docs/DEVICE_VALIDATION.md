# Device Validation Report & Runbook (`emerald`)

## 1. Host-Side Verification & Build Summary (Completed)
- **Rust Toolchain:** `rustc 1.98.1`, `cargo 1.98.1`
- **Android NDK Build:** Built via `scripts/build_android.sh` using NDK `27.3.13750724` (`aarch64-linux-android31-clang`) + `emerald/system/lib64/libbinder_ndk.so`.
  - Output: `oplus-xiaomi-charger/dist/odm/bin/hw/vendor.oplus.hardware.charger-V12-service` (383 KB stripped ELF 64-bit PIE aarch64, SHA-256 `832d7cd482a5d6294d4788fea71e85c8c4358fd7b90b5b2ecb0976283dbf012b`)
  - Includes `--dump` support on Android and test-only `OPLUS_CHARGER_NO_VINTF=1` flag (default off, keeping `@VintfStability` enforced in production builds).
  - `DT_NEEDED`: `libbinder_ndk.so`, `liblog.so`, `libdl.so`, `libc.so` (only `@LIBBINDER_NDK` / `@LIBBINDER_NDK30`)
- **Host Unit & Integration Tests:** `cargo test --all-targets` (14/14 passed)
  - `tests/dispatcher_contract.rs`: verifies all 134 AIDL V12 transaction codes (`1..=134`), `getInterfaceVersion` (`12`), `getInterfaceHash` (`868f0bbef40e886a9d0f2c16520c828858cc2980`), unknown transaction rejection, and `testKitFeatureTestResult` (`String` then `int32` wire order).
  - `tests/adapter_mapping.rs`: verifies `setPsyMmiChgEn` polarity inversion, `setShipMode` safety rejection, unit normalization, `HonestStandard` vs `OplusCompatIcon` fast-charge classification, bypass gating, and `queryChargeInfo` formatting.
  - `tests/sysfs_integration.rs`: verifies mock `emerald` sysfs filesystem reads/writes, missing-node sentinel handling, corrupt-data safety, allowlist enforcement, path-traversal rejection, 4 KiB bounded reads, and real captured `emerald` unplugged + 67W PD snapshots.

---

## 2. Live `emerald` Sysfs Probe Results (Captured via Termux + Root)

**Device:** `ro.product.device = emerald`, `ro.board.platform = mt6789`

| Sysfs Node | Discharging (Unplugged) | Charging (67W PD) | Verified Unit / Behavior |
|---|---:|---:|---|
| `/sys/class/power_supply/battery/status` | `Discharging` | `Charging` | String |
| `/sys/class/power_supply/battery/capacity` | `93` | `93` | % |
| `/sys/class/power_supply/battery/temp` | `390` | `390` | `0.1 °C` (`39.0 °C`) |
| `/sys/class/power_supply/battery/voltage_now` | `4170000` | `4260000` | **µV** (`4170` / `4260 mV`) |
| `/sys/class/power_supply/battery/current_now` | `562000` | `-1060000` | **µA** (`+` discharging, `-` charging) |
| `/sys/class/power_supply/battery/cycle_count` | `1359` | `1359` | Cycles |
| `/sys/class/power_supply/battery/charge_full` | `3571000` | `3571000` | **µAh** (`3571 mAh`) |
| `/sys/class/power_supply/battery/charge_control_limit` | `12` | `12` | Integer |
| `/sys/class/power_supply/battery/input_suspend` | `0` | `0` | `0` = active |
| `/sys/class/power_supply/battery/night_charging` | `0` | `0` | `0` = off |
| `/sys/class/power_supply/battery/smart_chg` | `8` | `8` | Integer |
| `/sys/class/power_supply/bms/authentic` | `1` | `1` | `1` = authentic |
| `/sys/class/power_supply/bms/soh` | `80` | `80` | % |
| `/sys/class/power_supply/bms/soc_decimal` | `0` | `0` | Integer |
| `/sys/class/power_supply/bms/fastcharge_mode` | `0` | `1` | `0`/`1` |
| `/sys/class/power_supply/usb/online` | `0` | `1` | `0`/`1` |
| `/sys/class/power_supply/usb/real_type` | `None` | `USB_PD` | Authoritative adapter type (`usb/type` stays `USB_PD` when unplugged) |
| `/sys/class/power_supply/usb/voltage_now` | `0` | `8662` | **mV** (`8.662 V`) |
| `/sys/class/power_supply/usb/current_now` | `0` | `1109` | **mA** (`1.109 A`) |
| `/sys/class/power_supply/usb/quick_charge_type` | `-22` | `4` | `-22` when unplugged; `4` on 67W PD |
| `/sys/class/power_supply/usb/power_max` | `0` | `67` | **Watts** (`67 W`) |

**Confirmed `<missing>` Nodes on `emerald`:** `battery/charge_now`, `usb/input_current_now`, `usb/apdo_max`, `ac/online`, `ac/type`, `main/cool_mode`, `/sys/devices/platform/battery/Charging_CallState`.

**Verified `/sys/class/power_supply/` Classes on `emerald`:**
- `battery` -> `soc:hq_chg_manager/power_supply/battery`
- `bms` -> `11f00000.i2c/i2c-7/7-0055/power_supply/bms`
- `sc-cp-master` -> `1101a000.i2c/i2c-6/6-006d/power_supply/sc-cp-master`
- `sc-cp-slave` -> `11f00000.i2c/i2c-7/7-006d/power_supply/sc-cp-slave`
- `usb` -> `soc:hq_chg_manager/power_supply/usb`
(No `ac`, `main`, or `wireless` power supply exists.)

**Complete `/sys/class/power_supply/battery/` Attribute Inventory (31 entries, observed on `emerald`):**
`capacity`, `charge_control_limit`, `charge_control_limit_max`, `charge_counter`, `charge_full`, `charge_full_design`, `charge_type`, `constant_charge_current_max`, `current_now`, `cycle_count`, `device`, `health`, `input_suspend`, `model_name`, `night_charging`, `power`, `present`, `shipmode_count_reset`, `smart_batt`, `smart_chg`, `soc_decimal`, `soc_decimal_rate`, `status`, `subsystem`, `temp`, `technology`, `type`, `uevent`, `voltage_max`, `voltage_now`, `wakeup24`.
- `battery/charge_counter` backs `getPsyBatteryRm()`.
- `battery/soc_decimal` is exposed directly under `battery/` (and checked alongside `bms/soc_decimal`).
- Confirmed no dedicated `charging_enabled` / `charge_disable` VBUS pass-through node exists.

### 2.1 Live `input_suspend` Control & Bypass Test (Hardware-Validated)
Executed on `emerald` with charger attached:
- **Before (`input_suspend=0`):** `current_now = -1900000` µA (`-1900 mA`), `status = Charging`, `usb/online = 1`
- **Suspended (`input_suspend=1`, +3s):** `current_now = 454000` µA (`+454 mA` **discharging**), `status = Not charging`, `usb/online = 1`
- **Restored (`input_suspend=0`, +2s):** `current_now = -645000` µA (`-645 mA`), `status = Charging`, `usb/online = 1`

**Hardware Verdict:**
1. **`setPsyMmiChgEn` (`"0"` <-> `input_suspend=1`, `"1"` <-> `input_suspend=0`):** **Hardware-validated** — cleanly pauses and resumes charging on `emerald`.
2. **Bypass Charging (`ChgFuncFlag 24/25`) via `input_suspend`:** **NOT safe / NOT true bypass** — `input_suspend=1` cuts buck input and causes battery drain (`+454 mA`). **`OPLUS_CHARGER_ALLOW_BYPASS=0` MUST remain disabled** unless a dedicated VBUS pass-through node is discovered in `/sys/class/power_supply/battery/`.

### 2.2 Live Android Binder & AIDL V12 IPC Validation (Hardware-Validated on `emerald`)

Executed directly on rooted stock `emerald` via Termux (`su -c`):

1. **`--dump` Direct Sysfs Self-Test (`vendor.oplus.hardware.charger-V12-service --dump`):**
   - `oplus-xiaomi-charger AIDL v12 hash=868f0bbef40e886a9d0f2c16520c828858cc2980`
   - `sysfs_root=/ present_nodes=26 missing_nodes=12 bypass_enabled=false`
   - Telemetry read live from kernel sysfs: `battery_capacity=100`, `battery_voltage_now=4442`, `battery_temp=411`, `battery_current_now=-1646`, `battery_status=2`, `usb_input_current_now=1293`, `battery_authenticate=1`, `battery_charge_technology=5`, `usb_fast_chg_type=1`, `battery_ppschg_ing=1`, `battery_ppschg_power=67`, `chargerUSBOnline=true`, `chargerAcOnline=true`, `chargerWirelessOnline=false`, `charger_type=USB_PD`, `battery_uisoh=80`.
2. **`@VintfStability` Enforcement Check (without `OPLUS_CHARGER_NO_VINTF`):**
   - Running with `OPLUS_CHARGER_INSTANCE=test` against stock `emerald` (whose stock VINTF manifest does not declare `vendor.oplus.hardware.charger.ICharger`) returned `-3` from `AServiceManager_addService`, confirming `AIBinder_markVintfStability()` is properly active for production ROM builds.
3. **Live Binder IPC Side-by-Side Test (`OPLUS_CHARGER_INSTANCE=test OPLUS_CHARGER_NO_VINTF=1`):**
   - `service list | grep -i oplus`: registered `325 vendor.oplus.hardware.charger.ICharger/test: [vendor.oplus.hardware.charger.ICharger]`.
   - `dumpsys vendor.oplus.hardware.charger.ICharger/test`: invoked live Binder `onDump` telemetry (`battery_capacity=100`, `battery_voltage_now=4449`, `battery_temp=411`, `battery_current_now=-1705`, `usb_input_current_now=1262`, `battery_ppschg_ing=1`, `battery_ppschg_power=67`, `charger_type=USB_PD`, `battery_uisoh=80`).
   - `service call ... 16777215`: returned `00000000 0000000c` (`version = 12`).
   - `service call ... 16777214`: returned `868f0bbef40e886a9d0f2c16520c828858cc2980` (exact stock AIDL V12 interface hash).
   - `service call ... 31` (`getPsyBatteryCapacity`): returned `00000000 00000064` (`100`).
   - `service call ... 79` (`queryChargeInfo`): returned full live UTF-16LE `key=value` telemetry payload (`battery_capacity=100` ... `battery_uisoh=80`).

---

## 3. Remaining On-Device Hardware Validation (OPlus Port ROM Integration)

1. **Completed on Stock `emerald` (Termux + Root):**
   - [x] Full `/sys/class/power_supply/battery/` attribute inventory captured (31 entries)
   - [x] `input_suspend` (`setPsyMmiChgEn` target) suspends and resumes charging cleanly on hardware (`-1900 mA` -> `+454 mA` -> `-645 mA`)
   - [x] `--dump` telemetry verified against live sysfs (`present_nodes=26`, `missing_nodes=12`)
   - [x] Binder registration, `dumpsys`, `@VintfStability` VINTF check, and AIDL V12 transactions (`16777215`, `16777214`, `31`, `79`) validated on hardware

2. **Full Service Validation (after staging into OPlus Port ROM `/odm` with VINTF manifest & init `.rc`):**
   ```sh
   ./oplus-xiaomi-charger/scripts/validate_on_device.sh
   ```
   Checklist:
   - [ ] `service list` lists `vendor.oplus.hardware.charger.ICharger/default` (with `OPLUS_CHARGER_NO_VINTF` unset so `@VintfStability` is active)
   - [ ] `micharge@1.0-service` continues running without conflict
   - [x] `dumpsys` returns accurate battery level, temperature, voltage, current (validated on `/test`; confirm `/default` after ROM staging)
   - [ ] Zero SELinux `avc: denied` errors in enforcing mode and stable across reboot
