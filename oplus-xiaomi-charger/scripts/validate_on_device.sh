#!/usr/bin/env bash
# Device validation script for the OPlus-to-Xiaomi Charger HAL on emerald.
# Automatically uses `su -c` when run inside Termux on-device, or `adb shell` from a PC.
set -euo pipefail

run_target() {
  if [ -n "${TERMUX_VERSION:-}" ] || [ -d "/data/data/com.termux" ]; then
    su -c "$1"
  else
    adb shell "$1"
  fi
}

echo "=== 1. SERVICE REGISTRATION CHECK ==="
run_target 'service list | grep -i "vendor.oplus.hardware.charger" || true'
run_target 'lshal | grep -i "micharge" || true'

echo "=== 2. PROCESS & COEXISTENCE CHECK ==="
run_target 'ps -AZ | grep -E "charger|micharge" || true'

echo "=== 3. DUMPSYS BATTERY & OPLUS CHARGER HAL ==="
run_target 'dumpsys vendor.oplus.hardware.charger.ICharger/default || true'
run_target 'dumpsys battery || true'

echo "=== 4. SELINUX DENIALS & HAL LOGS ==="
run_target 'logcat -d -s "vendor.oplus.hardware.charger-V12-service" | tail -n 50 || true'
run_target 'dmesg | grep -iE "avc:.*charger|hal_charger_oplus" | tail -n 30 || true'
