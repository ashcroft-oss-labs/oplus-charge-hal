#!/usr/bin/env bash
# Cross-compile the Rust OPlus Charger HAL V12 service for Android aarch64.
#
# Optional env:
#   ANDROID_NDK_ROOT   Path to Android NDK (auto-detected on CI / local SDK installs)
#   LIBBINDER_NDK      Optional path to device libbinder_ndk.so; when unset, a versioned
#                      LLNDK stub (LIBBINDER_NDK + LIBBINDER_NDK30) is generated for linking.
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NDK_CLANG_REL="toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android31-clang"

NDK_ROOT="${ANDROID_NDK_ROOT:-${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:-${NDK:-}}}}"
if [ -z "$NDK_ROOT" ] || [ ! -x "$NDK_ROOT/$NDK_CLANG_REL" ]; then
    NDK_ROOT=""
    CANDIDATES=()
    for base in \
        "${ANDROID_HOME:+${ANDROID_HOME}/ndk}" \
        "${ANDROID_SDK_ROOT:+${ANDROID_SDK_ROOT}/ndk}" \
        "$HOME/android-sdk/ndk" \
        "/usr/local/lib/android/sdk/ndk"; do
        if [ -n "$base" ] && [ -d "$base" ]; then
            while IFS= read -r dir; do
                CANDIDATES+=("$dir")
            done < <(ls -1d "$base"/* 2>/dev/null | sort -Vr || true)
        fi
    done
    for cand in "${CANDIDATES[@]}"; do
        if [ -n "$cand" ] && [ -x "$cand/$NDK_CLANG_REL" ]; then
            NDK_ROOT="$cand"
            break
        fi
    done
fi

if [ -z "$NDK_ROOT" ] || [ ! -d "$NDK_ROOT" ]; then
    echo "ERROR: Android NDK not found. Set ANDROID_NDK_ROOT or install NDK API 31+." >&2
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

if [ -n "${LIBBINDER_NDK:-}" ]; then
    if [ ! -f "$LIBBINDER_NDK" ]; then
        echo "ERROR: LIBBINDER_NDK is set but file not found: $LIBBINDER_NDK" >&2
        exit 1
    fi
    ln -sf "$LIBBINDER_NDK" "$BINDER_LINK_DIR/libbinder_ndk.so"
    BINDER_SOURCE="$LIBBINDER_NDK"
else
    cat > "$BINDER_LINK_DIR/libbinder_ndk_stub.c" << 'EOF'
void ABinderProcess_joinThreadPool(void) {}
void ABinderProcess_setThreadPoolMaxThreadCount(void) {}
void AIBinder_Class_define(void) {}
void AIBinder_Class_setOnDump(void) {}
void AIBinder_decStrong(void) {}
void AIBinder_markVintfStability(void) {}
void AIBinder_new(void) {}
void AParcel_getDataPosition(void) {}
void AParcel_readBool(void) {}
void AParcel_readInt32(void) {}
void AParcel_readString(void) {}
void AParcel_setDataPosition(void) {}
void AParcel_writeInt32(void) {}
void AParcel_writeStatusHeader(void) {}
void AParcel_writeString(void) {}
void AServiceManager_addService(void) {}
void AStatus_delete(void) {}
void AStatus_newOk(void) {}
EOF
    cat > "$BINDER_LINK_DIR/libbinder_ndk.map" << 'EOF'
LIBBINDER_NDK {
  global:
    ABinderProcess_joinThreadPool;
    ABinderProcess_setThreadPoolMaxThreadCount;
    AIBinder_Class_define;
    AIBinder_Class_setOnDump;
    AIBinder_decStrong;
    AIBinder_new;
    AParcel_getDataPosition;
    AParcel_readBool;
    AParcel_readInt32;
    AParcel_readString;
    AParcel_setDataPosition;
    AParcel_writeInt32;
    AParcel_writeStatusHeader;
    AParcel_writeString;
    AServiceManager_addService;
    AStatus_delete;
    AStatus_newOk;
  local: *;
};

LIBBINDER_NDK30 {
  global:
    AIBinder_markVintfStability;
} LIBBINDER_NDK;
EOF
    "$LINKER" -shared -nostdlib \
        -Wl,-soname,libbinder_ndk.so \
        -Wl,--version-script="$BINDER_LINK_DIR/libbinder_ndk.map" \
        "$BINDER_LINK_DIR/libbinder_ndk_stub.c" \
        -o "$BINDER_LINK_DIR/libbinder_ndk.so"
    BINDER_SOURCE="generated LLNDK stub ($BINDER_LINK_DIR/libbinder_ndk.so)"
fi

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$LINKER"
export RUSTFLAGS="-C link-arg=-L$BINDER_LINK_DIR -C link-arg=-lbinder_ndk -C link-arg=-llog -C link-arg=-Wl,--gc-sections"

echo "== Using NDK: $NDK_ROOT =="
echo "== Using libbinder_ndk: $BINDER_SOURCE =="
echo "== Building aarch64-linux-android release =="
cd "$HERE"
cargo build --target aarch64-linux-android --release

BIN="target/aarch64-linux-android/release/oplus-charger-v12-service"
DIST="$HERE/dist/odm/bin/hw"
OUT_BIN="$DIST/vendor.oplus.hardware.charger-V12-service"
mkdir -p "$DIST"
cp "$BIN" "$OUT_BIN"
chmod 0755 "$OUT_BIN"

if [ -x "$STRIP_TOOL" ]; then
    "$STRIP_TOOL" --strip-unneeded "$OUT_BIN"
fi

echo "== Verifying ELF, DT_NEEDED, and LIBBINDER_NDK symbols =="
file "$OUT_BIN"
readelf -d "$OUT_BIN" | grep NEEDED
DYNSYMS="$(nm -D --undefined-only "$OUT_BIN")"
printf '%s\n' "$DYNSYMS" | grep -E 'LIBBINDER_NDK|U ' | head -n 40
printf '%s\n' "$DYNSYMS" | grep -q 'AServiceManager_addService@LIBBINDER_NDK'
printf '%s\n' "$DYNSYMS" | grep -q 'AIBinder_markVintfStability@LIBBINDER_NDK30'
sha256sum "$OUT_BIN"
ls -lh "$OUT_BIN"
