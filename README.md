# oplus-charge-hal

Rust compatibility bridge implementing the **OPlus `vendor.oplus.hardware.charger.ICharger` V12 (`@VintfStability`) AIDL** interface backed directly by **Xiaomi `emerald` (MT6789)** userspace `/sys/class/power_supply/*` nodes.

## Repository Layout
- [`oplus-xiaomi-charger/`](oplus-xiaomi-charger/README.md) — Rust crate (`oplus-xiaomi-charger`, binary `oplus-charger-v12-service` / `vendor.oplus.hardware.charger-V12-service`), AIDL definitions, init `.rc`, VINTF manifest fragment, permissions XML, SEPolicy, tests, and Android build/validation scripts.
- [`docs/DEVICE_VALIDATION.md`](docs/DEVICE_VALIDATION.md) — Hardware probe results, live `input_suspend` control validation, and on-device Binder AIDL V12 IPC test report on `emerald`.
- [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md) — Documented hardware/sysfs gaps, telemetry limits, and runtime caveats.
- [`research/`](research/) — Reverse-engineering artifact inventory, OPlus V12 HAL interface analysis (`01-oplus-interface-inventory.json`), Xiaomi `micharge` analysis, compatibility matrix, and Rust architecture notes.

## Verified Status (`emerald`, MT6789)
- **Host tests (`cargo test --all-targets`):** 14/14 passing (`adapter_mapping`, `dispatcher_contract`, `sysfs_integration`), zero external Cargo dependencies.
- **Live sysfs & charging control:** `battery/*`, `bms/*`, and `usb/*` nodes probed on stock `emerald`; `setPsyMmiChgEn` (`battery/input_suspend`) hardware-validated.
- **Live Android Binder IPC:** Verified on rooted `emerald` (`service list`, `dumpsys`, `getInterfaceVersion` = `12`, `getInterfaceHash` = `868f0bbef40e886a9d0f2c16520c828858cc2980`, `getPsyBatteryCapacity`, `queryChargeInfo`), plus `@VintfStability` enforcement check.

## Quick Start
Run host unit & integration tests (from [`oplus-xiaomi-charger/`](oplus-xiaomi-charger/README.md)):
```sh
cd oplus-xiaomi-charger
cargo test --all-targets
```

Cross-compile the stripped AArch64 Android ELF binary (requires Android NDK r25+ / API 31+ and `libbinder_ndk.so` from the target device):
```sh
cd oplus-xiaomi-charger
export ANDROID_NDK_ROOT=/path/to/android-ndk
./scripts/build_android.sh
```

See [`oplus-xiaomi-charger/README.md`](oplus-xiaomi-charger/README.md), [`docs/DEVICE_VALIDATION.md`](docs/DEVICE_VALIDATION.md), and [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md) for runtime environment variables, staging paths, and hardware caveats.
