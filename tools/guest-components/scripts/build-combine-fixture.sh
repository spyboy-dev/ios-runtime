#!/bin/bash
# Build the Combine fixture two ways:
#  1. macOS host binary against the system Combine (behavior proof:
#     the guest module must produce the identical sequence).
#  2. arm64-apple-ios binary against the guest Combine module +
#     guest Foundation, packaged as an IPA for the qemu gate.
set -euo pipefail
OUT="${OUT:-$PWD/out}"
GC_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FIXTURE_DIR="$GC_DIR/fixture-combine"
EXPECTED="COMBINE squares=4,9 current=10,20 just=5 fail=1 empty=1 compact=1,3 count=7 will=3"
mkdir -p "$OUT/combine-fixture"

echo "== host build + run (system Combine)"
swiftc -O -o "$OUT/combine-fixture/CombineFixture-host" "$FIXTURE_DIR/CombineFixture.swift"
RESULT="$("$OUT/combine-fixture/CombineFixture-host")"
echo "host result: $RESULT"
[ "$RESULT" = "$EXPECTED" ] || { echo "unexpected host result"; exit 1; }

echo "== guest build (arm64-apple-ios18.0, guest Combine)"
# Same Xcode 16 pairing as build-opencombine.sh: the guest
# Combine interface was emitted by that compiler, and the
# Xcode 26 SDK Dispatch interface imports Combine, which makes
# the fixture module graph circular. The shadow modules from
# the Combine build strip those imports.
SDK="$(xcrun --sdk iphoneos --show-sdk-path)"
SWIFTC=swiftc
DEVELOPER_DIR=""
for xc in /Applications/Xcode_16.4.app /Applications/Xcode_16.3.app /Applications/Xcode_16.2.app /Applications/Xcode_16.1.app /Applications/Xcode_16.0.app; do
  if [ -x "$xc/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/swiftc" ]; then
    SWIFTC="$xc/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/swiftc"
    DEVELOPER_DIR="$xc/Contents/Developer"
    SDK="$xc/Contents/Developer/Platforms/iPhoneOS.platform/Developer/SDKs/iPhoneOS.sdk"
    break
  fi
done
echo "swiftc: $SWIFTC"
DEVELOPER_DIR="$DEVELOPER_DIR" "$SWIFTC" -O \
  -target arm64-apple-ios18.0 \
  -sdk "$SDK" \
  -I "$OUT/combine/shadow-modules" \
  -I "$OUT/combine/modules" \
  -I "$OUT/foundation" \
  -L "$OUT/swift-runtime" \
  "$OUT/combine/Combine" \
  "$OUT/foundation/libswiftFoundation.dylib" \
  -Xlinker -rpath -Xlinker /usr/lib/swift \
  -o "$OUT/combine-fixture/CombineFixture-guest" \
  "$FIXTURE_DIR/CombineFixture.swift"
file "$OUT/combine-fixture/CombineFixture-guest"
otool -L "$OUT/combine-fixture/CombineFixture-guest"
echo "fixture s7Combine references: $(nm -u "$OUT/combine-fixture/CombineFixture-guest" | grep -c 's7Combine' || true)"

APP="$OUT/combine-fixture/CombineFixture.app"
mkdir -p "$APP"
cp "$OUT/combine-fixture/CombineFixture-guest" "$APP/CombineFixture"
cat > "$APP/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key><string>CombineFixture</string>
	<key>CFBundleIdentifier</key><string>dev.spyboy.combinefixture</string>
	<key>CFBundleName</key><string>CombineFixture</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>1.0</string>
	<key>CFBundleVersion</key><string>1</string>
	<key>MinimumOSVersion</key><string>18.0</string>
</dict>
</plist>
PLIST
mkdir -p "$OUT/combine-fixture/Payload"
cp -R "$APP" "$OUT/combine-fixture/Payload/"
(cd "$OUT/combine-fixture" && zip -qr CombineFixture.ipa Payload)
ls -lh "$OUT/combine-fixture"
