#!/bin/bash
# Build the SwiftUI fixture app for arm64-apple-ios against the guest
# SwiftUI module + guest Foundation/runtime, and package
# it as an IPA. The binary records the guest install names
# (/System/Library/Frameworks/SwiftUI.framework/SwiftUI etc.), so the
# bind proof measures the same binding a real guest app performs.
set -euo pipefail
OUT="${OUT:-$PWD/out}"
GC_DIR="$(cd "$(dirname "$0")/.." && pwd)"
FIXTURE_DIR="$GC_DIR/fixture-swiftui"
mkdir -p "$OUT/swiftui-fixture"

SDK="$(xcrun --sdk iphoneos --show-sdk-path)"
SHIMS=()
for shim in "$OUT/swiftui"/OpenRenderBoxShims "$OUT/swiftui"/OpenCoreGraphicsShims*; do
  [ -f "$shim" ] && SHIMS+=("$shim")
done
# SwiftUI's interface pulls in C/C++ modules (ComputeCxx and friends);
# hand the compiler the modulemaps Xcode generated for the SwiftUI
# build, and enable C++ interop to match how those modules were built.
MODULEMAPS=()
for mm in "$OUT/swiftui-derived/Build/Intermediates.noindex/GeneratedModuleMaps-iphoneos"/*.modulemap; do
  [ -f "$mm" ] && MODULEMAPS+=(-Xcc "-fmodule-map-file=$mm")
done
# Cxx targets ship their own modulemaps in the checkouts (Xcode does
# not copy them into GeneratedModuleMaps). Add only the *Cxx ones:
# blanket-adding checkout modulemaps redefines Platform/Utilities
# across packages.
for mm in "$OUT/swiftui-derived/SourcePackages/checkouts"/*/Sources/*Cxx/include/module.modulemap; do
  [ -f "$mm" ] && MODULEMAPS+=(-Xcc "-fmodule-map-file=$mm" -Xcc "-I$(dirname "$mm")")
done
# COpenSwiftUI (required by the 0.26.0 interface) lives somewhere in
# the OpenSwiftUI checkout; add every modulemap from that package.
while IFS= read -r mm; do
  echo "modulemap: $mm"
  MODULEMAPS+=(-Xcc "-fmodule-map-file=$mm" -Xcc "-I$(dirname "$mm")")
done < <(find "$GC_DIR/src/OpenSwiftUI/Sources/COpenSwiftUI" -name 'module.modulemap')
# SwiftUI's interface also requires the UIFoundation_Private clang
# module, declared by OpenSwiftUI_SPI's own modulemap in the renamed
# OpenSwiftUI checkout (it also declares the other *_Private shims).
mm="$GC_DIR/src/OpenSwiftUI/Sources/OpenSwiftUI_SPI/module.modulemap"
if [ -f "$mm" ]; then
  MODULEMAPS+=(-Xcc "-fmodule-map-file=$mm" -Xcc "-I$(dirname "$mm")")
else
  echo "FAIL: OpenSwiftUI_SPI modulemap not found at $mm"
  exit 1
fi
# C++20 mode (needed by the Cxx modules' concepts) rejects
# RenderBox's unnamed-struct parameters; name the struct in the
# built headers (layout unchanged, fixture never calls it).
python3 - "$OUT" <<'PYEOF'
import glob, os, pathlib, stat, sys
for f in glob.glob(sys.argv[1] + "/swiftui-derived/Build/Products/Release-iphoneos/PackageFrameworks/RenderBox.framework/Headers/*.h"):
    p = pathlib.Path(f); s = p.read_text()
    old = "struct { float x; float y; float z; }"
    if old in s:
        # C++ also forbids defining even a named struct in a
        # parameter type; hoist the definition to the top.
        s = s.replace(old, "struct RBVector3")
        s = "struct RBVector3 { float x; float y; float z; };\n" + s
        os.chmod(f, stat.S_IRUSR | stat.S_IWUSR | stat.S_IRGRP | stat.S_IROTH)
        p.write_text(s); print("patched", f)
PYEOF
# Private swiftinterfaces in the built products come from
# DarwinPrivateFrameworks (Swift 6.1.2) and this compiler rejects
# them; the fixture only needs public interfaces.
find "$OUT/swiftui-derived/Build/Products/Release-iphoneos/PackageFrameworks" \
  -name '*.private.swiftinterface' -delete
# C++20 mode also parses COpenSwiftUI's ObjC headers, where a
# parameter named `class` is a keyword; rename it in the checkout.
python3 - "$GC_DIR" <<'PYEOF'
import glob, os, pathlib, re, stat, sys
for f in glob.glob(sys.argv[1] + "/src/OpenSwiftUI/Sources/COpenSwiftUI/**/*.h", recursive=True):
    p = pathlib.Path(f); s = p.read_text()
    n = re.sub(r"\bClass class\b", "Class cls", s)
    if n != s:
        os.chmod(f, stat.S_IRUSR | stat.S_IWUSR | stat.S_IRGRP | stat.S_IROTH)
        p.write_text(n); print("patched", f)
PYEOF
swiftc -O \
  -parse-as-library \
  -target arm64-apple-ios18.0 \
  -sdk "$SDK" \
  -cxx-interoperability-mode=default \
  -Xcc -std=c++20 \
  -F "$SDK/System/Library/PrivateFrameworks" \
  "${MODULEMAPS[@]}" \
  -I "$OUT/swiftui/modules" \
  -I "$OUT/foundation" \
  -L "$OUT/swift-runtime" \
  "$OUT/swiftui/SwiftUI" \
  "${SHIMS[@]}" \
  "$OUT/foundation/libswiftFoundation.dylib" \
  -Xlinker -rpath -Xlinker /usr/lib/swift \
  -o "$OUT/swiftui-fixture/SwiftUIFixture-guest" \
  "$FIXTURE_DIR/SwiftUIFixture.swift"
file "$OUT/swiftui-fixture/SwiftUIFixture-guest"
otool -L "$OUT/swiftui-fixture/SwiftUIFixture-guest"
echo "fixture s7SwiftUI references: $(nm -u "$OUT/swiftui-fixture/SwiftUIFixture-guest" | grep -c 's7SwiftUI' || true)"

APP="$OUT/swiftui-fixture/SwiftUIFixture.app"
mkdir -p "$APP"
cp "$OUT/swiftui-fixture/SwiftUIFixture-guest" "$APP/SwiftUIFixture"
cat > "$APP/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key><string>SwiftUIFixture</string>
	<key>CFBundleIdentifier</key><string>dev.spyboy.swiftuifixture</string>
	<key>CFBundleName</key><string>SwiftUIFixture</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>1.0</string>
	<key>CFBundleVersion</key><string>1</string>
	<key>MinimumOSVersion</key><string>18.0</string>
	<key>UIApplicationSceneManifest</key>
	<dict>
		<key>UIApplicationSupportsMultipleScenes</key><false/>
	</dict>
</dict>
</plist>
PLIST
mkdir -p "$OUT/swiftui-fixture/Payload"
cp -R "$APP" "$OUT/swiftui-fixture/Payload/"
(cd "$OUT/swiftui-fixture" && zip -qr SwiftUIFixture.ipa Payload)
ls -lh "$OUT/swiftui-fixture"
