//! Host-side contract tests for all 134 AIDL V12 transactions, reserved VINTF calls,
//! and parcelable wire framing (`testKitFeatureTestResult`).

use std::collections::VecDeque;

use oplus_xiaomi_charger::adapter::OplusChargerAdapter;
use oplus_xiaomi_charger::aidl::{
    ParcelReader, ParcelWriter, INTERFACE_HASH, INTERFACE_VERSION, TX_GET_INTERFACE_HASH,
    TX_GET_INTERFACE_VERSION,
};
use oplus_xiaomi_charger::backend::{CapabilityReport, ChargerBackend};
use oplus_xiaomi_charger::config::ChargerConfig;
use oplus_xiaomi_charger::error::{
    BackendError, K_READ_ERROR, K_WRITE_ERROR, STATUS_BAD_VALUE, STATUS_OK,
    STATUS_UNKNOWN_TRANSACTION,
};
use oplus_xiaomi_charger::service;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    I32(i32),
    Bool(bool),
    Str(String),
}

#[derive(Default)]
struct MockInParcel {
    items: VecDeque<Token>,
}

impl MockInParcel {
    fn from_tokens(items: Vec<Token>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }
}

impl ParcelReader for MockInParcel {
    fn read_i32(&self) -> Result<i32, ()> {
        // Use interior mutability-free sequential consumption via raw cell not needed if we use Cell/RefCell;
        // wrap in RefCell below instead.
        Err(())
    }

    fn read_bool(&self) -> Result<bool, ()> {
        Err(())
    }

    fn read_string(&self) -> Result<String, ()> {
        Err(())
    }
}

struct SeqInParcel(std::cell::RefCell<MockInParcel>);

impl SeqInParcel {
    fn new(tokens: Vec<Token>) -> Self {
        Self(std::cell::RefCell::new(MockInParcel::from_tokens(tokens)))
    }
}

impl ParcelReader for SeqInParcel {
    fn read_i32(&self) -> Result<i32, ()> {
        match self.0.borrow_mut().items.pop_front() {
            Some(Token::I32(v)) => Ok(v),
            _ => Err(()),
        }
    }

    fn read_bool(&self) -> Result<bool, ()> {
        match self.0.borrow_mut().items.pop_front() {
            Some(Token::Bool(v)) => Ok(v),
            _ => Err(()),
        }
    }

    fn read_string(&self) -> Result<String, ()> {
        match self.0.borrow_mut().items.pop_front() {
            Some(Token::Str(s)) => Ok(s),
            _ => Err(()),
        }
    }
}

#[derive(Default)]
struct MockOutParcel {
    status_ok: bool,
    slots: Vec<Token>,
    cursor: usize,
}

impl ParcelWriter for MockOutParcel {
    fn write_status_ok(&mut self) -> bool {
        self.status_ok = true;
        true
    }

    fn write_i32(&mut self, value: i32) -> bool {
        let tok = Token::I32(value);
        if self.cursor < self.slots.len() {
            self.slots[self.cursor] = tok;
        } else {
            self.slots.push(tok);
        }
        self.cursor += 1;
        true
    }

    fn write_string(&mut self, value: &str) -> bool {
        let tok = Token::Str(value.to_string());
        if self.cursor < self.slots.len() {
            self.slots[self.cursor] = tok;
        } else {
            self.slots.push(tok);
        }
        self.cursor += 1;
        true
    }

    fn data_position(&self) -> i32 {
        (self.cursor as i32) * 4
    }

    fn set_data_position(&mut self, pos: i32) -> bool {
        if pos < 0 || pos % 4 != 0 {
            return false;
        }
        let idx = (pos / 4) as usize;
        if idx <= self.slots.len() {
            self.cursor = idx;
            true
        } else {
            false
        }
    }
}

struct StubBackend;

impl ChargerBackend for StubBackend {
    fn probe_capabilities(&self) -> CapabilityReport {
        CapabilityReport::default()
    }
    fn battery_status(&self) -> Result<String, BackendError> {
        Ok("Charging".to_string())
    }
    fn battery_capacity(&self) -> Result<i32, BackendError> {
        Ok(77)
    }
    fn battery_temp(&self) -> Result<i32, BackendError> {
        Ok(312)
    }
    fn battery_voltage_raw(&self) -> Result<i64, BackendError> {
        Ok(4_120_000)
    }
    fn battery_current_raw(&self) -> Result<i64, BackendError> {
        Ok(1_500_000)
    }
    fn battery_cycle_count(&self) -> Result<i32, BackendError> {
        Ok(42)
    }
    fn battery_charge_full_raw(&self) -> Result<i64, BackendError> {
        Ok(5_000_000)
    }
    fn battery_charge_now_raw(&self) -> Result<i64, BackendError> {
        Ok(3_850_000)
    }
    fn battery_authentic(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn battery_soh(&self) -> Result<i32, BackendError> {
        Ok(98)
    }
    fn battery_soc_decimal(&self) -> Result<i32, BackendError> {
        Ok(7750)
    }
    fn battery_serial_number(&self) -> Result<String, BackendError> {
        Ok("EMERALD-SN".to_string())
    }
    fn battery_technology(&self) -> Result<String, BackendError> {
        Ok("Li-poly".to_string())
    }
    fn usb_online(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn ac_online(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn ac_type(&self) -> Result<String, BackendError> {
        Ok("USB_PD".to_string())
    }
    fn usb_real_type(&self) -> Result<String, BackendError> {
        Ok("USB_PD".to_string())
    }
    fn usb_voltage_raw(&self) -> Result<i64, BackendError> {
        Ok(9_000_000)
    }
    fn usb_input_current_raw(&self) -> Result<i64, BackendError> {
        Ok(3_000_000)
    }
    fn quick_charge_type(&self) -> Result<i32, BackendError> {
        Ok(2)
    }
    fn pd_apdo_max(&self) -> Result<i32, BackendError> {
        Ok(33)
    }
    fn charging_power_max(&self) -> Result<i32, BackendError> {
        Ok(33)
    }
    fn fastcharge_mode(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn typec_orientation(&self) -> Result<i32, BackendError> {
        Ok(1)
    }
    fn otg_online(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn otg_switch(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_otg_switch(&self, _enable: bool) -> Result<(), BackendError> {
        Ok(())
    }
    fn input_suspend(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_input_suspend(&self, _suspend: bool) -> Result<(), BackendError> {
        Ok(())
    }
    fn cool_mode(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_cool_mode(&self, _value: i32) -> Result<(), BackendError> {
        Ok(())
    }
    fn charge_control_limit(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn smart_chg(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_smart_chg(&self, _value: &str) -> Result<(), BackendError> {
        Ok(())
    }
    fn night_charging(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_night_charging(&self, _enable: bool) -> Result<(), BackendError> {
        Ok(())
    }
    fn gsm_call_state(&self) -> Result<i32, BackendError> {
        Ok(0)
    }
    fn set_gsm_call_state(&self, _value: &str) -> Result<(), BackendError> {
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
fn reserved_vintf_transactions_return_v12_version_and_hash() {
    let adapter = OplusChargerAdapter::new(StubBackend, ChargerConfig::default());

    let mut out_v = MockOutParcel::default();
    let rc_v = service::dispatch(
        &adapter,
        TX_GET_INTERFACE_VERSION,
        &SeqInParcel::new(vec![]),
        &mut out_v,
    );
    assert_eq!(rc_v, STATUS_OK);
    assert!(out_v.status_ok);
    assert_eq!(out_v.slots, vec![Token::I32(INTERFACE_VERSION)]);

    let mut out_h = MockOutParcel::default();
    let rc_h = service::dispatch(
        &adapter,
        TX_GET_INTERFACE_HASH,
        &SeqInParcel::new(vec![]),
        &mut out_h,
    );
    assert_eq!(rc_h, STATUS_OK);
    assert!(out_h.status_ok);
    assert_eq!(out_h.slots, vec![Token::Str(INTERFACE_HASH.to_string())]);
}

#[test]
fn unknown_transaction_returns_status_unknown_transaction() {
    let adapter = OplusChargerAdapter::new(StubBackend, ChargerConfig::default());
    let mut out = MockOutParcel::default();
    assert_eq!(
        service::dispatch(&adapter, 999, &SeqInParcel::new(vec![]), &mut out),
        STATUS_UNKNOWN_TRANSACTION
    );
    assert!(!out.status_ok);
}

#[test]
fn testkit_parcelable_uses_v12_string_then_i32_wire_order() {
    let adapter = OplusChargerAdapter::new(StubBackend, ChargerConfig::default());
    let mut out = MockOutParcel::default();
    let rc = service::dispatch(&adapter, 108, &SeqInParcel::new(vec![Token::I32(1)]), &mut out);
    assert_eq!(rc, STATUS_OK);
    assert!(out.status_ok);
    assert_eq!(
        out.slots,
        vec![
            Token::I32(1),                      // non-null parcelable marker
            Token::I32(12),                     // backpatched size (3 * 4 slots)
            Token::Str("UNSUPPORTED".into()),   // field 1: result_str
            Token::I32(K_WRITE_ERROR),          // field 2: result_code
        ]
    );
}

#[test]
fn all_134_v12_transactions_dispatch_cleanly() {
    let adapter = OplusChargerAdapter::new(StubBackend, ChargerConfig::default());
    let str_in = |s: &str| vec![Token::Str(s.to_string())];

    for code in 1..=134u32 {
        let in_tokens = match code {
            1 | 80..=86 | 89..=94 | 96..=107 | 115..=119 | 121 | 123 | 124 => str_in("1"),
            77 | 78 | 87 | 108 | 110 | 130 => vec![Token::I32(1)],
            88 => vec![Token::I32(1), Token::Bool(true)],
            95 => vec![Token::I32(1), Token::I32(2), Token::Str("1".into())],
            127 | 128 => vec![Token::I32(31), Token::Str("0".into()), Token::I32(0)],
            129 => vec![Token::I32(0), Token::Str("x".into()), Token::Bool(false)],
            132 => vec![Token::I32(4400), Token::I32(1)],
            134 => vec![Token::Str("k".into()), Token::I32(0)],
            _ => vec![],
        };
        let mut out = MockOutParcel::default();
        let rc = service::dispatch(&adapter, code, &SeqInParcel::new(in_tokens), &mut out);
        assert_eq!(rc, STATUS_OK, "transaction code {code} failed");
        assert!(out.status_ok, "transaction code {code} missing status header");
        assert!(!out.slots.is_empty(), "transaction code {code} produced empty reply");
    }

    // Also verify missing input arguments fail with STATUS_BAD_VALUE rather than panicking.
    let mut bad_out = MockOutParcel::default();
    assert_eq!(
        service::dispatch(&adapter, 90, &SeqInParcel::new(vec![]), &mut bad_out),
        STATUS_BAD_VALUE
    );

    // Sanity check one read sentinel vs normal read via dispatch
    let mut level_out = MockOutParcel::default();
    assert_eq!(
        service::dispatch(&adapter, 31, &SeqInParcel::new(vec![]), &mut level_out),
        STATUS_OK
    );
    assert_eq!(level_out.slots, vec![Token::I32(77)]);

    let mut unsup_out = MockOutParcel::default();
    assert_eq!(
        service::dispatch(&adapter, 9, &SeqInParcel::new(vec![]), &mut unsup_out),
        STATUS_OK
    );
    assert_eq!(unsup_out.slots, vec![Token::I32(K_READ_ERROR)]);
}
