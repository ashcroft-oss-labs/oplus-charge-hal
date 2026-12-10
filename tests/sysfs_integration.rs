//! Integration tests against temporary mock Xiaomi `emerald` sysfs filesystem trees.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use oplus_xiaomi_charger::adapter::OplusChargerAdapter;
use oplus_xiaomi_charger::backend::{ChargerBackend, XiaomiEmeraldBackend};
use oplus_xiaomi_charger::config::ChargerConfig;
use oplus_xiaomi_charger::error::{BackendError, K_READ_ERROR, K_WRITE_ERROR};
use oplus_xiaomi_charger::sysfs::MAX_SYSFS_READ_BYTES;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

struct TempSysfs {
    root: PathBuf,
}

impl TempSysfs {
    fn new(name: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "oplus_charger_test_{name}_{}_{}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn write_node(&self, canonical_path: &str, contents: &str) {
        let rel = canonical_path.trim_start_matches('/');
        let full = self.root.join(rel);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, contents).unwrap();
    }

    fn read_node(&self, canonical_path: &str) -> String {
        let rel = canonical_path.trim_start_matches('/');
        fs::read_to_string(self.root.join(rel)).unwrap()
    }

    fn path(&self) -> &Path {
        &self.root
    }
}

impl Drop for TempSysfs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn reads_and_writes_full_emerald_mock_sysfs_tree() {
    let sys = TempSysfs::new("full_tree");
    sys.write_node("/sys/class/power_supply/battery/status", "Charging\n");
    sys.write_node("/sys/class/power_supply/battery/capacity", "65\n");
    sys.write_node("/sys/class/power_supply/battery/temp", "298\n");
    sys.write_node("/sys/class/power_supply/battery/voltage_now", "4150000\n");
    sys.write_node("/sys/class/power_supply/battery/current_now", "2100000\n");
    sys.write_node("/sys/class/power_supply/battery/cycle_count", "88\n");
    sys.write_node("/sys/class/power_supply/battery/charge_full", "4950000\n");
    sys.write_node("/sys/class/power_supply/battery/input_suspend", "0\n");
    sys.write_node("/sys/class/power_supply/bms/authentic", "1\n");
    sys.write_node("/sys/class/power_supply/bms/soh", "97\n");
    sys.write_node("/sys/class/power_supply/usb/online", "1\n");
    sys.write_node("/sys/class/power_supply/usb/real_type", "USB_PD\n");
    sys.write_node("/sys/class/power_supply/usb/current_now", "2500000\n");
    sys.write_node("/sys/class/power_supply/usb/power_max", "33\n");
    sys.write_node("/sys/class/power_supply/usb/quick_charge_type", "2\n");

    let backend = XiaomiEmeraldBackend::new(sys.path().to_path_buf());
    let caps = backend.probe_capabilities();
    assert!(caps
        .present_nodes
        .contains(&"/sys/class/power_supply/battery/capacity"));
    assert!(caps
        .missing_nodes
        .contains(&"/sys/class/power_supply/battery/smart_chg"));

    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::with_sysfs_root(sys.path().to_path_buf()));
    assert_eq!(adapter.get_psy_battery_status(), "Charging");
    assert_eq!(adapter.get_psy_battery_level(), 65);
    assert_eq!(adapter.get_psy_battery_temp(), 298);
    assert_eq!(adapter.get_battery_voltage_now(), 4150);
    assert_eq!(adapter.get_psy_battery_current_now(), 2100);
    assert_eq!(adapter.get_psy_battery_cc(), 88);
    assert_eq!(adapter.get_psy_battery_fcc(), 4950);
    assert_eq!(adapter.get_batt_authenticate(), 1);
    assert_eq!(adapter.get_ui_soh_value(), 97);
    // usb/input_current_now is missing -> falls back to usb/current_now (2500000 uA -> 2500 mA)
    assert_eq!(adapter.get_usb_input_current_now(), 2500);
    assert_eq!(adapter.get_fast_charge(), 1);

    // Inverted polarity write to actual file on disk
    assert_eq!(adapter.set_psy_mmi_chg_en("0"), 0);
    assert_eq!(sys.read_node("/sys/class/power_supply/battery/input_suspend").trim(), "1");
    assert_eq!(adapter.set_psy_mmi_chg_en("1"), 0);
    assert_eq!(sys.read_node("/sys/class/power_supply/battery/input_suspend").trim(), "0");
}

#[test]
fn missing_and_corrupt_sysfs_nodes_return_sentinels_without_panicking() {
    let sys = TempSysfs::new("errors");
    sys.write_node("/sys/class/power_supply/battery/capacity", "not_a_number\n");

    let backend = XiaomiEmeraldBackend::new(sys.path().to_path_buf());
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::with_sysfs_root(sys.path().to_path_buf()));

    assert_eq!(adapter.get_psy_battery_level(), K_READ_ERROR);
    assert_eq!(adapter.get_battery_voltage_now(), K_READ_ERROR);
    assert_eq!(adapter.get_psy_battery_status(), "");
    // Missing input_suspend must NOT create the file and must return K_WRITE_ERROR
    assert_eq!(adapter.set_psy_mmi_chg_en("0"), K_WRITE_ERROR);
    assert!(!sys
        .path()
        .join("sys/class/power_supply/battery/input_suspend")
        .exists());
}

#[test]
fn sysfs_store_enforces_allowlist_traversal_guard_and_bounded_reads() {
    let sys = TempSysfs::new("security");
    sys.write_node("/sys/class/power_supply/battery/capacity", "50");
    sys.write_node(
        "/sys/class/power_supply/battery/huge",
        &"9".repeat(MAX_SYSFS_READ_BYTES + 1024),
    );

    let backend = XiaomiEmeraldBackend::new(sys.path().to_path_buf());
    let store = backend.store();

    // Path traversal & relative paths rejected
    assert!(matches!(
        store.resolve("../etc/passwd"),
        Err(BackendError::InvalidArgument(_))
    ));
    assert!(matches!(
        store.resolve("/sys/class/../etc/passwd"),
        Err(BackendError::InvalidArgument(_))
    ));

    // Non-allowlisted write rejected even if file exists
    assert_eq!(
        store.write_string("/sys/class/power_supply/battery/capacity", "99"),
        Err(BackendError::Unsupported(
            "sysfs path is not in the writable allowlist"
        ))
    );
    assert_eq!(sys.read_node("/sys/class/power_supply/battery/capacity"), "50");

    // Bounded read caps at MAX_SYSFS_READ_BYTES
    let huge = store
        .read_string("/sys/class/power_supply/battery/huge")
        .unwrap();
    assert_eq!(huge.len(), MAX_SYSFS_READ_BYTES);
}

#[test]
fn live_emerald_unplugged_and_67w_pd_snapshots() {
    use oplus_xiaomi_charger::aidl::chg_func_flag;

    let sys = TempSysfs::new("live_emerald");

    // 1. Unplugged snapshot observed on real emerald (MT6789)
    // Note: ac/*, usb/input_current_now, usb/apdo_max, main/cool_mode are absent;
    // usb/type stays "USB_PD" while usb/real_type is "None" and quick_charge_type is -22.
    sys.write_node("/sys/class/power_supply/battery/status", "Discharging\n");
    sys.write_node("/sys/class/power_supply/battery/capacity", "93\n");
    sys.write_node("/sys/class/power_supply/battery/temp", "390\n");
    sys.write_node("/sys/class/power_supply/battery/voltage_now", "4170000\n");
    sys.write_node("/sys/class/power_supply/battery/current_now", "562000\n");
    sys.write_node("/sys/class/power_supply/battery/cycle_count", "1359\n");
    sys.write_node("/sys/class/power_supply/battery/charge_full", "3571000\n");
    sys.write_node("/sys/class/power_supply/battery/charge_counter", "3320000\n");
    sys.write_node("/sys/class/power_supply/battery/soc_decimal", "9320\n");
    sys.write_node("/sys/class/power_supply/battery/charge_control_limit", "12\n");
    sys.write_node("/sys/class/power_supply/battery/input_suspend", "0\n");
    sys.write_node("/sys/class/power_supply/battery/night_charging", "0\n");
    sys.write_node("/sys/class/power_supply/battery/smart_chg", "8\n");
    sys.write_node("/sys/class/power_supply/bms/authentic", "1\n");
    sys.write_node("/sys/class/power_supply/bms/soh", "80\n");
    sys.write_node("/sys/class/power_supply/bms/soc_decimal", "0\n");
    sys.write_node("/sys/class/power_supply/bms/fastcharge_mode", "0\n");
    sys.write_node("/sys/class/power_supply/usb/online", "0\n");
    sys.write_node("/sys/class/power_supply/usb/real_type", "None\n");
    sys.write_node("/sys/class/power_supply/usb/type", "USB_PD\n");
    sys.write_node("/sys/class/power_supply/usb/voltage_now", "0\n");
    sys.write_node("/sys/class/power_supply/usb/current_now", "0\n");
    sys.write_node("/sys/class/power_supply/usb/quick_charge_type", "-22\n");
    sys.write_node("/sys/class/power_supply/usb/power_max", "0\n");

    let backend = XiaomiEmeraldBackend::new(sys.path().to_path_buf());
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::with_sysfs_root(sys.path().to_path_buf()));

    assert_eq!(adapter.get_psy_usb_online(), 0);
    assert_eq!(adapter.get_psy_ac_online(), 0);
    assert_eq!(adapter.get_fast_charge(), 0);
    assert_eq!(adapter.get_psy_charge_tech(), 0);
    assert_eq!(adapter.get_batt_pps_chg_ing(), 0);
    assert_eq!(adapter.get_batt_pps_chg_power(), 0);
    assert_eq!(adapter.get_battery_voltage_now(), 4170);
    assert_eq!(adapter.get_psy_battery_current_now(), 562);
    assert_eq!(adapter.get_psy_battery_fcc(), 3571);
    assert_eq!(adapter.get_psy_battery_rm(), 3320);
    assert_eq!(adapter.healthd_update_ui_soc_decimal(), "9320");
    assert_eq!(adapter.get_psy_battery_cc(), 1359);
    assert_eq!(adapter.get_ui_soh_value(), 80);
    assert_eq!(adapter.get_charger_cool_down(), 12);

    // 2. 67W PD fast-charging snapshot observed on real emerald (MT6789)
    // Note: usb/voltage_now (8662 mV) and usb/current_now (1109 mA) are already mV/mA.
    sys.write_node("/sys/class/power_supply/battery/status", "Charging\n");
    sys.write_node("/sys/class/power_supply/battery/voltage_now", "4260000\n");
    sys.write_node("/sys/class/power_supply/battery/current_now", "-1060000\n");
    sys.write_node("/sys/class/power_supply/bms/fastcharge_mode", "1\n");
    sys.write_node("/sys/class/power_supply/usb/online", "1\n");
    sys.write_node("/sys/class/power_supply/usb/real_type", "USB_PD\n");
    sys.write_node("/sys/class/power_supply/usb/voltage_now", "8662\n");
    sys.write_node("/sys/class/power_supply/usb/current_now", "1109\n");
    sys.write_node("/sys/class/power_supply/usb/quick_charge_type", "4\n");
    sys.write_node("/sys/class/power_supply/usb/power_max", "67\n");

    assert_eq!(adapter.get_psy_usb_online(), 1);
    assert_eq!(adapter.get_psy_ac_online(), 1);
    assert_eq!(adapter.get_fast_charge(), 1);
    assert_eq!(adapter.get_psy_charge_tech(), 5); // PPS
    assert_eq!(adapter.get_batt_pps_chg_ing(), 1);
    assert_eq!(adapter.get_batt_pps_chg_power(), 67);
    assert_eq!(adapter.get_battery_voltage_now(), 4260);
    assert_eq!(adapter.get_psy_battery_current_now(), -1060);
    assert_eq!(adapter.get_usb_input_current_now(), 1109);
    assert_eq!(adapter.get_chg_config(chg_func_flag::GET_UI_POWER_VALUE, "", 0), "67");
    assert_eq!(adapter.get_chg_config(chg_func_flag::GET_ADAPTER_POWER_VALUE, "", 0), "67");
}
