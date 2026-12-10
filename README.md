# oplus-charge-hal

Rust compatibility bridge implementing the **OPlus `vendor.oplus.hardware.charger.ICharger` V12 (`@VintfStability`) AIDL** interface backed directly by **Xiaomi `emerald` (MT6789)** userspace `/sys/class/power_supply/*` nodes.

## Architecture
- **Layer A (`src/binder.rs`, `src/service.rs`, `src/aidl.rs`)**: Pure-Rust FFI over `libbinder_ndk.so`, calling `AIBinder_markVintfStability()`, registering `vendor.oplus.hardware.charger.ICharger/default`, and dispatching all 134 V12 transactions (`1..=134`) plus `0x00fffffe` (`getInterfaceHash`) and `0x00ffffff` (`getInterfaceVersion`).
- **Layer B (`src/adapter/`)**: Translates OPlus calls to Xiaomi semantics (`setPsyMmiChgEn` polarity inversion to `battery/input_suspend`, unit normalization, honest fast-charge reporting, `ChgFuncFlag` dispatch, and `queryChargeInfo` formatting) while returning safe sentinels (`i32::MIN`, `-1`, `""`) for unsupported features.
- **Layer C (`src/backend/`, `src/sysfs/`)**: Safe bounded sysfs reader (4 KiB max) and allowlisted writer targeting canonical `/sys/class/power_supply/*` paths.

## Repository Layout
- [`src/`](src/) & [`tests/`](tests/) — Rust crate (`oplus-xiaomi-charger`, binary `oplus-charger-v12-service` staged as `vendor.oplus.hardware.charger-V12-service`) and host test suite.
- [`aidl/`](aidl/) — `vendor.oplus.hardware.charger` V12 AIDL definitions (`ICharger.aidl`, `ChgFuncFlag.aidl`, `testKitFeatureTestResult.aidl`).
- [`init/`](init/), [`vintf/`](vintf/), [`permissions/`](permissions/), [`sepolicy/`](sepolicy/), [`scripts/`](scripts/) — Android ODM init `.rc`, VINTF manifest fragment, permissions XML, SELinux policy files, and build/validation scripts.
- [`docs/DEVICE_VALIDATION.md`](docs/DEVICE_VALIDATION.md) & [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md) — Hardware probe data, live `input_suspend` validation, on-device Binder AIDL V12 IPC test report, and documented caveats.
- [`research/`](research/) — Reverse-engineering artifact inventory, OPlus V12 HAL interface analysis (`01-oplus-interface-inventory.json`), Xiaomi `micharge` analysis, compatibility matrix, and architecture notes.

## Verified Status (`emerald`, MT6789)
- **Host tests (`cargo test --all-targets`):** 14/14 passing (`adapter_mapping`, `dispatcher_contract`, `sysfs_integration`), zero external Cargo dependencies.
- **Live sysfs & charging control:** `battery/*`, `bms/*`, and `usb/*` nodes probed on stock `emerald`; `setPsyMmiChgEn` (`battery/input_suspend`) hardware-validated.
- **Live Android Binder IPC:** Verified on rooted `emerald` (`service list`, `dumpsys`, `getInterfaceVersion` = `12`, `getInterfaceHash` = `868f0bbef40e886a9d0f2c16520c828858cc2980`, `getPsyBatteryCapacity`, `queryChargeInfo`), plus `@VintfStability` enforcement check.

## Host Build & Test (Linux x86_64)
Zero external crates are required:
```sh
cargo test --all-targets
cargo run -- --dump   # optional diagnostic smoke test
```

## Android Cross-Compilation (`aarch64-linux-android`)
1. Verify compilation without NDK linker:
   ```sh
   cargo check --target aarch64-linux-android --all-targets
   ```
2. Build linked release binary using Android NDK r25+ / API 31+ (`build_android.sh` auto-detects NDK and generates a versioned `libbinder_ndk.so` LLNDK stub automatically unless `LIBBINDER_NDK` is explicitly provided):
   ```sh
   export ANDROID_NDK_ROOT=/path/to/android-ndk   # optional if auto-detected
   ./scripts/build_android.sh
   ```
   Output binary is staged to `dist/odm/bin/hw/vendor.oplus.hardware.charger-V12-service`.
3. Pack the full ready-to-flash/stage ODM & SEPolicy zip archives:
   ```sh
   ./scripts/package_odm.sh
   ```

## GitHub Actions & Release Package
Workflow [`.github/workflows/build.yml`](.github/workflows/build.yml) runs `cargo test --all-targets`, compiles the Android binary, and packs:
- `oplus-charger-v12-odm.zip`:
  ```text
  odm/
  ├── bin/hw/vendor.oplus.hardware.charger-V12-service
  └── etc/
      ├── init/vendor.oplus.hardware.charger-V12-service.rc
      ├── permissions/vendor-oplus-hardware-charger.xml
      └── vintf/manifest/manifest_oplus_charger_aidl.xml
  ```
- `oplus-charger-v12-sepolicy.zip` (`sepolicy/*`)
- `SHA256SUMS.txt`

To publish a GitHub Release automatically, either push a tag (`git tag prod-YYYYMMDD && git push --tags`) or run **Actions -> Build & Package OPlus Charger HAL V12 -> Run workflow** with `create_release` enabled.

## Runtime Environment Variables
| Variable | Default | Purpose |
|---|---|---|
| `OPLUS_CHARGER_SYSFS_ROOT` | `/` | Sysfs root prefix (override for testing) |
| `OPLUS_CHARGER_INSTANCE` | `default` | AIDL instance suffix (`test` allows side-by-side testing) |
| `OPLUS_CHARGER_ALLOW_BYPASS` | `0` | Enable `ChgFuncFlag 24/25` bypass via `input_suspend` (keep `0` on `emerald`: `input_suspend=1` cuts VBUS input and causes battery discharge) |
| `OPLUS_CHARGER_UI_POLICY` | `honest` | `honest` (PD/PPS/QC) or `oplus_compat` (VOOC/SVOOC UI tier mapping) |
| `OPLUS_CHARGER_DEVICE_MAX_W` | `67` | Reported device max charging wattage (`ChgFuncFlag 2`) |
| `OPLUS_CHARGER_DEBUG` | `0` | Enable verbose debug logs (`1` or `true`) |
| `OPLUS_CHARGER_NO_VINTF` | `0` | Test-only: skip `AIBinder_markVintfStability` when testing on stock ROMs without VINTF manifest (never enable in production) |

## Installation & Rollback (Target `emerald` ODM)
1. Preserve original ODM/vendor files before deploying. Do **not** remove `vendor.xiaomi.hardware.micharge@1.0-service`.
2. Stage:
   - `dist/odm/bin/hw/vendor.oplus.hardware.charger-V12-service` -> `/odm/bin/hw/` (`0755`, `u:object_r:hal_charger_oplus_exec:s0`)
   - `init/vendor.oplus.hardware.charger-V12-service.rc` -> `/odm/etc/init/`
   - `vintf/manifest_oplus_charger_aidl.xml` -> `/odm/etc/vintf/manifest/`
   - `permissions/vendor-oplus-hardware-charger.xml` -> `/odm/etc/permissions/`
   - Merge `sepolicy/*` into ODM/vendor SELinux policy.
3. Rollback: restore the original binary/RC/manifest backup or disable `oplus_charger_hal_service` in init RC.

See [`docs/DEVICE_VALIDATION.md`](docs/DEVICE_VALIDATION.md), [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md), and [`research/`](research/) for hardware validation details and caveats.
