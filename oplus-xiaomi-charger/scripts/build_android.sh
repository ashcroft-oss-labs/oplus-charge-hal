#!/usr/bin/env bash
# Cross-compile the Rust OPlus Charger HAL V12 service for Android aarch64.
#
# Optional env:
#   ANDROID_NDK_ROOT   Path to Android NDK (auto-detected if installed under ~/android-sdk/ndk/*)
#   LIBBINDER_NDK      Path to target libbinder_ndk.so exporting AServiceManager_addService
#                      (defaults to /teamspace/studios/this_studio/emerald/system/lib64/libbinder_ndk.so)
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NDK_ROOT="${ANDROID_NDK_ROOT:-${NDK:-}}"
if [ -z "$NDK_ROOT" ]; then
    for cand in \
        "/teamspace/studios/this_studio/android-sdk/ndk/27.3.13750724" \
        "/home/zeus/content/android-sdk/ndk/27.3.13750724" \
        "$HOME/android-sdk/ndk/"*; do
        if [ -d "$cand" ]; then
            NDK_ROOT="$cand"
            break
        fi
    done
fi
if [ -z "$NDK_ROOT" ] || [ ! -d "$NDK_ROOT" ]; then
    echo "ERROR: set ANDROID_NDK_ROOT to your Android NDK installation." >&2
    exit 1
fi

LIBBINDER="${LIBBINDER_NDK:-/teamspace/studios/this_studio/emerald/system/lib64/libbinder_ndk.so}"
if [ ! -f "$LIBBINDER" ]; then
    echo "ERROR: libbinder_ndk.so not found at: $LIBBINDER" >&2
    exit 1
fi

TOOLCHAIN="$NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
LINKER="$TOOLCHAIN/aarch64-linux-android31-clang"
STRIP_TOOL="$TOOLCHAIN/llvm-strip"
if [ ! -x "$LINKER" ]; then
    echo "ERROR: NDK clang linker not found at: $LINKER" >&2
    exit 1
fi

# Isolate libbinder_ndk.so in its own directory so -L does not shadow NDK libc/libm/libdl/liblog.
BINDER_LINK_DIR="$HERE/target/binder_link_dir"
mkdir -p "$BINDER_LINK_DIR"
ln -sf "$LIBBINDER" "$BINDER_LINK_DIR/libbinder_ndk.so"

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LINKER"
export RUSTFLAGS="-C link-arg=-L$BINDER_LINK_DIR -C link-arg=-lbinder_ndk -C link-arg=-llog -C link-arg=-Wl,--gc-sections"

echo "== Using NDK: $NDK_ROOT =="
echo "== Using libbinder_ndk: $LIBBINDER =="
echo "== Building aarch64-linux-android release =="
cd "$HERE"
cargo build --target aarch64-linux-android --release

BIN="target/aarch64-linux-android/release/oplus-charger-v12-service"
DIST="$HERE/dist/odm/bin/hw"
mkdir -p "$DIST"
cp "$BIN" "$DIST/vendor.oplus.hardware.charger-V12-service"

if [ -x "$STRIP_TOOL" ]; then
    "$STRIP_TOOL" --strip-unneeded "$DIST/vendor.oplus.hardware.charger-V12-service"
fi

echo "== Verifying ELF, DT_NEEDED, and LIBBINDER_NDK symbols =="
file "$DIST/vendor.oplus.hardware.charger-V12-service"
readelf -d "$DIST/vendor.oplus.hardware.charger-V12-service" | grep NEEDED
nm -D --undefined-only "$DIST/vendor.oplus.hardware.charger-V12-service" | grep -E 'LIBBINDER_NDK|U ' | head -n 40
sha256sum "$DIST/vendor.oplus.hardware.charger-V12-service"
ls -lh "$DIST/vendor.oplus.hardware.charger-V12-service"
