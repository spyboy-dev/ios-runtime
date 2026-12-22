#!/bin/bash
# Assemble guest-image/ layout + manifest.json from built components.
set -euo pipefail
OUT="${OUT:-$PWD/out}"
IMG="$OUT/guest-image"
rm -rf "$IMG"
mkdir -p "$IMG/usr/lib/swift" "$IMG/usr/lib" "$IMG/usr/share/icu" \
  "$IMG/System/Library/Frameworks/SwiftUI.framework" \
  "$IMG/System/Library/Frameworks/SwiftUICore.framework" \
  "$IMG/System/Library/Frameworks/Combine.framework"

cp "$OUT/swift-runtime"/*.dylib "$IMG/usr/lib/swift/" 2>/dev/null || true
# Runtime dylibs may be fat (arm64 + arm64e); the guest runtime is
# arm64-only, so thin them to the arm64 slice.
for f in "$IMG/usr/lib/swift"/*.dylib; do
  if lipo -info "$f" 2>/dev/null | grep -q "fat file"; then
    lipo -thin arm64 "$f" -output "$f.thin" && mv "$f.thin" "$f"
  fi
done
cp "$OUT/swift-runtime/PROVENANCE.txt" "$IMG/usr/lib/swift/" 2>/dev/null || true
cp "$OUT/foundation/libswiftFoundation.dylib" "$IMG/usr/lib/swift/"
for lib in libz.1.dylib libsqlite3.dylib libiconv.2.dylib libxml2.2.dylib \
           libicucore.A.dylib libicuuc.76.dylib libicui18n.76.dylib libicudata.76.dylib; do
  [ -f "$OUT/c-libs/$lib" ] && cp "$OUT/c-libs/$lib" "$IMG/usr/lib/"
done
[ -f "$OUT/c-libs/icu-data/icudt76l.dat" ] && cp "$OUT/c-libs/icu-data/icudt76l.dat" "$IMG/usr/share/icu/"
for fw in SwiftUI; do
  if [ ! -f "$OUT/swiftui/$fw" ]; then
    echo "assemble-image: missing required guest component: $OUT/swiftui/$fw" >&2
    exit 1
  fi
  cp "$OUT/swiftui/$fw" "$IMG/System/Library/Frameworks/$fw.framework/$fw"
done
if [ ! -f "$OUT/combine/Combine" ]; then
  echo "assemble-image: missing required guest component: $OUT/combine/Combine" >&2
  exit 1
fi
cp "$OUT/combine/Combine" "$IMG/System/Library/Frameworks/Combine.framework/Combine"
for shim in "$OUT/swiftui"/OpenRenderBoxShims "$OUT/swiftui"/OpenCoreGraphicsShims*; do
  [ -f "$shim" ] || continue
  name="$(basename "$shim")"
  mkdir -p "$IMG/System/Library/Frameworks/$name.framework"
  cp "$shim" "$IMG/System/Library/Frameworks/$name.framework/$name"
done

# Licenses
mkdir -p "$IMG/usr/share/licenses"
[ -f "$SRC/swift-foundation/LICENSE.md" ] && cp "$SRC/swift-foundation/LICENSE.md" "$IMG/usr/share/licenses/swift-foundation.txt" || true
for co in swift-foundation-icu swift-collections swift-syntax; do
  d="$PWD/foundation-shim/.build/checkouts/$co"
  [ -d "$d" ] || continue
  for f in "$d"/LICENSE*; do
    [ -f "$f" ] && cp "$f" "$IMG/usr/share/licenses/$co.txt" && break
  done
done
[ -d "$OUT/swiftui/licenses" ] && cp "$OUT/swiftui/licenses"/*.txt "$IMG/usr/share/licenses/" 2>/dev/null || true
[ -d "$OUT/combine/licenses" ] && cp "$OUT/combine/licenses"/*.txt "$IMG/usr/share/licenses/" 2>/dev/null || true

# Completeness gate: the copies above are optional for the
# Swift runtime, C libraries and ICU data, so a partial
# upstream build used to assemble a silently incomplete
# image (the bind proofs cannot see a missing icudt76l.dat
# or a runtime dylib no fixture links). Fail assembly
# unless every file the SwiftUI/Combine fixtures and the
# guest SwiftUI/Foundation dylibs import from this image,
# plus the ICU data Foundation reads at runtime, is in it.
missing=0
for rel in \
  System/Library/Frameworks/SwiftUI.framework/SwiftUI \
  System/Library/Frameworks/Combine.framework/Combine \
  System/Library/Frameworks/OpenRenderBoxShims.framework/OpenRenderBoxShims \
  usr/lib/swift/PROVENANCE.txt \
  usr/lib/swift/libswiftCore.dylib \
  usr/lib/swift/libswift_Concurrency.dylib \
  usr/lib/swift/libswift_StringProcessing.dylib \
  usr/lib/swift/libswift_RegexParser.dylib \
  usr/lib/swift/libswiftDispatch.dylib \
  usr/lib/swift/libswiftDarwin.dylib \
  usr/lib/swift/libswiftObjectiveC.dylib \
  usr/lib/swift/libswiftos.dylib \
  usr/lib/swift/libswiftosStub.dylib \
  usr/lib/swift/libswiftQuartzCore.dylib \
  usr/lib/swift/libswiftQuartzCoreStub.dylib \
  usr/lib/swift/libswiftCoreFoundation.dylib \
  usr/lib/swift/libswiftCoreGraphics.dylib \
  usr/lib/swift/libswiftFoundation.dylib \
  usr/lib/swift/libswiftUIKit.dylib \
  usr/lib/swift/libswiftMetal.dylib \
  usr/lib/swift/libswiftCoreImage.dylib \
  usr/lib/swift/libswiftXPC.dylib \
  usr/lib/swift/libswift_Builtin_float.dylib \
  usr/lib/swift/libswiftObservation.dylib \
  usr/lib/swift/libswiftSynchronization.dylib \
  usr/lib/swift/libswiftRegexBuilder.dylib \
  usr/lib/swift/libswiftsimd.dylib \
  usr/lib/libz.1.dylib \
  usr/lib/libsqlite3.dylib \
  usr/lib/libiconv.2.dylib \
  usr/lib/libxml2.2.dylib \
  usr/lib/libicucore.A.dylib \
  usr/lib/libicuuc.76.dylib \
  usr/lib/libicui18n.76.dylib \
  usr/lib/libicudata.76.dylib \
  usr/share/icu/icudt76l.dat; do
  if [ ! -s "$IMG/$rel" ]; then
    echo "assemble-image: required file missing from guest image: $rel" >&2
    missing=$((missing + 1))
  fi
done
# The CoreGraphics shim framework name carries a package
# hash suffix the SwiftUI fixture links by exact install
# name, so at least one such framework must be present.
if ! compgen -G "$IMG/System/Library/Frameworks/OpenCoreGraphicsShims*.framework/OpenCoreGraphicsShims*" > /dev/null; then
  echo "assemble-image: required file missing from guest image: OpenCoreGraphicsShims framework" >&2
  missing=$((missing + 1))
fi
if [ "$missing" -ne 0 ]; then
  echo "assemble-image: guest image incomplete, $missing required file(s) missing" >&2
  exit 1
fi

# Manifest with sha256
python3 - "$IMG" "$OUT/manifest.json" <<'PY'
import hashlib, json, os, sys
img, out = sys.argv[1], sys.argv[2]
entries = []
for root, _, files in os.walk(img):
    for f in sorted(files):
        p = os.path.join(root, f)
        rel = os.path.relpath(p, img)
        h = hashlib.sha256(open(p, 'rb').read()).hexdigest()
        entries.append({"path": "/" + rel, "bytes": os.path.getsize(p), "sha256": h})
manifest = {"target": "arm64-apple-ios (C libraries 16.5, Foundation 18.0)", "files": entries,
            "required_guest_deps_not_in_image": [
                "/usr/lib/libSystem.B.dylib (host Darwin bridge)",
                "/usr/lib/libobjc.A.dylib (guest ObjC runtime, P1)",
                "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation (P1/P3)",
                "/System/Library/Frameworks/Foundation.framework/Foundation (ObjC classes, P1)",
                "/System/Library/Frameworks/UIKit.framework/UIKit (P1 guest UIKit)",
                "/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics (P1/P3)",
                "/System/Library/Frameworks/QuartzCore.framework/QuartzCore (P1/P3)",
                "/System/Library/Frameworks/Accessibility.framework/Accessibility (P3 stub)",
                "/System/Library/Frameworks/CoreTransferable.framework/CoreTransferable (P3 stub)",
                "/System/Library/Frameworks/Network.framework/Network (P3 stub)",
                "/usr/lib/libMobileGestalt.dylib (host bridge stub)"]}
json.dump(manifest, open(out, 'w'), indent=2)
print(f"manifest: {len(entries)} files")
for e in entries: print(e["bytes"], e["path"])
PY
cp "$OUT/manifest.json" "$IMG/manifest.json"
du -sh "$IMG"
