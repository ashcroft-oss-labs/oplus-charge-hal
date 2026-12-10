# Phase 4 — Rust Compatibility Architecture Design

**Target Interface:** `vendor.oplus.hardware.charger.ICharger/default` (AIDL V12, `@VintfStability`, hash `868f0bbef40e886a9d0f2c16520c828858cc2980`)  
**Target Hardware:** Xiaomi `emerald` (Redmi Note 13 Pro 4G / POCO M6 Pro 4G, MT6789)  
**Implementation Language:** Rust (standalone AArch64 PIE binary linking `libbinder_ndk.so`)

---

## 1. Backend Strategy Decision (PRD Options 1, 2, 3)

| Option | Description | Reverse-Engineering Assessment | Verdict |
|---|---|---|---|
| **1. Reuse Xiaomi MiCharge directly** | Leave `micharge@1.0-service` as-is without a new service. | **Infeasible.** OPlus ROM framework binds AIDL `vendor.oplus.hardware.charger.ICharger/default`, not Xiaomi HIDL `IMiCharge`. | Rejected |
| **2. HIDL IPC client to `micharge@1.0-service`** | Rust service acts as an `hwbinder` client calling `vendor.xiaomi.hardware.micharge@1.0::IMiCharge`. | **Disadvantaged.** Ghidra proved `micharge@1.0-service` is purely a stateless `readFilePathValue`/`writeToFile` wrapper with zero proprietary state/logic, contains 4 relative-path bugs (`sys/class/...` missing `/`), omits standard nodes (`battery/status`, `usb/online`, `ac/online`), and would force `libhidlbase.so` C++ FFI + cross-HAL IPC latency/failure modes. | Rejected |
| **3. Direct verified Xiaomi userspace sysfs backend in Rust** | Rust service implements OPlus AIDL V12 directly and accesses verified `/sys/class/power_supply/*` (+ `/sys/devices/platform/battery/*`) nodes. | **Optimal.** Eliminates HIDL/C++ FFI, fixes Xiaomi's relative-path bugs, accesses standard PSY nodes missing from `IMiCharge`, avoids depending on proprietary Xiaomi binaries remaining active, and still allows `micharge@1.0-service` to coexist untouched on `hwbinder` during bringup. | **Selected** |

---

## 2. Three-Layer Component Architecture

```mermaid
flowchart TD
    FW["OPlus Framework and ODM Clients (BpCharger V9 / V11 / V12)"]
    SM["Android ServiceManager (/dev/binder, @VintfStability)"]
    LA["Layer A: OPlus AIDL V12 Service (binder, aidl, service)"]
    LB["Layer B: Compatibility Adapter (status, fastcharge, control, chg_config, query_info)"]
    TR["ChargerBackend Trait (Mockable Abstraction)"]
    LC["Layer C: Xiaomi Emerald Backend (backend::xiaomi, sysfs::node, config)"]
    SYS["Linux Sysfs (/sys/class/power_supply/*, /sys/devices/platform/battery/*)"]

    FW -->|"AIDL Binder IPC"| SM
    SM -->|"ICharger/default (tx 1..134, 0xfffffe, 0xffffff)"| LA
    LA -->|"Typed Rust Requests"| LB
    LB -->|"Domain Queries and Controls"| TR
    TR -->|"Production Impl"| LC
    LC -->|"Bounded Read / Validated Write"| SYS
```

---

## 3. Layer Responsibilities & Boundaries

### Layer A — OPlus Compatibility Service (`binder`, `aidl`, `service`)
- **Binder NDK FFI (`binder.rs`)**:
  - Dynamically links `libbinder_ndk.so` (verified present in `emerald/system/lib64/libbinder_ndk.so` exporting `AIBinder_Class_define`, `AIBinder_new`, `AIBinder_markVintfStability`, `AServiceManager_addService`, `ABinderProcess_setThreadPoolMaxThreadCount`, `ABinderProcess_joinThreadPool`).
  - Uses `AIBinder_Class_define` with non-null `on_create`, `on_destroy`, `on_transact` (and `on_dump` for `dumpsys`).
  - Calls `AIBinder_markVintfStability()` on the constructed `AIBinder*` so `@VintfStability` clients accept the service.
  - Safe `Parcel` wrapper: `alloc_vec` callback returns `false` on `length < 0` (null wire string) without touching `*buffer`, matching C++ `AParcel_stdStringAllocator` (`STATUS_UNEXPECTED_NULL`) and preventing null-deref crashes.
- **AIDL V12 Wire Dispatcher (`aidl.rs` / `txn.rs`)**:
  - Implements exact transaction codes **`1..=134`** matching [01-oplus-interface-inventory.json](file:///teamspace/studios/this_studio/oss/charger-hal/research/01-oplus-interface-inventory.json) (wire-compatible with V9/V11 on `1..=130` and V12 on `131..=134`).
  - Handles reserved VINTF stability transactions:
    - `0x00ffffff` (`getInterfaceVersion`): returns `12` (`i32`).
    - `0x00fffffe` (`getInterfaceHash`): returns `"868f0bbef40e886a9d0f2c16520c828858cc2980"`.
  - Marshals `testKitFeatureTestResult` (length-prefixed AIDL parcelable: `String` + `int32`) and `ChgFuncFlag` (`i32`, `0..=48`).
  - Supports `OPLUS_CHARGER_INSTANCE` env override (default `"default"` -> `"vendor.oplus.hardware.charger.ICharger/default"`) for non-destructive side-by-side testing on device.
  - Returns `STATUS_OK` with interface error sentinels (`i32::MIN` / `-1` / `""`) for sysfs failures, matching proprietary OPlus service semantics.

### Layer B — Compatibility Adapter (`adapter/`)
Decoupled behind a `ChargerBackend` trait so all translation logic compiles and tests natively on Linux `x86_64` host:
- **`adapter::status`**: Battery capacity, temperature, voltage/current/charge_full unit scaling, online status (`usb/online`, `ac/online`), SOH, cycle count, decimal SOC formatting, and `battery/status` passthrough.
- **`adapter::fastcharge`**: Derives `getFastCharge`, `getPsyFastChgType`, `getPsyChargeTech`, `getBattPPSChgIng`, `getBattPPSChgPower`, and `ChgFuncFlag 0..4` from `usb/real_type`, `usb/quick_charge_type`, `usb/power_max`, `usb/apdo_max`, and `bms/fastcharge_mode` without fabricating unsupported hardware.
- **`adapter::control`**:
  - `setPsyMmiChgEn` -> `input_suspend` with strict input validation (`"0"`/`"1"`) and **polarity inversion** (`"1" -> "0"`, `"0" -> "1"`).
  - `getChargerCoolDown` / `setChargerCoolDown`, `setSmartChgMode` / `getSmartChgMode`, `getPsyOtgSwitch` / `setPsyOtgSwitch`, `getChargingModeInGsmCall` / `setChargingModeInGsmCall`.
  - Explicitly refuses unsafe aliases (e.g., `setShipMode` never touches `shipmode_count_reset`).
- **`adapter::chg_config`**: Implements `getChgConfig` / `setChgConfig` dispatch for `ChgFuncFlag 0..48`, with `ChgFuncFlag 31` (`checkFlagSupport`) accurately advertising only hardware-verified flags (bypass `24/25` disabled by default until `emerald` hardware validation confirms pass-through vs VBUS cut).
- **`adapter::query_info`**: Formats `queryChargeInfo()` multi-line `key=value\n` report from real readings, omitting/marking unavailable nodes safely.

### Layer C — Xiaomi Emerald Backend (`backend/` & `sysfs/`)
- **`sysfs::node`**: Configurable `SysfsRoot` (`PathBuf`, default `/`, overridable via env or test fixture). Enforces bounded reads (max 4096 bytes, trimmed ASCII), explicit write allowlist, and structured `BackendError` (`NotFound`, `PermissionDenied`, `Io`, `InvalidData`).
- **`backend::xiaomi`**: Canonical absolute paths only (fixing Xiaomi's missing-leading-`/` paths). Startup capability probe logs available vs missing sysfs nodes once cleanly instead of spamming `logcat`.

---

## 4. Planned Rust Crate Structure & Build/Test Strategy

```text
oplus-xiaomi-charger/
├── Cargo.toml                  # zero external crates needed (pure std + libc/FFI, panic=abort in release)
├── aidl/                       # documented V12 ICharger.aidl & testKitFeatureTestResult.aidl reference
├── src/
│   ├── lib.rs                  # host-testable library (adapter, backend, sysfs, config, error, aidl types)
│   ├── main.rs                 # Android binary entry (cfg(target_os = "android"))
│   ├── binder.rs               # libbinder_ndk FFI & safe Parcel wrapper (cfg(target_os = "android"))
│   ├── service.rs              # V12 transaction dispatcher (1..=134 + version/hash)
│   ├── config.rs               # SysfsRoot, instance override, scaling/policy config
│   ├── error.rs                # BackendError & OPlus sentinel constants (i32::MIN, -1)
│   ├── adapter/
│   │   ├── mod.rs
│   │   ├── status.rs
│   │   ├── fastcharge.rs
│   │   ├── control.rs
│   │   ├── chg_config.rs
│   │   └── query_info.rs
│   ├── backend/
│   │   ├── mod.rs              # ChargerBackend trait
│   │   └── xiaomi.rs           # EmeraldSysfsBackend
│   └── sysfs/
│       ├── mod.rs
│       └── node.rs             # Safe bounded sysfs reader/writer
├── tests/                      # Host-side integration tests using tempdir mock sysfs trees
├── init/                       # vendor.oplus.hardware.charger-V12-service.rc
├── vintf/                      # manifest_oplus_charger_aidl.xml (version 12)
└── research/                   # Phase 0–4 deliverables (already at repo root research/)
```

- **Host Testing (`cargo test` on Linux x86_64)**: `binder` & `main` gated behind `#[cfg(target_os = "android")]` (or thin trait boundary) so unit and tempdir-sysfs integration tests run locally without Android NDK.
- **Target Build (`aarch64-linux-android`)**: Links only `libbinder_ndk.so` (from `emerald/system/lib64/libbinder_ndk.so`), `liblog.so`, `libc.so`, `libm.so`, `libdl.so` — eliminating all 17 proprietary/unrelated `DT_NEEDED` libraries of the original OPlus binary.

---

## 5. Android Integration Preview (Phase 6)

- **Installation Path**: `/odm/bin/hw/vendor.oplus.hardware.charger-V12-service` (matching `port/x8/odm` layout and `odm_file_contexts` label `u:object_r:hal_charger_oplus_exec:s0`).
- **Init RC**: `class hal`, `user system`, `group system`, `interface aidl vendor.oplus.hardware.charger.ICharger/default`. Retains required `chown`/`chmod` on emerald sysfs nodes without touching `micharge@1.0-service`.
- **VINTF**: `manifest_oplus_charger_aidl.xml` declaring `vendor.oplus.hardware.charger` version `12`, `ICharger/default`.
- **Coexistence**: Runs on standard AIDL `servicemanager` alongside Xiaomi `micharge@1.0-service` (`hwbinder`), with zero duplicate service registration.
- **SELinux**: Requires `hal_charger_oplus` domain rules allowing `servicemanager` registration (`add`/`find`) and `sysfs_battery_supply`/`sysfs_usb_supply` R/W (matching `hal_micharge_default` permissions on `emerald`).

---

## 6. Research & Architecture Review Checkpoint (Open Questions for User)

Before starting Phase 5 (Rust implementation), please review Phases 0–4 and confirm:
1. **Runtime Sysfs Dump from `emerald`**: Can you provide (or run on `emerald`) a listing + values of `/sys/class/power_supply/{battery,bms,usb,ac,main}/*` to confirm exact nodes, units (µV vs mV, µA vs mA, sign), and `quick_charge_type` / `power_max` values?
2. **Bypass Charging Behavior (`input_suspend`)**: Should `ChgFuncFlag 24/25` (bypass charging) stay disabled in `checkFlagSupport` until `battery/current_now` under `battery/input_suspend=1` is measured on `emerald`?
3. **Fast-Charge UI Policy**: On non-VOOC chargers (PD/PPS/QC on MT6789), should `getPsyChargeTech` / `ChgFuncFlag 0` report standard `PD`/`PPS`/`QC` values or map to OPlus SuperVOOC/VOOC UI icons?
4. **Framework Consumer Verification**: Do you want us to inspect `vendor.oplus.hardware.charger-V12-java.jar` from `~/port/x8/payload.bin` (if `system_ext` is extracted) or proceed directly to Phase 5 Rust implementation based on the V12 NDK contract?
