# oplus-xiaomi-charger

Rust compatibility bridge implementing the **OPlus `vendor.oplus.hardware.charger.ICharger` V12 `@VintfStability` AIDL** interface backed directly by **Xiaomi `emerald` (MT6789)** userspace `/sys/class/power_supply/*` nodes.

## Architecture
- **Layer A (`src/binder.rs`, `src/service.rs`, `src/aidl.rs`)**: Pure-Rust FFI over `libbinder_ndk.so`, calling `AIBinder_markVintfStability()`, registering `vendor.oplus.hardware.charger.ICharger/default`, and dispatching all 134 V12 transactions (`1..=134`) plus `0x00fffffe` (`getInterfaceHash`) and `0x00ffffff` (`getInterfaceVersion`).
- **Layer B (`src/adapter/`)**: Translates OPlus calls to Xiaomi semantics (e.g., `setPsyMmiChgEn` polarity inversion to `battery/input_suspend`, unit normalization, honest fast-charge reporting, `ChgFuncFlag` dispatch, and `queryChargeInfo` formatting) while returning safe sentinels (`i32::MIN`, `-1`, `""`) for unsupported features.
- **Layer C (`src/backend/`, `src/sysfs/`)**: Safe bounded sysfs reader (4 KiB max) and allowlisted writer targeting canonical `/sys/class/power_supply/*` paths.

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
2. Build linked release binary using Android NDK r25+ / API 31+ and `emerald`'s `libbinder_ndk.so`:
   ```sh
   export ANDROID_NDK_ROOT=/path/to/android-ndk
   ./scripts/build_android.sh
   ```
   Output is staged to `dist/odm/bin/hw/vendor.oplus.hardware.charger-V12-service`.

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
