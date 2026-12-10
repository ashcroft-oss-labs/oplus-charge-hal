# Phase 0 — Artifact Inventory & Environment Verification

**Project:** Xiaomi Emerald OPlus Charger HAL Compatibility Bridge  
**Scope:** Read-only verification of shipped Xiaomi `emerald` vendor artifacts and OPlus `port/x8` ODM artifacts.  
**Rule:** Original vendor and ODM binaries/configs were inspected read-only and remain unmodified.

---

## 1. Platform & Build Environment Metadata

### 1.1 Target Hardware & Vendor Base (`~/emerald`)
| Property | Observed Value | Source |
|---|---|---|
| Device / Product | `emerald` (`Redmi` / `Xiaomi`) | `emerald/vendor/build.prop` |
| SoC / Platform | MediaTek MT6789 (Helio G99), `ro.board.platform=common` | `emerald/vendor/build.prop`, `init.mt6789.rc` |
| Android Vendor Release | Android 12 (`SP1A.210812.016`, `OS2.0.208.0.VNFMIXM`) | `emerald/vendor/build.prop` |
| Vendor SDK / VNDK | `ro.vendor.build.version.sdk=31`, `ro.vndk.version=31` | `emerald/vendor/build.prop` |
| DTBO Charger Hardware | Primary charger (`mt6375_chg` / `southchip,subpmic_chg` / `nuvolta,nu6601_charger`), PD (`nuvolta,nu6601_typec_pd`, `sc6601-pd`), Dual charge pumps (`sc8541` master/slave, `nu2115` master/slave), Fuel gauge (`mt6358-gauge`) | `emerald/dtbodts/01_dtbdump_fragment@0.dts` |
| Wireless Charging Hardware | Not present in DTBO/init | `emerald/dtbodts/01_dtbdump_fragment@0.dts` |

### 1.2 Ported OPlus ROM Base (`~/port/x8`)
| Property | Observed Value | Source |
|---|---|---|
| Model / OEM | `PKB110` (`OP5A3D`, `OPPO`) | `port/x8/odm/build.prop` |
| Reference SoC / Kernel | MediaTek `MT6991`, kernel `6.6.118` | `port/x8/odm/build.prop` |
| Build ID | `PKB110_11_A.01` (`PKB110_11_A.01_261109`) | `port/x8/odm/build.prop` |
| ABI | `ro.zygote=zygote64` | `port/x8/odm/build.prop` |

### 1.3 System Binder NDK Availability (`~/emerald/system/lib64/libbinder_ndk.so`)
Verified exported symbols required for a standalone Rust `@VintfStability` AIDL service:
- `AIBinder_Class_define@@LIBBINDER_NDK`
- `AIBinder_new@@LIBBINDER_NDK`
- `AIBinder_markVintfStability@@LIBBINDER_NDK30`
- `AServiceManager_addService@@LIBBINDER_NDK`
- `AServiceManager_addServiceWithFlags@@LIBBINDER_NDK34`
- `ABinderProcess_setThreadPoolMaxThreadCount@@LIBBINDER_NDK`
- `ABinderProcess_joinThreadPool@@LIBBINDER_NDK`

---

## 2. Verified Xiaomi MiCharge Artifacts (`~/emerald`)

| Artifact Path | Type / Arch | Size (Bytes) | Build ID | SHA-256 |
|---|---|---:|---|---|
| `/teamspace/studios/this_studio/emerald/vendor/bin/hw/vendor.xiaomi.hardware.micharge@1.0-service` | ELF 64-bit LSB PIE, ARM aarch64 (`/system/bin/linker64`), stripped | 50,624 | `b8ba172a0c71adbedc40312dd6d00712` | `e93b842d910b43e83fec117ea1d64511f8b48bf86a1813d2792e4cbb1fc61fa8` |
| `/teamspace/studios/this_studio/emerald/vendor/lib64/hw/vendor.xiaomi.hardware.micharge@1.0-impl.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 58,744 | `fd2dea3ab70bf88e9c17f54acf2c5f60` | `60d516cd34705cacccf87a7e161dd438f5c274458b8f2d61b0f7bfe0a6795597` |
| `/teamspace/studios/this_studio/emerald/vendor/lib64/vendor.xiaomi.hardware.micharge@1.0.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 231,376 | `bbe7355af1969b76b97b89c6178c5905` | `f6e44315e81d7fc555928aceb4e4e54397a2ac1f329fa06710263355c0afc0f6` |
| `/teamspace/studios/this_studio/emerald/vendor/lib/hw/vendor.xiaomi.hardware.micharge@1.0-impl.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 42,680 | `fb0b2f5268fa946fc60828b4ebd51a6c` | `ffbb3665eaf786853ab426f711e2d93377bca75ca3e234f48145a018d4d97d56` |
| `/teamspace/studios/this_studio/emerald/vendor/lib/vendor.xiaomi.hardware.micharge@1.0.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 170,400 | `f2d0cf4cb030038c1f9f48a1aea89d2d` | `bba1c752bc7954c4ac1797822ecf420e3f2d0d073c26c7600cac636bae529320` |
| `/teamspace/studios/this_studio/emerald/vendor/etc/init/vendor.xiaomi.hardware.micharge@1.0-service.rc` | ASCII text (init RC) | 9,477 | — | `75e8d177c9c4859a381eb9e9ad8f761cc7992ff1049782094374ec879481b530` |
| `/teamspace/studios/this_studio/emerald/vendor/etc/vintf/manifest/vendor.xiaomi.hardware.micharge@1.0.xml` | XML (VINTF manifest) | 361 | — | `6917fc87232c03ee17949ac056807c8debbc9fc7e232275b512ff60e0f5a34d2` |

### Related Xiaomi Charging & Policy Files Discovered
- `/teamspace/studios/this_studio/emerald/vendor/etc/init/hw/init.mt6789.rc` (charging node permissions, `/sys/class/power_supply/battery/input_suspend`, `/sys/devices/platform/battery/Charging_CallState`, `/sys/devices/platform/charger/fast_chg_indicator`, `/dev/gauge` symlink)
- `/teamspace/studios/this_studio/emerald/vendor/etc/init/init.batterysecret.rc` (`bms/verify_digest`, `usb/real_type`, `bms/authentic` `chmod 0664`, `batterysecret` service)
- `/teamspace/studios/this_studio/emerald/vendor/etc/init/charger_region_server.rc` & `/teamspace/studios/this_studio/emerald/vendor/bin/charger_region_server_bin`
- `/teamspace/studios/this_studio/emerald/vendor/bin/hw/android.hardware.health@2.1-service` (with `.rc` and VINTF manifest)
- `/teamspace/studios/this_studio/emerald/vendor/etc/selinux/vendor_sepolicy.cil`, `vendor_file_contexts`, `vendor_hwservice_contexts` (`hal_micharge_default`, `hal_micharge_hwservice`)

---

## 3. Verified OPlus Charger HAL Artifacts (`~/port/x8`)

| Artifact Path | Type / Arch | Size (Bytes) | Build ID | SHA-256 |
|---|---|---:|---|---|
| `/teamspace/studios/this_studio/port/x8/odm/bin/hw/vendor.oplus.hardware.charger-V12-service` | ELF 64-bit LSB PIE, ARM aarch64 (`/system/bin/linker64`), stripped (`.gnu_debugdata` MiniDebugInfo: 4,826 symbols) | 1,034,992 | `1d7b4d51cec6761b228ce06f464a2bd8` | `6d99f2e1d929347727dbae8ed2b6d38e048fb5b6d54325387d279dc7f08cc940` |
| `/teamspace/studios/this_studio/port/x8/odm/lib64/vendor.oplus.hardware.charger-V12-ndk.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 216,248 | `bed48dd537832801f186415bb91d1836` | `0851cf3459513f65a5785f46410da18fc37087794047a7d81043fa439abc7542` |
| `/teamspace/studios/this_studio/port/x8/odm/lib64/vendor.oplus.hardware.charger-V11-ndk.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 199,864 | `f064fae7efe8c42e0739fe8d4893897a` | `06ee73b5290bfa2e6654212e120f19dc670917ecdad24f5f61b47cf5d57e0909` |
| `/teamspace/studios/this_studio/port/x8/odm/lib64/vendor.oplus.hardware.charger-V9-ndk.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 199,864 | `53af91ac7659a79e319db24b0c6c599a` | `7d3c389a536bf34e9271eac1cd4fa996c64875312af80475683cf63f930025f2` |
| `/teamspace/studios/this_studio/port/x8/odm/lib64/vendor.oplus.hardware.charger@1.0.so` | ELF 64-bit LSB DSO, ARM aarch64, stripped | 437,248 | `1118afcc1b060f790e39b06d46861937` | `c356187fc556cd34d179bada955342b1504551329834fb5d52b8c72effbfc60c` |
| `/teamspace/studios/this_studio/port/x8/odm/lib/vendor.oplus.hardware.charger-V12-ndk.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 118,004 | `b53768b9b40abbc58aeefac8f3544e5b` | `8aee89fd6db8b551e025e8b2ec71a0bba4c57f7e49e874f02773517efd83f737` |
| `/teamspace/studios/this_studio/port/x8/odm/lib/vendor.oplus.hardware.charger-V11-ndk.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 114,352 | `5e881e4a62d3c16620743ecbc6d128cb` | `173ae1749e859e846649a008257722d40a679c48bc222bcc4d37291556e3a567` |
| `/teamspace/studios/this_studio/port/x8/odm/lib/vendor.oplus.hardware.charger-V9-ndk.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 114,352 | `237265b1e55657603fed3d794f63bfd8` | `61369293de7199e9d84285792d82f9959aabee322ef92bb81bd1df1f8a3ba92c` |
| `/teamspace/studios/this_studio/port/x8/odm/lib/vendor.oplus.hardware.charger@1.0.so` | ELF 32-bit LSB DSO, ARM EABI5, stripped | 306,400 | `537f9b2e8f89e1ed97fde57ad1375a1a` | `ff4c445e8995603bb3cd0c5fbfde61540f75f994dfc3ac18614839573e243959` |
| `/teamspace/studios/this_studio/port/x8/odm/etc/init/vendor.oplus.hardware.charger-V12-service.rc` | ASCII text (init RC) | 13,906 | — | `6b9951074399970a0ba174b8ad84988ad1aab81ccf45368b4d4ac3d7a8755ce3` |
| `/teamspace/studios/this_studio/port/x8/odm/etc/vintf/manifest/manifest_oplus_charger_aidl.xml` | XML (VINTF manifest) | 248 | — | `cf21bd58ad00409327d01ff26d7711f0a8cda0f1018731a246e909cc40bff061` |
| `/teamspace/studios/this_studio/port/x8/odm/etc/permissions/vendor-oplus-hardware-charger.xml` | XML (framework permissions) | 353 | — | `45dc00bff98d0a5336f8e78768ebdd187cc731419f2d20cd9c80a2e18a9bdca0` |

### Related OPlus ODM Files & File Contexts
- `/teamspace/studios/this_studio/port/x8/odm/bin/hw/wlschgd` (52,376 B) & `/teamspace/studios/this_studio/port/x8/odm/bin/hw/gauged` (51,400 B) — companion daemons started by `vendor.oplus.hardware.charger-V12-service.rc`.
- `/teamspace/studios/this_studio/port/x8/odm/firmware/fastchg/*` (`batt_dchg_ctrl_config_table.txt`, `battery_damage_config.json`, `smart_chg_config_table.txt`, `silicon_2_*`).
- `/teamspace/studios/this_studio/port/x8/config/odm_file_contexts`:
  - `/odm/bin/hw/vendor\.oplus\.hardware\.charger-V12-service u:object_r:hal_charger_oplus_exec:s0`
  - `/odm/etc/init/vendor\.oplus\.hardware\.charger-V12-service\.rc u:object_r:vendor_configs_file:s0`
  - `/odm/etc/vintf/manifest/manifest_oplus_charger_aidl\.xml u:object_r:vendor_configs_file:s0`
  - `/odm/etc/permissions/vendor-oplus-hardware-charger\.xml u:object_r:vendor_configs_file:s0`
  - `/odm/lib(64)?/vendor\.oplus\.hardware\.charger-*.so u:object_r:vendor_file:s0`

---

## 4. `DT_NEEDED` Dynamic Dependencies (64-bit Binaries)

### 4.1 Xiaomi MiCharge (`~/emerald`)
1. **`vendor.xiaomi.hardware.micharge@1.0-service`** (10 `DT_NEEDED`):
   - `liblog.so`, `libcutils.so`, `libhidlbase.so`, `libhardware.so`, `libutils.so`, `vendor.xiaomi.hardware.micharge@1.0.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`
2. **`vendor.xiaomi.hardware.micharge@1.0-impl.so`** (10 `DT_NEEDED`, `SONAME=vendor.xiaomi.hardware.micharge@1.0-impl.so`):
   - `libbase.so`, `libhidlbase.so`, `liblog.so`, `libutils.so`, `libcutils.so`, `vendor.xiaomi.hardware.micharge@1.0.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`
3. **`vendor.xiaomi.hardware.micharge@1.0.so`** (8 `DT_NEEDED`, `SONAME=vendor.xiaomi.hardware.micharge@1.0.so`):
   - `libhidlbase.so`, `liblog.so`, `libutils.so`, `libcutils.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`

> Note: `vendor.xiaomi.hardware.micharge@1.0-service` links `vendor.xiaomi.hardware.micharge@1.0.so` directly and embeds `MiCharge` implementation symbols statically (it does **not** load `-impl.so`).

### 4.2 OPlus Charger (`~/port/x8/odm`)
1. **`vendor.oplus.hardware.charger-V12-service`** (22 `DT_NEEDED`):
   - Standard/VNDK: `libcutils.so`, `libhidlbase.so`, `libbinder_ndk.so`, `liblog.so`, `libutils.so`, `libbase.so`, `libbinder.so`, `android.frameworks.sensorservice@1.0.so`, `android.hardware.sensors@1.0.so`, `libsensorndkbridge.so`, `android.frameworks.stats-V1-ndk.so`, `libjsoncpp.so`, `libcrypto.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`
   - OPlus-proprietary: `vendor.oplus.hardware.charger-V12-ndk.so`, `vendor.oplus.hardware.osense.client-V1-ndk.so`, `vendor.oplus.hardware.stability.oplus_project-V3-ndk.so`, `libosenseaidlhalclient.so`, `libGaiaClient_vnd.so`
2. **`vendor.oplus.hardware.charger-{V9,V11,V12}-ndk.so`** (5 `DT_NEEDED` each):
   - `libbinder_ndk.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`
3. **`vendor.oplus.hardware.charger@1.0.so`** (8 `DT_NEEDED`):
   - `libhidlbase.so`, `liblog.so`, `libutils.so`, `libcutils.so`, `libc++.so`, `libc.so`, `libm.so`, `libdl.so`

### 4.3 ODM Consumers of Charger Libraries (`~/port/x8/odm`)
Scan of every ELF file in `~/port/x8/odm`:
- `odm/bin/hw/vendor.oplus.hardware.charger-V12-service` -> `vendor.oplus.hardware.charger-V12-ndk.so`
- `odm/lib64/libocam_mvgsat.so` -> `vendor.oplus.hardware.charger-V9-ndk.so` (unreferenced charger symbols at runtime; `nm -u` shows zero imported charger functions)
- `odm/lib64/mt6991/libocam_main_hal.so` -> `vendor.oplus.hardware.charger-V9-ndk.so` (unreferenced charger symbols; `nm -u` shows zero imported charger functions)
- `vendor.oplus.hardware.charger@1.0.so`, `V11-ndk.so`: zero ODM ELF consumers.

---

## 5. Configuration Declarations Summary

- **Xiaomi VINTF (`vendor.xiaomi.hardware.micharge@1.0.xml`)**: HIDL `vendor.xiaomi.hardware.micharge@1.0::IMiCharge/default` (`hwbinder`).
- **OPlus VINTF (`manifest_oplus_charger_aidl.xml`)**: AIDL `vendor.oplus.hardware.charger`, `<version>12</version>`, `<fqname>ICharger/default</fqname>`.
- **OPlus Permissions (`vendor-oplus-hardware-charger.xml`)**: Declares Java framework libraries `vendor.oplus.hardware.charger-V1` (`/system/system_ext/framework/vendor.oplus.hardware.charger-V1-java.jar`) and `vendor.oplus.hardware.charger` (`/system/system_ext/framework/vendor.oplus.hardware.charger-V12-java.jar`).

---

## 6. Missing or Unextracted Artifacts

1. **`system` / `system_ext` Partitions of OPlus Port (`~/port/x8/payload.bin`)**:
   - `~/port/x8/payload.bin` (9.3 GB) is not extracted. Consequently, `/system/system_ext/framework/vendor.oplus.hardware.charger-V12-java.jar` and framework Java clients (e.g., `OplusBatteryService`, SystemUI charging indicator, battery health UI) are not directly inspectable without extracting `payload.bin`.
2. **`/odm/bin/hw/ufcsd`**:
   - Referenced in `vendor.oplus.hardware.charger-V12-service.rc` (line 189), not present in `~/port/x8/odm/bin/hw/`.
3. **OPlus ODM SELinux Policy Files**:
   - Only `~/port/x8/config/odm_file_contexts` is present in `~/port/x8/`; `odm_sepolicy.cil` / `system_ext` sepolicy are inside `payload.bin` or `vendor`.
4. **Live `emerald` Runtime Sysfs Tree**:
   - Exact runtime node existence, permissions, and value formatting under `/sys/class/power_supply/*` on `emerald` cannot be observed offline and must be captured via `adb shell` during hardware validation.
