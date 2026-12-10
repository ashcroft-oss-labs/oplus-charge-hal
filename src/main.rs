//! Binary entrypoint for `vendor.oplus.hardware.charger-V12-service`.

use oplus_xiaomi_charger::adapter::OplusChargerAdapter;
use oplus_xiaomi_charger::backend::{ChargerBackend, XiaomiEmeraldBackend};
use oplus_xiaomi_charger::config::ChargerConfig;
use oplus_xiaomi_charger::log;
use oplus_xiaomi_charger::service;

fn init_adapter() -> &'static OplusChargerAdapter<XiaomiEmeraldBackend> {
    let config = ChargerConfig::from_env();
    log::set_debug_enabled(config.debug_logging);
    let backend = XiaomiEmeraldBackend::new(config.sysfs_root.clone());
    let caps = backend.probe_capabilities();
    log::debug(&format!(
        "probed sysfs_root={}: present={} missing={}",
        config.sysfs_root.display(),
        caps.present_nodes.len(),
        caps.missing_nodes.len()
    ));
    Box::leak(Box::new(OplusChargerAdapter::new(backend, config)))
}

#[cfg(target_os = "android")]
fn main() {
    let adapter = init_adapter();
    if std::env::args().any(|a| a == "--dump") {
        print!("{}", service::dump_summary(adapter));
        return;
    }
    let rc = oplus_xiaomi_charger::binder::register_and_run(adapter);
    if rc != 0 {
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "android"))]
fn main() {
    let adapter = init_adapter();
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--dump") {
        print!("{}", service::dump_summary(adapter));
    } else {
        println!(
            "oplus-xiaomi-charger host diagnostic binary (use --dump; Android Binder runs on target_os = \"android\")"
        );
    }
}
