#!/usr/bin/env bash
# Read-only sysfs probe for Xiaomi emerald.
# Automatically uses `su -c` when run inside Termux on-device, or `adb shell` from a PC.
set -euo pipefail

run_target() {
  if [ -n "${TERMUX_VERSION:-}" ] || [ -d "/data/data/com.termux" ]; then
    su -c "$1"
  else
    adb shell "$1"
  fi
}

echo "=== DEVICE INFO ==="
run_target 'getprop ro.product.device; getprop ro.board.platform; getprop ro.build.version.release'

echo "=== POWER_SUPPLY DIRECTORIES & PERMISSIONS ==="
run_target 'ls -laZ /sys/class/power_supply/ /sys/class/power_supply/*/ 2>/dev/null || ls -la /sys/class/power_supply/*/'

echo "=== BATTERY / BMS / USB / AC / MAIN VALUES ==="
run_target 'for p in /sys/class/power_supply/battery/status /sys/class/power_supply/battery/capacity /sys/class/power_supply/battery/temp /sys/class/power_supply/battery/voltage_now /sys/class/power_supply/battery/current_now /sys/class/power_supply/battery/cycle_count /sys/class/power_supply/battery/charge_full /sys/class/power_supply/battery/charge_now /sys/class/power_supply/battery/charge_control_limit /sys/class/power_supply/battery/input_suspend /sys/class/power_supply/battery/night_charging /sys/class/power_supply/battery/smart_chg /sys/class/power_supply/bms/authentic /sys/class/power_supply/bms/soh /sys/class/power_supply/bms/soc_decimal /sys/class/power_supply/bms/fastcharge_mode /sys/class/power_supply/usb/online /sys/class/power_supply/usb/real_type /sys/class/power_supply/usb/type /sys/class/power_supply/usb/voltage_now /sys/class/power_supply/usb/input_current_now /sys/class/power_supply/usb/current_now /sys/class/power_supply/usb/quick_charge_type /sys/class/power_supply/usb/apdo_max /sys/class/power_supply/usb/power_max /sys/class/power_supply/ac/online /sys/class/power_supply/ac/type /sys/class/power_supply/main/cool_mode /sys/devices/platform/battery/Charging_CallState; do if [ -e "$p" ]; then v=$(cat "$p" 2>/dev/null | head -n 1); printf "%-55s = %s\n" "$p" "${v:-<unreadable>}"; else printf "%-55s = <missing>\n" "$p"; fi; done'
