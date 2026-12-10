#!/bin/sh
# Build the oracle probe Mach-O and its IPA fixture.
#
# Outputs:
#   $1/oracle-probes        (default $1: this directory's build/)
#   tests/fixtures/oracle-probes-app.ipa
#
# The same Mach-O runs on both sides of the diff: under
# ipswrun against real iOS, and inside the IPA fixture under
# this runtime. It links Foundation/CoreFoundation/libobjc/
# libSystem by their real install names through the .tbd
# stubs in stub-libs/.
#
# Requires NDK r27c at ~/workspace/android-toolchain (clang +
# ld64.lld), the same route as tools/guest-dylib.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
NDK="$HOME/workspace/android-toolchain/sdk/ndk/android-ndk-r27c/toolchains/llvm/prebuilt/linux-x86_64/bin"
SDK="$DIR/../stub-sdk/include"
OUT_DIR="${1:-$DIR/build}"
IPA_OUT="${2:-$DIR/../../tests/fixtures/oracle-probes-app.ipa}"
mkdir -p "$OUT_DIR"

# Framework-style stub layout for -F.
STUBS="$OUT_DIR/stub-libs"
mkdir -p "$STUBS/Foundation.framework" "$STUBS/CoreFoundation.framework"
cp "$DIR/stub-libs/Foundation.tbd" "$STUBS/Foundation.framework/Foundation.tbd"
cp "$DIR/stub-libs/CoreFoundation.tbd" "$STUBS/CoreFoundation.framework/CoreFoundation.tbd"
cp "$DIR/stub-libs/libobjc.tbd" "$STUBS/libobjc.tbd"
cp "$DIR/stub-libs/libSystem.tbd" "$STUBS/libSystem.tbd"

"$NDK/clang" -target arm64-apple-ios -nostdlib -ffreestanding \
  -fno-stack-protector -fno-objc-arc \
  -I "$SDK" -I "$DIR" \
  -c "$DIR/probes.m" -o "$OUT_DIR/probes.o"
"$NDK/ld64.lld" -arch arm64 -platform_version ios 14.0 18.0 \
  -F "$STUBS" -L "$STUBS" \
  "$OUT_DIR/probes.o" \
  -framework Foundation -framework CoreFoundation -lobjc -lSystem \
  -o "$OUT_DIR/oracle-probes"

mkdir -p "$(dirname "$IPA_OUT")"
python3 "$DIR/package_ipa.py" "$OUT_DIR/oracle-probes" "$IPA_OUT"
echo "built $OUT_DIR/oracle-probes"
echo "built $IPA_OUT"
