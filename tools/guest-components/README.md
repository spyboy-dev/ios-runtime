# Guest components (P2)

Open-source guest components for the iOS Runtime guest image, built for
`arm64-apple-ios` (C libraries at 16.5, Foundation at 18.0, its upstream
minimum). Part of the silike-logic adoption
(`docs/reference/silike-logic.md`): frameworks as guest Mach-O dylibs,
open-source reuse, app-driven gates.

## Route

GitHub Actions macOS workflow (`.github/workflows/build-guest-components.yml`,
`macos-26`, Xcode 26 / Swift 6.2). The local VM is x86_64 Linux with no
Swift toolchain and no Mach-O linker, so guest Swift components cannot be
built locally; the macOS runner is the build route. Binaries ship as CI
artifacts, never committed. Sources, scripts, pins and manifests live here.

## What builds

| Component | Pin | License | Product |
|---|---|---|---|
| swift-corelibs-foundation | swift-6.2-RELEASE `edfa17d` | Apache-2.0 | not built (non-Darwin only; see below) |
| swift-foundation | swift-6.2-RELEASE `a1c611f` | Apache-2.0 | `libswiftFoundation.dylib` (module `Foundation`) |
| Swift runtime libraries | swift.org Swift 6.2.3 toolchain pkg | Apache-2.0 | `libswiftCore`, `libswift_Concurrency`, overlays, … |
| ICU | 76.1 | ICU License | `libicucore.A.dylib`, `icudt76l.dat` |
| libxml2 | 2.13.5 | MIT | `libxml2.2.dylib` |
| libiconv | 1.17 | LGPL-2.1+ | `libiconv.2.dylib` |
| sqlite | 3.47.2 | Public Domain | `libsqlite3.dylib` |
| zlib | 1.3.1 | zlib | `libz.1.dylib` |
| OpenSwiftUI | 0.26.0 (Button complete, gesture hosting wired) | MIT | `SwiftUI.framework` (Core linked in; modules renamed) |

Full pins: `pins.json`.

Swift runtime libraries are collected from the swift.org Swift 6.2.3
toolchain package's iphoneos runtime dir. Xcode 26's own toolchain ships
only back-deployment (5.0/5.5) runtime dylibs, whose libswiftCore lacks
current symbols such as `swift_getTypeByMangledNameInContext2`; the
collect script gates on that symbol so a wrong-vintage runtime fails
the build. These are the Swift project's own builds of the upstream
`swiftlang/swift` source and are redistributable as Swift runtime
libraries (the same mechanism apps use to embed the runtime). Building
the stdlib from source with `swift/utils/build-script` for
`iphoneos-arm64` is follow-up work; the provenance file in the image
records the exact toolchain used. Fat runtime dylibs are thinned to
arm64 at image assembly. 39 of 68 listed runtime libraries are present;
the missing 29 are thin overlays (WebKit, StoreKit, UniformTypeIdentifiers,
errno/math/stdio shims, …) that neither toolchain ships as iphoneos
dylibs; they are P1/P3 surface alongside libSystem and libobjc.

Foundation is built from source: swift-foundation's FoundationEssentials
and FoundationInternationalization sources compiled together as one
module named `Foundation` (see `foundation-shim/`), the way the Darwin
toolchain builds libswiftFoundation. A re-export shim does not work:
Essentials types carry no `@_originallyDefinedIn`, so a separate-module
build mangles symbols as `$s20FoundationEssentials…`, which guest apps
never reference (verified: the shim build exported zero
`$s10Foundation` symbols). The amalgamated module mangles them as
`$s10Foundation…`, matching Xcode-compiled guest apps. Guest Foundation
ships at minos 18.0 (upstream minimum); the guest loader must accept
minos-18 dylibs for apps with lower minimums. swift-corelibs-foundation
is not used: its Package.swift states it only builds for non-Darwin
targets, and it pulls swift-foundation from branch main, whose manifest
fails to type-check under Swift 6.2.3.

Guest SwiftUI is built from OpenSwiftUI 0.26.0 (build approved by the
user 2026-12-06; 0.21.0+ need swift-tools 6.3). The prior attempt (run
47630473321) died at ComputeTargetDependencyGraph because the default
configuration links DarwinPrivateFrameworks targets (CoreUI, CoreSVG,
BacklightServices, RenderBox, AttributeGraph); the guest build turns
those env gates off and uses the open Compute graph backend +
OpenRenderBox shims instead. Modules are renamed
(`scripts/rename-openswiftui.py`): OpenSwiftUI → SwiftUI,
OpenSwiftUICore → SwiftUICore, with `-module-abi-name SwiftUI` on Core
(the same trick Apple's SwiftUICore uses), so exported symbols mangle
`$s7SwiftUI...` and Xcode-compiled guest apps bind. Products ship as
`SwiftUI.framework` in the guest image (the Core target links into
it statically, ABI name SwiftUI), plus the OpenRenderBox/OpenCoreGraphics
shim frameworks it loads.
The pin is OpenSwiftUI 0.26.0: it implements Button and wires the
UIKit hosting gesture system. 0.20.0 had Button as an Empty stub
with gesture hosting unwired; when the guest-pack rebuild used the
0.20.0 scripts still on main (plus a LongPressGesture backport),
the shipped image rendered the fixture rows/Count with no
Increment button and no gesture recognizers (v0.177.0/v0.178.0).
The build now fails if ButtonGesture/UIKitGestureRecognizer
strings are absent from the guest SwiftUI. 0.26.0 needs
swift-tools 6.3, so the workflow installs a swift.org 6.3.3
toolchain for the SwiftUI steps on macos-15 (macos-26 jobs
queue-cancel); the Combine steps still prefer an Xcode 16 swiftc when
present and otherwise use the selected toolchain with shadow
Dispatch/Foundation modules.
`fixture-swiftui/SwiftUIFixture.swift` is the app gate: App +
WindowGroup + VStack/ForEach rows + @State Button. `proof/verify_bind_swiftui.py` proves every
fixture/SwiftUI undefined symbol resolves in the image or is attributed
to the explicit P1/P3 external surface.

## Layout

- `scripts/` — build steps, run by the workflow in order.
- `fixture/SwiftFixture.swift` — guest Swift fixture: JSON decode/serialize,
  ISO 8601 date formatting, Decimal. Expected output `RESULT 42 2026-12-06 56`.
- `proof/verify_bind.py` — Mach-O bind proof: resolves the fixture's
  undefined symbols against the guest image, enumerates initializers.
- CI artifact `guest-components`: `guest-image.tar.gz` (image + manifest),
  `SwiftFixture.ipa`, bind proof, OpenSwiftUI report.

The APK build stages this image from the CI artifact
(`GUEST_COMPONENTS_DIR`) and packages it into
`assets/guest-components/` (Gradle `packageGuestComponents`,
160 MB raw budget, SHA-256 stamp); the launcher overlays it
onto the installed guest-system root on device. Without a
staged tree the stamp reads `absent` and the overlay is
skipped.

Guest image paths mirror the real system: `/usr/lib/swift/*.dylib`,
`/usr/lib/*.dylib`, `/usr/share/icu/icudt76l.dat`,
`/System/Library/Frameworks/SwiftUI.framework/SwiftUI` (when OpenSwiftUI
builds). `manifest.json` lists every file with sha256 and names the guest
dependencies the image still needs from P1/P3 (libSystem bridge, libobjc,
CoreFoundation, ObjC Foundation classes, UIKit, CoreGraphics, QuartzCore).

## Proof standard

1. Fixture host build runs and prints the expected result (behavior).
2. Fixture guest build links against the guest Foundation/runtime (Mach-O).
3. `verify_bind.py` resolves every Swift/Foundation symbol inside the image;
   remaining externals are exactly the P1/P3 surface.
4. End-to-end guest execution lands with P1's loader integration.
