#!/bin/sh
# Build the guest iAd dylib into the guest system
# image. Real arm64 Mach-O, install name
# /System/Library/Frameworks/iAd.framework/iAd,
# linking GuestFoundation by install name so covered
# selectors run as guest IMPs under the true framework
# origin. Requires NDK r27c at ~/workspace/android-toolchain.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
NDK="$HOME/workspace/android-toolchain/sdk/ndk/android-ndk-r27c/toolchains/llvm/prebuilt/linux-x86_64/bin"
SDK="$DIR/../stub-sdk/include"
OUT_ROOT="${1:-$DIR}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/stub-libs/GuestFoundation.framework" \
  "$WORK/stub-libs/iAd.framework" \
  "$WORK/stub-libs/CoreFoundation.framework" \
  "$WORK/stub-libs/Foundation.framework"
cp "$DIR/stub-libs/GuestFoundation.tbd" "$WORK/stub-libs/GuestFoundation.framework/GuestFoundation.tbd"
cp "$DIR/stub-libs/iAd.tbd" "$WORK/stub-libs/iAd.framework/iAd.tbd"
cp "$DIR/../build-calculator/stub-libs/CoreFoundation.tbd" "$WORK/stub-libs/CoreFoundation.framework/CoreFoundation.tbd"
cp "$DIR/../build-calculator/stub-libs/Foundation.tbd" "$WORK/stub-libs/Foundation.framework/Foundation.tbd"
cp "$DIR/stub-libs/libobjc.tbd" "$WORK/stub-libs/libobjc.tbd"
cp "$DIR/stub-libs/libSystem-bridge.tbd" "$WORK/stub-libs/libSystem.tbd"
"$NDK/clang" -target arm64-apple-ios -nostdlib -ffreestanding \
  -fno-stack-protector -fno-objc-arc \
  -I "$SDK" -I "$DIR/src" \
  -c "$DIR/src/GuestIAd.m" -o "$WORK/GuestIAd.o"
"$NDK/ld64.lld" -dylib -arch arm64 -platform_version ios 15.0 18.0 \
  -install_name /System/Library/Frameworks/iAd.framework/iAd \
  -F "$WORK/stub-libs" -L "$WORK/stub-libs" \
  "$WORK/GuestIAd.o" \
  -framework GuestFoundation -framework Foundation \
  -framework CoreFoundation -lobjc -lSystem \
  -o "$WORK/iAd"
FW_DIR="$OUT_ROOT/guest-system/System/Library/Frameworks/iAd.framework"
mkdir -p "$FW_DIR"
cp "$WORK/iAd" "$FW_DIR/iAd"
cat > "$FW_DIR/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key>
	<string>iAd</string>
	<key>CFBundleIdentifier</key>
	<string>com.example.guestiad</string>
	<key>CFBundleName</key>
	<string>iAd</string>
	<key>CFBundlePackageType</key>
	<string>FMWK</string>
	<key>CFBundleShortVersionString</key>
	<string>1.0</string>
	<key>CFBundleVersion</key>
	<string>1</string>
	<key>MinimumOSVersion</key>
	<string>15.0</string>
</dict>
</plist>
PLIST
echo "built $FW_DIR/iAd"
