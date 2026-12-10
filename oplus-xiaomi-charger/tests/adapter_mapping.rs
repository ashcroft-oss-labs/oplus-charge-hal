//! Unit tests for Layer B mapping, conversion, polarity inversion, and safety rules.

use std::sync::{Arc, Mutex};

use oplus_xiaomi_charger::adapter::OplusChargerAdapter;
use oplus_xiaomi_charger::aidl::chg_func_flag;
use oplus_xiaomi_charger::backend::{CapabilityReport, ChargerBackend};
use oplus_xiaomi_charger::config::{ChargerConfig, FastChargeUiPolicy};
use oplus_xiaomi_charger::error::{BackendError, K_READ_ERROR, K_WRITE_ERROR};

#[derive(Default)]
struct MockState {
    usb_online: i32,
    ac_online: i32,
    real_type: String,
    qc_type: i32,
    apdo_max: i32,
    power_max: i32,
    fastcharge_mode: i32,
    voltage_raw: i64,
    current_raw: i64,
    input_suspend: i32,
    writes: Vec<(String, String)>,
    missing_nodes: bool,
}

#[derive(Clone)]
struct MockBackend(Arc<Mutex<MockState>>);

impl MockBackend {
    fn with_state(s: MockState) -> (Self, Arc<Mutex<MockState>>) {
        let arc = Arc::new(Mutex::new(s));
        (Self(arc.clone()), arc)
    }
}

impl ChargerBackend for MockBackend {
    fn probe_capabilities(&self) -> CapabilityReport {
        CapabilityReport::default()
    }
    fn battery_status(&self) -> Result<String, BackendError> {
        let s = self.0.lock().unwrap();
        if s.missing_nodes {
            return Err(BackendError::NotFound("status".into()));
        }
        Ok(if s.usb_online == 1 { "Charging" } else { "Discharging" }.into())
    }
    fn battery_capacity(&self) -> Result<i32, BackendError> {
        if self.0.lock().unwrap().missing_nodes {
            return Err(BackendError::NotFound("capacity".into()));
        }
        Ok(82)
    }
    fn battery_temp(&self) -> Result<i32, BackendError> {
        Ok(305)
    }
    fn battery_voltage_raw(&self) -> Result<i64, BackendError> {
        Ok(self.0.lock().unwrap().voltage_raw)
    }
    fn battery_current_raw(&self) -> Result<i64, BackendError> {
        Ok(self.0.lock().unwrap().current_raw)
    }
    fn battery_cycle_count(&self) -> Result<i32, BackendError> {
        Ok(15)
    }
    fn battery_charge_full_raw(&self) -> Result<i64, BackendError> {
        Ok(5_000_000)
    }
    fn battery_charge_now_raw(&self) -> Result<i64, BackendError> {
        Err(BackendError::NotFound("charge_now".into()))
    }
    fn battery_authentic(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn battery_soh(&self) -> Result<i32, BackendError> {
        Ok(99)
    }
    fn battery_soc_decimal(&self) -> Result<i32, BackendError> {
        Ok(8240)
    }
    fn battery_serial_number(&self) -> Result<String, BackendError> {
        Err(BackendError::NotFound("serial_number".into()))
    }
    fn battery_technology(&self) -> Result<String, BackendError> {
        Ok("Li-poly".into())
    }
    fn usb_online(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().usb_online)
    }
    fn ac_online(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().ac_online)
    }
    fn ac_type(&self) -> Result<String, BackendError> {
        Ok(self.0.lock().unwrap().real_type.clone())
    }
    fn usb_real_type(&self) -> Result<String, BackendError> {
        Ok(self.0.lock().unwrap().real_type.clone())
    }
    fn usb_voltage_raw(&self) -> Result<i64, BackendError> {
        Ok(9_000_000)
    }
    fn usb_input_current_raw(&self) -> Result<i64, BackendError> {
        Ok(3_000_000)
    }
    fn quick_charge_type(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().qc_type)
    }
    fn pd_apdo_max(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().apdo_max)
    }
    fn charging_power_max(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().power_max)
    }
    fn fastcharge_mode(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().fastcharge_mode)
    }
    fn typec_orientation(&self) -> Result<i32, BackendError> {
        Err(BackendError::NotFound("orientation".into()))
    }
    fn otg_online(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn otg_switch(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_otg_switch(&self, enable: bool) -> Result<(), BackendError> {
        self.0
            .lock()
            .unwrap()
            .writes
            .push(("otg_switch".into(), if enable { "1" } else { "0" }.into()));
        Ok(())
    }
    fn input_suspend(&self) -> Result<i32, BackendError> {
        Ok(self.0.lock().unwrap().input_suspend)
    }
    fn set_input_suspend(&self, suspend: bool) -> Result<(), BackendError> {
        let mut s = self.0.lock().unwrap();
        s.input_suspend = if suspend { 1 } else { 0 };
        s.writes
            .push(("input_suspend".into(), if suspend { "1" } else { "0" }.into()));
        Ok(())
    }
    fn cool_mode(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_cool_mode(&self, value: i32) -> Result<(), BackendError> {
        self.0
            .lock()
            .unwrap()
            .writes
            .push(("cool_mode".into(), value.to_string()));
        Ok(())
    }
    fn charge_control_limit(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn smart_chg(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_smart_chg(&self, value: &str) -> Result<(), BackendError> {
        self.0
            .lock()
            .unwrap()
            .writes
            .push(("smart_chg".into(), value.to_string()));
        Ok(())
    }
    fn night_charging(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_night_charging(&self, enable: bool) -> Result<(), BackendError> {
        self.0
            .lock()
            .unwrap()
            .writes
            .push(("night_charging".into(), if enable { "1" } else { "0" }.into()));
        Ok(())
    }
    fn gsm_call_state(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_gsm_call_state(&self, value: &str) -> Result<(), BackendError> {
        self.0
            .lock()
            .unwrap()
            .writes
            .push(("gsm_call_state".into(), value.to_string()));
        Ok(())
    }
    fn has_input_suspend(&self) -> bool {
        true
    }
    fn has_smart_chg(&self) -> bool {
        true
    }
    fn has_night_charging(&self) -> bool {
        true
    }
    fn has_cool_mode(&self) -> bool {
        true
    }
}

#[test]
fn set_psy_mmi_chg_en_inverts_polarity_and_validates_input() {
    let (backend, state) = MockBackend::with_state(MockState::default());
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::default());

    // OPlus "0" (disable charging) -> Xiaomi input_suspend "1"
    assert_eq!(adapter.set_psy_mmi_chg_en("0"), 0);
    // OPlus "1" (enable charging) -> Xiaomi input_suspend "0"
    assert_eq!(adapter.set_psy_mmi_chg_en("1"), 0);
    // Invalid values must be rejected with K_WRITE_ERROR and zero writes
    assert_eq!(adapter.set_psy_mmi_chg_en("2"), K_WRITE_ERROR);
    assert_eq!(adapter.set_psy_mmi_chg_en(""), K_WRITE_ERROR);

    let writes = &state.lock().unwrap().writes;
    assert_eq!(
        writes,
        &vec![
            ("input_suspend".into(), "1".into()),
            ("input_suspend".into(), "0".into()),
        ]
    );
}

#[test]
fn set_ship_mode_is_safely_rejected_without_touching_backend() {
    let (backend, state) = MockBackend::with_state(MockState::default());
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::default());
    assert_eq!(adapter.set_ship_mode("1"), K_WRITE_ERROR);
    assert!(state.lock().unwrap().writes.is_empty());
}

#[test]
fn unit_normalization_handles_uv_ua_uah_and_mv_ma() {
    let (backend, _) = MockBackend::with_state(MockState {
        voltage_raw: 4_350_000, // uV
        current_raw: -1_850_000, // uA
        ..Default::default()
    });
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::default());
    assert_eq!(adapter.get_battery_voltage_now(), 4350);
    assert_eq!(adapter.get_psy_battery_current_now(), -1850);
    assert_eq!(adapter.get_psy_battery_fcc(), 5000);
    assert_eq!(adapter.get_psy_battery_rm(), K_READ_ERROR);
}

#[test]
fn fast_charge_classification_honest_vs_compat_policy() {
    let st = MockState {
        usb_online: 1,
        ac_online: 1,
        real_type: "USB_PD".into(),
        qc_type: 2,
        apdo_max: 67,
        power_max: 67,
        fastcharge_mode: 1,
        ..Default::default()
    };

    let (b1, _) = MockBackend::with_state(MockState {
        real_type: st.real_type.clone(),
        ..st
    });
    let honest = OplusChargerAdapter::new(b1, ChargerConfig::default());
    assert_eq!(honest.get_fast_charge(), 1);
    assert_eq!(honest.get_psy_charge_tech(), 5); // PPS (USB_PD + apdo_max > 0)
    assert_eq!(honest.get_psy_fast_chg_type(), 1); // NormalFast (no fake SuperVOOC)
    assert_eq!(honest.get_batt_vooc_chg_ing(), 0);
    assert_eq!(honest.get_batt_pps_chg_ing(), 1);
    assert_eq!(honest.get_batt_pps_chg_power(), 67);

    let (b2, _) = MockBackend::with_state(MockState {
        usb_online: 1,
        ac_online: 1,
        real_type: "USB_PD".into(),
        qc_type: 2,
        apdo_max: 67,
        power_max: 67,
        fastcharge_mode: 1,
        ..Default::default()
    });
    let compat_cfg = ChargerConfig {
        fast_charge_ui_policy: FastChargeUiPolicy::OplusCompatIcon,
        ..Default::default()
    };
    let compat = OplusChargerAdapter::new(b2, compat_cfg);
    assert_eq!(compat.get_psy_charge_tech(), 2); // SVOOC UI icon tier
    assert_eq!(compat.get_psy_fast_chg_type(), 3); // SuperVooc tier
    assert_eq!(compat.get_batt_vooc_chg_ing(), 1);
}

#[test]
fn bypass_flag_is_gated_by_config_and_reported_accurately() {
    let (b_off, s_off) = MockBackend::with_state(MockState::default());
    let adapter_off = OplusChargerAdapter::new(b_off, ChargerConfig::default());
    assert_eq!(
        adapter_off.get_chg_config(chg_func_flag::CHECK_FLAG_SUPPORT, "25", 0),
        "0"
    );
    assert_eq!(
        adapter_off.set_chg_config(chg_func_flag::SET_CHG_BYPASS, "1", 0),
        K_WRITE_ERROR
    );
    assert!(s_off.lock().unwrap().writes.is_empty());

    let (b_on, s_on) = MockBackend::with_state(MockState::default());
    let cfg_on = ChargerConfig {
        allow_bypass_via_input_suspend: true,
        ..Default::default()
    };
    let adapter_on = OplusChargerAdapter::new(b_on, cfg_on);
    assert_eq!(
        adapter_on.get_chg_config(chg_func_flag::CHECK_FLAG_SUPPORT, "25", 0),
        "1"
    );
    assert_eq!(
        adapter_on.set_chg_config(chg_func_flag::SET_CHG_BYPASS, "1", 0),
        0
    );
    assert_eq!(
        adapter_on.get_chg_config(chg_func_flag::GET_CHG_BYPASS_STATUS, "", 0),
        "1"
    );
    assert_eq!(
        s_on.lock().unwrap().writes,
        vec![("input_suspend".into(), "1".into())]
    );
}

#[test]
fn query_charge_info_emits_expected_keys_and_never_claims_wireless() {
    let (backend, _) = MockBackend::with_state(MockState {
        usb_online: 1,
        ac_online: 0,
        real_type: "USB_DCP".into(),
        voltage_raw: 4_000_000,
        current_raw: 1_200_000,
        ..Default::default()
    });
    let adapter = OplusChargerAdapter::new(backend, ChargerConfig::default());
    let info = adapter.query_charge_info();
    assert!(info.contains("battery_capacity=82\n"));
    assert!(info.contains("battery_voltage_now=4000\n"));
    assert!(info.contains("battery_status=2\n"));
    assert!(info.contains("chargerUSBOnline=true\n"));
    assert!(info.contains("chargerWirelessOnline=false\n"));
    assert!(info.contains("charger_type=USB_DCP\n"));
}
