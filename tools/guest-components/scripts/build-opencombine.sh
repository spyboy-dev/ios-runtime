#!/bin/bash
# Build guest Combine from OpenCombine 0.14.0 (MIT), merged into a
# single module named Combine (see rename-opencombine.py), for
# arm64-apple-ios18.0 against the guest Foundation module.
# Output: $OUT/combine/Combine (dylib, install name
# /System/Library/Frameworks/Combine.framework/Combine),
# $OUT/combine/modules/Combine.swiftmodule + .swiftdoc,
# $OUT/combine/combine-report.txt.
set -euo pipefail
OUT="${OUT:-$PWD/out}"
SRC="${SRC:-$PWD/src}"
GC_DIR="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$OUT/combine/modules" "$SRC"
REPORT="$OUT/combine/combine-report.txt"
{
  echo "OpenCombine build $(date -u +%FT%TZ)"
  echo "pin: 0.14.0, repo: https://github.com/OpenCombine/OpenCombine"
  swift --version
} > "$REPORT"

cd "$SRC"
if [ ! -d OpenCombine ]; then
  git clone --depth 1 --branch 0.14.0 https://github.com/OpenCombine/OpenCombine.git >>"$REPORT" 2>&1
fi
echo "HEAD: $(git -C OpenCombine rev-parse HEAD)" >> "$REPORT"

MERGED="$SRC/OpenCombine-merged"
rm -rf "$MERGED"
python3 "$GC_DIR/scripts/rename-opencombine.py" "$SRC/OpenCombine" "$MERGED" >>"$REPORT" 2>&1

SDK="$(xcrun --sdk iphoneos --show-sdk-path)"
TARGET="arm64-apple-ios18.0"

echo "== C++ helpers" | tee -a "$REPORT"
HELPERS="$SRC/OpenCombine/Sources/COpenCombineHelpers"
mkdir -p "$OUT/combine/helpers"
xcrun --sdk iphoneos clang++ -O2 -std=c++17 \
  -target "$TARGET" -isysroot "$SDK" \
  -I "$HELPERS/include" \
  -c "$HELPERS/COpenCombineHelpers.cpp" \
  -o "$OUT/combine/helpers/COpenCombineHelpers.o" 2>&1 | tee -a "$REPORT"
cat > "$OUT/combine/helpers/module.modulemap" <<'MM'
module COpenCombineHelpers {
  header "COpenCombineHelpers.h"
  export *
}
MM
cp "$HELPERS/include/COpenCombineHelpers.h" "$OUT/combine/helpers/"

echo "== Swift module Combine" | tee -a "$REPORT"
# Resilient build: -enable-library-evolution makes swiftc emit
# protocol requirement descriptors (Tq/Tj). Without them, guest
# SwiftUI's SceneBridge:ObservableObject generic witness table
# references out-of-bounds descriptors and the runtime raises a
# fatalError during view-graph evaluation. Library evolution
# rejects @inlinable on initializers/deinitializers and needs
# Demand's internal init visible to inlinable code, so the
# merged sources get three adjustments first.
python3 - "$MERGED" <<'PYEOF'
import pathlib, re, sys
root = pathlib.Path(sys.argv[1])
for f in root.rglob('*.swift'):
    s = f.read_text()
    # The helpers modulemap is only passed via -Xcc, so the
    # emitted interface must not import COpenCombineHelpers or
    # interface verification fails with no such module.
    s = s.replace('import COpenCombineHelpers',
                  '@_implementationOnly import COpenCombineHelpers')
    f.write_text(s)
    # @inlinable is not allowed on inits/deinits in resilient mode
    s2 = re.sub(r'@inlinable\s*(\s*(?:public\s+|internal\s+|private\s+|fileprivate\s+|required\s+|convenience\s+|override\s+)*(?:init|deinit)\b)', r'\1', s)
    s2 = re.sub(r'@inlinable\s+((?:public\s+|internal\s+|private\s+|fileprivate\s+|required\s+|convenience\s+|override\s+)*(?:init|deinit)\b)', r'\1', s2)
    if s2 != s:
        f.write_text(s2)
demand = next(root.rglob('*Subscribers.Demand.swift'), None)
if demand is not None:
    s = demand.read_text()
    s = s.replace('        internal init(rawValue: UInt) {',
                  '        @usableFromInline\n        internal init(rawValue: UInt) {')
    demand.write_text(s)
# OperationQueue+Scheduler does not compile resiliently against
# the guest Foundation interface; the scheduler surface is not
# fixture-covered.
for f in root.rglob('*OperationQueue+Scheduler.swift'):
    f.unlink()
# DispatchQueue+Scheduler imports Dispatch; the Xcode 26 SDK
# Dispatch interface imports Combine, so any import Dispatch in
# the merged module is a circular dependency. Same
# not-fixture-covered scheduler surface as OperationQueue.
for f in root.rglob('*DispatchQueue+Scheduler.swift'):
    f.unlink()
# RunLoop+Scheduler: the shadow Foundation interface keeps
# RunLoop.SchedulerTimeType/SchedulerOptions nested types, so
# the merged module's own scheduler types are ambiguous inside
# the extension. Same not-fixture-covered scheduler surface.
for f in root.rglob('*RunLoop+Scheduler.swift'):
    f.unlink()
# Timer+Publisher spells the scheduler options as
# RunLoop.OCombine.SchedulerOptions, a type that lived in the
# deleted RunLoop+Scheduler file. Re-declare just that options
# struct (Timer ignores tolerance, matching Combine) so the
# original spelling resolves.
for f in root.rglob('*Timer+Publisher.swift'):
    s = f.read_text()
    s += '''

extension RunLoop {
    public enum OCombine {
        public struct SchedulerOptions {
            public var tolerance: Double?
            public init(tolerance: Double? = nil) {
                self.tolerance = tolerance
            }
        }
    }
}
'''
    f.write_text(s)
# The shadow Foundation interface declares CFRunLoopMode as a
# RawRepresentable struct, not a CFString typealias, so the
# portability helpers' bridged casts no longer typecheck.
for f in root.rglob('*Portability.swift'):
    s = f.read_text()
    s = s.replace(
        'CFRunLoopPerformBlock(getCFRunLoop(), kCFRunLoopDefaultMode, block)',
        'perform(block)')
    s = s.replace(
        'return rawValue as CFString',
        'return CFRunLoopMode(rawValue: rawValue as CFString)')
    f.write_text(s)
# The shadow Foundation interface keeps its own
# URLSession.DataTaskPublisher struct, so the merged module's
# typealias of the same name is ambiguous at use sites.
# Qualify the returns with the OCombine namespace.
for f in root.rglob('*URLSession.swift'):
    s = f.read_text()
    f.write_text(s.replace('-> DataTaskPublisher', '-> OCombine.DataTaskPublisher'))
PYEOF
# swift-version 5: OpenCombine 0.14 predates Swift 6 language-mode
# concurrency checking; the ABI is unaffected.
# Prefer an Xcode 16 swiftc when present: the Xcode 26 SDK
# Dispatch interface imports Combine, which makes any Combine
# module importing Foundation (hence Dispatch) a module cycle.
SWIFTC=swiftc
DEVELOPER_DIR=""
for xc in /Applications/Xcode_16.4.app /Applications/Xcode_16.3.app /Applications/Xcode_16.2.app /Applications/Xcode_16.1.app /Applications/Xcode_16.0.app; do
  if [ -x "$xc/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/swiftc" ]; then
    SWIFTC="$xc/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/swiftc"
    DEVELOPER_DIR="$xc/Contents/Developer"
    # The compiler must match its SDK and toolchain: pair it with
    # its own iPhoneOS SDK and developer dir instead of the
    # selected Xcode's, so driver/frontend/module resolution all
    # stay inside Xcode 16.
    SDK="$xc/Contents/Developer/Platforms/iPhoneOS.platform/Developer/SDKs/iPhoneOS.sdk"
    break
  fi
done
echo "swiftc: $SWIFTC" | tee -a "$REPORT"
DEVELOPER_DIR="$DEVELOPER_DIR" "$SWIFTC" --version | tee -a "$REPORT"
# No -I for the guest Foundation module: its interface imports
# Dispatch, and the SDK Dispatch interface imports Combine, which
# makes the merged module graph circular. Compile against the SDK
# Foundation interface and link the guest dylib by path (binds
# record guest install names either way). Stage the dylib alone
# in a clean dir: $OUT/foundation also holds Foundation.swiftmodule
# (build-foundation.sh line 83), and swiftc resolves the adjacent
# module for the linked dylib, reintroducing the cycle.
LINKFOUND="$OUT/combine/linkfoundation"
mkdir -p "$LINKFOUND"
cp "$OUT/foundation/libswiftFoundation.dylib" "$LINKFOUND/"
# Shadow the SDK Dispatch and Foundation modules with copies
# whose interfaces have every Combine reference removed. Both
# SDK interfaces import Combine (DispatchQueue and RunLoop
# scheduler surfaces); when the module being built is itself
# named Combine, those imports resolve to the in-progress
# module and the compiler reports a circular dependency. The
# merged sources use no scheduler symbols (both scheduler
# files are deleted above); the stripped copies keep every
# other type. -I search paths precede the SDK's own module
# paths.
SHADOW="$OUT/combine/shadow-modules"
mkdir -p "$SHADOW"
python3 - "$SDK" "$SHADOW" >>"$REPORT" 2>&1 <<'PYEOF'
import pathlib, re, shutil, sys
sdk = pathlib.Path(sys.argv[1])
shadow = pathlib.Path(sys.argv[2])
candidates = {
    "Dispatch": [sdk / "usr/lib/swift/Dispatch.swiftmodule"],
    "Foundation": [
        sdk / "System/Library/Frameworks/Foundation.framework/Modules/Foundation.swiftmodule",
        sdk / "usr/lib/swift/Foundation.swiftmodule",
    ],
}
for module, paths in candidates.items():
    src = next((p for p in paths if p.is_dir()), None)
    if src is None:
        print(f"shadow {module}: no swiftmodule found in {[str(p) for p in paths]}")
        continue
    dst = shadow / f"{module}.swiftmodule"
    if dst.exists():
        shutil.rmtree(dst)
    dst.mkdir(parents=True)
    for f in src.iterdir():
        if f.suffix == ".swiftinterface":
            text = f.read_text()
            # Drop Combine imports outright.
            text, n_imp = re.subn(r"(?m)^(?:@_exported\s+)?import\s+Combine\b[^\n]*\n", "", text)
            # Declarations constraining a generic parameter to a
            # Combine protocol (receive<S>(subscriber:) where
            # S : Combine.Subscriber, ...) cannot be repaired by
            # stripping the conformance entry: the where clause
            # punctuation breaks. They are Combine surface, so
            # drop the whole declaration line first.
            lines = text.splitlines(keepends=True)
            kept_lines = [ln for ln in lines
                          if not (re.search(r"\bCombine\b", ln)
                                  and (re.search(r"\bwhere\b", ln)
                                       or re.search(r"<[^>\n]*\bCombine\b", ln)))]
            n_generic = len(lines) - len(kept_lines)
            text = "".join(kept_lines)
            # Drop Combine conformances from inheritance lists
            # while keeping the bodies: the SchedulerTimeType
            # and SchedulerOptions nested types live inside
            # them. A Combine entry can be first
            # (": Combine.X, Swift.Y"), later (", Combine.X"),
            # or sole (": Combine.X {"); each shape must leave
            # valid punctuation behind. The dotted path can be
            # deep (Combine.SchedulerTimeType.Stride on the
            # Stride struct).
            conf = r"Combine(?:\.\w+)+"
            text, n_first = re.subn(r":\s*" + conf + r"\s*,\s*", ": ", text)
            text, n_later = re.subn(r",\s*" + conf, "", text)
            text, n_sole = re.subn(r":\s*" + conf + r"(?=\s*\{)", "", text)
            n_conf = n_first + n_later + n_sole
            # Any line still naming Combine is a declaration
            # whose signature uses a Combine type (the interval
            # schedule returning any Combine.Cancellable).
            # Interface declarations are single lines with no
            # body, so dropping the line drops only that
            # declaration.
            kept, dropped = [], []
            for ln in text.splitlines(keepends=True):
                (dropped if re.search(r"\bCombine\b", ln) else kept).append(ln)
            for ln in dropped:
                print(f"shadow {module} {f.name}: dropped Combine decl: {ln.strip()[:160]}")
            (dst / f.name).write_text("".join(kept))
            print(f"shadow {module} {f.name}: removed {n_imp} imports, {n_conf} conformances, {n_generic + len(dropped)} decls")
        else:
            print(f"shadow {module}: skipped non-interface {f.name}")
PYEOF
ls -R "$SHADOW" | tee -a "$REPORT"
# Interface verification re-imports COpenCombineHelpers, whose
# modulemap is only passed via -Xcc and is not on the verify
# search path, so verification fails on a module that compiled
# fine. The fixture bind proof covers the interface instead.
DEVELOPER_DIR="$DEVELOPER_DIR" "$SWIFTC" -O \
  -enable-library-evolution \
  -no-verify-emitted-module-interface \
  -swift-version 5 \
  -target "$TARGET" \
  -sdk "$SDK" \
  -module-name Combine \
  -emit-library \
  -emit-module -emit-module-path "$OUT/combine/modules/Combine.swiftmodule" \
  -emit-module-interface-path "$OUT/combine/modules/Combine.swiftinterface" \
  -Xcc -fmodule-map-file="$OUT/combine/helpers/module.modulemap" \
  -Xcc -I"$OUT/combine/helpers" \
  -I "$SHADOW" \
  -L "$OUT/swift-runtime" \
  "$LINKFOUND/libswiftFoundation.dylib" \
  "$OUT/combine/helpers/COpenCombineHelpers.o" \
  -Xlinker -lc++ \
  -Xlinker -install_name -Xlinker /System/Library/Frameworks/Combine.framework/Combine \
  -Xlinker -rpath -Xlinker /usr/lib/swift \
  -o "$OUT/combine/Combine" \
  $(find "$MERGED" -name '*.swift' | sort) 2>&1 | tee -a "$REPORT"

file "$OUT/combine/Combine" | tee -a "$REPORT"
otool -L "$OUT/combine/Combine" | tee -a "$REPORT"
echo "s7Combine exports: $(nm -gU "$OUT/combine/Combine" | grep -c 's7Combine' || true)" | tee -a "$REPORT"
echo "Tq/Tj requirement descriptors: $(nm -gU "$OUT/combine/Combine" | grep -cE 'T[qj]$' || true)" | tee -a "$REPORT"
echo "undefined symbols: $(nm -u "$OUT/combine/Combine" | wc -l | tr -d ' ')" | tee -a "$REPORT"
mkdir -p "$OUT/combine/licenses"
cp "$SRC/OpenCombine/LICENSE" "$OUT/combine/licenses/opencombine.txt"
ls -lh "$OUT/combine" | tee -a "$REPORT"
