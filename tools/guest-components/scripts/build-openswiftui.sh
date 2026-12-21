#!/bin/bash
# Build guest SwiftUI from OpenSwiftUI 0.26.0 (MIT, OpenSwiftUIProject)
# for arm64-apple-ios, renamed to modules SwiftUI / SwiftUICore so
# Xcode-compiled guest apps bind against it.
#
# Pin rationale: 0.26.0 implements Button (Status: Complete) and wires
# the UIKit hosting gesture system (UIKitResponderEventBindingBridge);
# 0.20.0 had Button as an Empty stub and gesture hosting unwired, so
# taps could never reach the view graph. 0.21.0+ declare
# swift-tools 6.3; the workflow selects the newest Xcode on the
# runner, and if its Swift is still < 6.3 the manifest tools-version
# is lowered to 6.2 in the clone (source compatibility is then proven
# or refuted by this build).
#
# Configuration (env gates in OpenSwiftUI's Package.swift):
# - Compute graph backend (open source) instead of Apple's private
#   AttributeGraph; OpenRenderBox shims instead of private RenderBox.
# - No DarwinPrivateFrameworks links (CoreUI/CoreSVG/SFSymbols/
#   BacklightServices off): the guest image has no private frameworks,
#   and the prior attempt (run 47630473321) died at
#   ComputeTargetDependencyGraph with those targets in the graph.
# - SwiftUI renderer off: it would link Apple's real SwiftUI.framework.
# - Dynamic library product: SwiftUI.framework (Core linked in),
#   matching the real system layout.
set -euo pipefail
OUT="${OUT:-$PWD/out}"
SRC="${SRC:-$PWD/src}"
GC_DIR="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$OUT/swiftui" "$SRC"
REPORT="$OUT/swiftui/swiftui-report.txt"

PIN_TAG="0.26.0"
PIN_SHA="ce3bd38c37e98228e4fd9c3a357d75ac51b28f55"

if [ ! -d "$SRC/OpenSwiftUI" ]; then
  git clone --depth 1 --branch "$PIN_TAG" \
    https://github.com/OpenSwiftUIProject/OpenSwiftUI.git "$SRC/OpenSwiftUI"
fi
cd "$SRC/OpenSwiftUI"
HEAD_SHA="$(git rev-parse HEAD)"
echo "OpenSwiftUI HEAD: $HEAD_SHA (pin $PIN_SHA)"
[ "$HEAD_SHA" = "$PIN_SHA" ] || { echo "FAIL: pin mismatch"; exit 1; }

# GD01+GD02+GD03+GD04+GD05+GD06+GD07+GD08 guest diagnostic patches (phase12-22): GD markers
# to stderr, zero behavior change.
# Applied on the pristine pinned checkout, before module rename.
for GD_PATCH in "$GC_DIR/patches/openswiftui-0.26.0-gd01.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd02.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd03.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd04.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd05.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd06.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd07.patch" \
                "$GC_DIR/patches/openswiftui-0.26.0-gd08.patch"; do
  echo "GD patch $GD_PATCH sha256: $(shasum -a 256 "$GD_PATCH" | cut -d' ' -f1)"
  if git apply --check "$GD_PATCH" 2>/dev/null; then
    git apply "$GD_PATCH"
    echo "GD patch applied: $GD_PATCH"
  elif git apply --reverse --check "$GD_PATCH" 2>/dev/null; then
    echo "GD patch already applied: $GD_PATCH"
  else
    echo "FAIL: GD patch does not apply: $GD_PATCH"; exit 1
  fi
done

SWIFT_VER="$(swift --version | head -1)"
echo "toolchain: $SWIFT_VER"
# Lower the manifest tools-version unconditionally: xcodebuild's
# package resolver uses the selected Xcode's SwiftPM (6.2.1 on
# Xcode 26.2) even when TOOLCHAINS points at the swift.org 6.3.3
# toolchain, and refuses a 6.3 manifest before compiling anything
# (run 50348320673). The sources still compile with Swift 6.3.3.
echo "== lowering manifest tools-version 6.3 -> 6.2 for xcodebuild resolver"
sed -i '' 's|// swift-tools-version: 6.3|// swift-tools-version: 6.2|' Package.swift
head -1 Package.swift

echo "== module rename OpenSwiftUI -> SwiftUI, OpenSwiftUICore -> SwiftUICore"
python3 "$GC_DIR/scripts/rename-openswiftui.py" "$SRC/OpenSwiftUI"

# LegacyPreviewProvider bridges OpenSwiftUI previews to Apple's real
# SwiftUI (import SwiftUI). After the rename this module IS SwiftUI,
# so the import is a self-import and PreviewContext conformances
# collide (invalid redeclaration of subscript). Preview bridging to
# the real framework is meaningless in the guest image; drop the file.
rm -f "$SRC/OpenSwiftUI/Sources/SwiftUI/Integration/PreviewShims.swift"
# COpenSwiftUI's PreviewProvider.m links against the witness symbol
# from LegacyPreviewProvider.swift; keep a stub defining it.
cat > "$SRC/OpenSwiftUI/Sources/SwiftUI/Integration/LegacyPreviewProvider.swift" <<'STUB'
// Guest stub: upstream LegacyPreviewProvider bridges previews to
// Apple's real SwiftUI, which cannot exist after the module rename
// (this module IS SwiftUI). COpenSwiftUI links the witness symbol,
// so define it returning a dummy type; previews never run in guest.
private final class LegacyPreviewProviderWitnessStub {}

@_used
@_silgen_name("_OpenSwiftUI_LegacyPreviewProviderWitnessType")
public func legacyPreviewProviderWitnessType() -> Any.Type {
    LegacyPreviewProviderWitnessStub.self
}

// Mach-O spelling hedge: COpenSwiftUI references
// __OpenSwiftUI_LegacyPreviewProviderWitnessType; depending on
// whether silgen_name gets the platform underscore prefix, one of
// these two definitions is the referenced symbol. The other is a
// harmless extra export. (Run 49188438083: private stub did not
// resolve the reference.)
@_used
@_silgen_name("__OpenSwiftUI_LegacyPreviewProviderWitnessType")
public func legacyPreviewProviderWitnessTypeMachO() -> Any.Type {
    LegacyPreviewProviderWitnessStub.self
}
STUB
echo "stubbed LegacyPreviewProvider.swift, dropped PreviewShims.swift (real-SwiftUI preview bridge)"

export OPENSWIFTUI_OPENATTRIBUTESHIMS_COMPUTE=1
# Compute at OAG's default (0.4.1, swift-tools 6.3): the runner now
# ships Xcode 26.6 / Swift 6.3.3. The old 0.3.0-bugfix.1 pin (tools
# 6.2 era) lacks InputOptions/TraceFlags that 0.26.0's shims use.
export OPENSWIFTUI_OPENATTRIBUTESHIMS_ATTRIBUTEGRAPH=0
export OPENSWIFTUI_OPENATTRIBUTESHIMS_DANCEUIGRAPH=0
export OPENSWIFTUI_RENDERBOX=0
export OPENSWIFTUI_LINK_COREUI=0
export OPENSWIFTUI_LINK_CORESVG=0
export OPENSWIFTUI_LINK_SFSYMBOLS=0
# FeatureFlags/Symbols/CoreMaterial/Gestures are private frameworks
# with no guest image; linking them binds Swift protocol descriptors
# to bulk placeholders and the runtime aborts validating generic
# witness tables (GestureContainerFeature: FeatureFlagsKey).
export OPENSWIFTUI_LINK_FEATUREFLAGS=0
export OPENSWIFTUI_LINK_SYMBOLS=0
export OPENSWIFTUI_LINK_COREMATERIAL=0
export OPENSWIFTUI_LINK_GESTURES=0
export OPENSWIFTUI_LINK_BACKLIGHTSERVICES=0
export OPENSWIFTUI_SWIFTUI_RENDERER=0
export OPENSWIFTUI_SYMBOL_LOCATOR=0
export OPENSWIFTUI_SUPPORT_MULTI_PRODUCTS=1
export OPENSWIFTUI_LIBRARY_TYPE=dynamic
export OPENSWIFTUI_WERROR=0
export OPENSWIFTUI_LINK_TESTING=0
export OPENSWIFTUI_SWIFT_LOG=0
export OPENSWIFTUI_SWIFT_CRYPTO=0
export OPENSWIFTUI_TARGET_RELEASE=2024

for attempt in 1 2 3; do
  if swift package resolve; then break; fi
  echo "resolve attempt $attempt failed; retrying"; sleep 10
  [ "$attempt" = 3 ] && exit 1
done
swift package show-dependencies 2>/dev/null | head -40 || true

# xcodebuild reads dependency checkouts from the cloned source
# packages dir; point it at the SwiftPM .build tree resolved above
# so the lowered manifests below are the ones it reads, instead of
# fetching fresh 6.3 manifests into derived data.
# Same resolver limit for dependency manifests (openobservation,
# openrenderbox, openattributegraph declare tools 6.3): lower every
# checkout manifest xcodebuild will read. Sources still compile
# with the Swift 6.3.3 toolchain via TOOLCHAINS.
for root in "$OUT/swiftui-derived/SourcePackages/checkouts" \
            "$SRC/OpenSwiftUI/.build/checkouts"; do
  [ -d "$root" ] || continue
  find "$root" -maxdepth 2 -name 'Package*.swift' -print0 |
    while IFS= read -r -d '' manifest; do
      if head -1 "$manifest" | grep -q 'swift-tools-version: 6.3'; then
        echo "lowering tools-version: $manifest"
        chmod u+w "$manifest" 2>/dev/null || true
        sed -i '' 's|// swift-tools-version: 6.3|// swift-tools-version: 6.2|' "$manifest"
      fi
    done
done

# Typed-allocator clang flags are dropped by the clang wrapper the
# workflow installs into the swift.org toolchain.
# -Wno-elaborated-enum-base: the swift.org 6.3.3 clang errors on
# OpenRenderBoxCxx ORBPath.h forward enums that Xcode 26.6's clang
# accepts (run 50360404806).
set +e
xcodebuild build \
  -scheme SwiftUI \
  -destination 'generic/platform=iOS' \
  -configuration Release \
  -derivedDataPath "$OUT/swiftui-derived" \
  -clonedSourcePackagesDirPath "$SRC/OpenSwiftUI/.build" \
  -skipMacroValidation \
  -skipPackagePluginValidation \
  BUILD_LIBRARY_FOR_DISTRIBUTION=YES \
  OTHER_CFLAGS='$(inherited) -Wno-elaborated-enum-base' \
  OTHER_CPLUSPLUSFLAGS='$(inherited) -Wno-elaborated-enum-base' \
  > "$OUT/swiftui/xcodebuild.log" 2>&1
status=$?
set -e
tail -40 "$OUT/swiftui/xcodebuild.log"
echo "== compiler errors"
grep -E 'error:' "$OUT/swiftui/xcodebuild.log" | sort | uniq -c | sort -rn | head -30 || true
echo "xcodebuild SwiftUI exit: $status"
if [ "$status" -ne 0 ]; then
  xcodebuild -list 2>&1 | head -40
  exit "$status"
fi

PROD="$OUT/swiftui-derived/Build/Products/Release-iphoneos"
echo "products dir: $PROD"
ls "$PROD" | head -30

mkdir -p "$OUT/swiftui/modules" "$OUT/swiftui/licenses"
# One dynamic product: SwiftUI.framework (Core target statically
# linked in, ABI name SwiftUI), matching how guest apps bind.
for fw in SwiftUI; do
  BIN="$PROD/PackageFrameworks/$fw.framework/$fw"
  [ -f "$BIN" ] || BIN="$(find "$OUT/swiftui-derived" -path "*$fw.framework/$fw" -type f | grep -v dSYM | head -1)"
  [ -n "$BIN" ] && [ -f "$BIN" ] || { echo "FAIL: $fw binary not found"; exit 1; }
  cp "$BIN" "$OUT/swiftui/$fw"
  install_name_tool -id "/System/Library/Frameworks/$fw.framework/$fw" "$OUT/swiftui/$fw"
  strip -x "$OUT/swiftui/$fw" || true
  MOD="$(find "$OUT/swiftui-derived" -name "$fw.swiftmodule" -type d | head -1)"
  [ -n "$MOD" ] && cp -R "$MOD" "$OUT/swiftui/modules/" || { echo "FAIL: $fw.swiftmodule not found"; exit 1; }
  echo "== $fw"
  ls -lh "$OUT/swiftui/$fw"
  otool -L "$OUT/swiftui/$fw"
  echo "$fw s7SwiftUI exports: $(nm -gU "$OUT/swiftui/$fw" | grep -c 's7SwiftUI' || true)"
  echo "$fw s11SwiftUICore exports: $(nm -gU "$OUT/swiftui/$fw" | grep -c 's11SwiftUICore' || true)"
  echo "$fw s11OpenSwiftUI exports (must be 0): $(nm -gU "$OUT/swiftui/$fw" | grep -c 's11OpenSwiftUI' || true)"
  # Button gate: OpenSwiftUI 0.20.0 shipped Button as an Empty stub
  # with gesture hosting unwired; that image rendered the fixture
  # rows/Count with no Increment button and no recognizers
  # (v0.177.0/v0.178.0). Fail the build if Button/gesture hosting
  # is absent again.
  echo "$fw ButtonGesture strings: $(strings "$OUT/swiftui/$fw" | grep -c 'ButtonGesture' || true)"
  echo "$fw UIKitGestureRecognizer strings: $(strings "$OUT/swiftui/$fw" | grep -c 'UIKitGestureRecognizer' || true)"
  [ "$(strings "$OUT/swiftui/$fw" | grep -c 'ButtonGesture' || true)" -gt 0 ] || { echo "FAIL: ButtonGesture missing from $fw (Button stub build)"; exit 1; }
  [ "$(strings "$OUT/swiftui/$fw" | grep -c 'UIKitGestureRecognizer' || true)" -gt 0 ] || { echo "FAIL: UIKitGestureRecognizer missing from $fw (gesture hosting unwired)"; exit 1; }
  for gdtag in GD00 GD10 GD20 GD30 GD50 GD60 GD66 GD70 GD73S GD74X GD75I GD76I GD77F GD78 GD90S GD91D GD92B GD93E; do
    echo "$fw $gdtag strings: $(strings "$OUT/swiftui/$fw" | grep -c "$gdtag" || true)"
    [ "$(strings "$OUT/swiftui/$fw" | grep -c "$gdtag" || true)" -gt 0 ] || { echo "FAIL: $gdtag missing from $fw (GD patch not linked)"; exit 1; }
  done
done

# Compile-time modules for fixture/client builds: SwiftUI's public
# interface references the shim/graph modules, so ship every built
# .swiftmodule alongside (not part of the guest image).
find "$OUT/swiftui-derived" -name "*.swiftmodule" -type d \
  -not -path "*dSYM*" | while read -r mod; do
  base="$(basename "$mod")"
  [ -d "$OUT/swiftui/modules/$base" ] || cp -R "$mod" "$OUT/swiftui/modules/"
done
ls "$OUT/swiftui/modules"

# Dynamic shim frameworks SwiftUI/SwiftUICore load at runtime
# (OpenRenderBoxShims, OpenCoreGraphicsShims). Ship them as guest
# frameworks and point the SwiftUI dylibs at their image paths.
for shimdir in "$PROD/PackageFrameworks"/OpenRenderBoxShims.framework \
               "$PROD/PackageFrameworks"/OpenCoreGraphicsShims*.framework; do
  [ -d "$shimdir" ] || continue
  name="$(basename "$shimdir" .framework)"
  cp "$shimdir/$name" "$OUT/swiftui/$name"
  install_name_tool -id "/System/Library/Frameworks/$name.framework/$name" "$OUT/swiftui/$name"
  strip -x "$OUT/swiftui/$name" || true
  for fw in SwiftUI; do
    install_name_tool -change "@rpath/$name.framework/$name" \
      "/System/Library/Frameworks/$name.framework/$name" "$OUT/swiftui/$fw" || true
  done
  echo "shim $name bytes: $(stat -f%z "$OUT/swiftui/$name")"
  otool -L "$OUT/swiftui/$name"
done

# Licenses for OpenSwiftUI + every resolved dependency checkout.
cp "$SRC/OpenSwiftUI/LICENSE" "$OUT/swiftui/licenses/OpenSwiftUI.txt"
CHECKOUTS="$OUT/swiftui-derived/SourcePackages/checkouts"
[ -d "$CHECKOUTS" ] || CHECKOUTS="$SRC/OpenSwiftUI/.build/checkouts"
for co in "$CHECKOUTS"/*/; do
  [ -d "$co" ] || continue
  name="$(basename "$co")"
  for f in "$co"LICENSE* "$co"COPYING* "$co"License*; do
    if [ -f "$f" ]; then
      cp "$f" "$OUT/swiftui/licenses/$name.txt"
      break
    fi
  done
done
ls "$OUT/swiftui/licenses"

{
  echo "OpenSwiftUI guest build $(date -u +%FT%TZ)"
  echo "pin: $PIN_TAG $PIN_SHA"
  echo "graph backend: Compute; private frameworks: none; renderer: OpenRenderBox shims"
  echo "modules: SwiftUI + SwiftUICore (renamed; Core ABI name SwiftUI)"
  for fw in SwiftUI; do
    echo "$fw bytes: $(stat -f%z "$OUT/swiftui/$fw")"
    echo "$fw sha256: $(shasum -a 256 "$OUT/swiftui/$fw" | cut -d' ' -f1)"
  done
} > "$REPORT"
cat "$REPORT"
