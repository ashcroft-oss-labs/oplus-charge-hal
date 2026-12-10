#!/usr/bin/env bash
# Stage Android ODM overlay files and pack release zip archives under dist/.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$HERE/dist"
ODM_DIR="$DIST_DIR/odm"
BIN_PATH="$ODM_DIR/bin/hw/vendor.oplus.hardware.charger-V12-service"
ODM_ZIP="$DIST_DIR/oplus-charger-v12-odm.zip"
SEPOLICY_ZIP="$DIST_DIR/oplus-charger-v12-sepolicy.zip"
SUMS_FILE="$DIST_DIR/SHA256SUMS.txt"

if [ ! -f "$BIN_PATH" ]; then
    echo "ERROR: built binary missing at $BIN_PATH. Run ./scripts/build_android.sh first." >&2
    exit 1
fi

chmod 0755 "$BIN_PATH"

mkdir -p \
    "$ODM_DIR/bin/hw" \
    "$ODM_DIR/etc/init" \
    "$ODM_DIR/etc/permissions" \
    "$ODM_DIR/etc/vintf/manifest"

install -m 0644 \
    "$HERE/init/vendor.oplus.hardware.charger-V12-service.rc" \
    "$ODM_DIR/etc/init/vendor.oplus.hardware.charger-V12-service.rc"

install -m 0644 \
    "$HERE/permissions/vendor-oplus-hardware-charger.xml" \
    "$ODM_DIR/etc/permissions/vendor-oplus-hardware-charger.xml"

install -m 0644 \
    "$HERE/vintf/manifest_oplus_charger_aidl.xml" \
    "$ODM_DIR/etc/vintf/manifest/manifest_oplus_charger_aidl.xml"

rm -f "$ODM_ZIP" "$SEPOLICY_ZIP" "$SUMS_FILE"

pack_zip() {
    local base_dir="$1"
    local src_rel="$2"
    local out_zip="$3"
    if command -v zip >/dev/null 2>&1; then
        (cd "$base_dir" && zip -r -9 "$out_zip" "$src_rel")
    elif command -v python3 >/dev/null 2>&1; then
        python3 - "$base_dir" "$src_rel" "$out_zip" << 'PY'
import os, sys, zipfile
base_dir, src_rel, out_zip = sys.argv[1], sys.argv[2], sys.argv[3]
root_path = os.path.join(base_dir, src_rel)
with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
    for cur, dirs, files in os.walk(root_path):
        dirs.sort()
        files.sort()
        rel_dir = os.path.relpath(cur, base_dir) + "/"
        zf.write(cur, rel_dir)
        for name in files:
            full = os.path.join(cur, name)
            rel = os.path.relpath(full, base_dir)
            zf.write(full, rel)
PY
    else
        echo "ERROR: neither 'zip' nor 'python3' is available to create archives." >&2
        exit 1
    fi
}

pack_zip "$DIST_DIR" "odm" "$ODM_ZIP"
pack_zip "$HERE" "sepolicy" "$SEPOLICY_ZIP"

(
    cd "$DIST_DIR"
    sha256sum \
        "oplus-charger-v12-odm.zip" \
        "oplus-charger-v12-sepolicy.zip" \
        "odm/bin/hw/vendor.oplus.hardware.charger-V12-service" > "$SUMS_FILE"
)

echo "=== ODM ZIP CONTENTS ==="
unzip -l "$ODM_ZIP"
echo "=== SEPOLICY ZIP CONTENTS ==="
unzip -l "$SEPOLICY_ZIP"
echo "=== SHA256SUMS ==="
cat "$SUMS_FILE"
