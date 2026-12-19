# Perry study (2026-12-19)

Reference: MillerTechnologyPeru/Perry, MIT, head `abcf1c5` at study
time. Studied read-only as feature reference; no Perry code copied
into this repo. The import report shape below is Perry's idea,
reimplemented against this runtime's launch report.

## What Perry is

Perry loads prebuilt Mach-O binaries into a Linux process and binds
their imports to Linux ELF shared libraries ("providers") that
implement Apple frameworks behind the Darwin ABI. No CPU emulation,
no Darwin kernel layer. Providers are named by convention
(`UIKit.framework/UIKit` maps to `libPerryUIKit.so`) and export ELF
symbols under the exact Mach-O names, so binding is a `dlsym` by
name and only symbols the provider itself defines count. Targets
include arm64 iOS/macOS on arm64 Linux and Android, plus 32-bit and
PowerPC loaders. arm64e and FairPlay-encrypted binaries are
rejected.

That route differs from this runtime (Rust HLE host plus guest
Mach-O dylibs in one guest image), so the provider libraries
themselves do not transfer. Five mechanisms do.

## Transferable mechanisms

- Import report: `perry --report` loads and binds without running,
  then prints dependencies, unresolved and weak-missing imports by
  library, and the Objective-C classes, protocols and selectors the
  program refers to, one tab-separated fact per line;
  `--report=json` prints the same as one JSON object. Perry calls
  it the API to-do list for an app. Adopted in this slice in
  launcher form: `nativeImportReport()` returns the same shape of
  report for the last load (bundle, dependency images by origin,
  import counts, unresolved imports grouped by symbol kind,
  bulk-trap imports, placeholder ObjC classes, unknown selectors),
  and Share logs carries it verbatim. Two gaps against Perry: the
  bind report here does not yet carry the dependency library each
  unresolved import came from, so grouping is by symbol kind
  (objc-class / swift / c) instead of by library; and there is no
  bind-without-running mode, the report describes the last real
  launch.
- Provider symbol binding: a provider only binds symbols it itself
  defines, under exact Mach-O names, so a Darwin name never binds
  to an unrelated host symbol by accident. The guest export graph
  here already binds shipped and system images by name; the
  transferable check is an audit that host HLE stub tables never
  shadow a guest definition of the same symbol. Not yet adopted.
- Container directories: each app gets
  `~/.perry/Containers/<bundle id>`, with Documents, Library,
  Caches, Preferences and tmp individually relocatable by
  environment variable. Per-app sandbox dirs exist here; relocatable
  subdirectories are the transferable subset for save-data ports.
  Not yet adopted.
- Settings table: every `PERRY_*` variable lives in one table
  (`perry_settings.def`) with kind, group and help text;
  `--settings` lists them all by group, and a test fails when code
  reads a variable missing from the table. The equivalent here is
  one table for `IOS_RUNTIME_*` variables plus a source-scan test.
  Not yet adopted.
- Fixture byte compare: Mach-O fixture apps built on a Mac against
  the real SDK record their output with Apple's frameworks, and
  Perry's output must match byte for byte; missing fixtures fail CI
  instead of skipping when `PERRY_REQUIRE_FIXTURES=1`. The app gate
  here asserts behavior per fixture; byte-exact recorded output and
  fail-instead-of-skip for missing guest images are the
  transferable parts. Not yet adopted.

## Not adopted

- ELF providers behind the Darwin ABI: this runtime executes guest
  Mach-O dylibs and host HLE routing; a second provider ABI would
  split the framework surface.
- arm64e rejection: arm64e ISA rewriting already ships here.
- 32-bit and PowerPC loaders: out of scope (arm64, iOS 15-18).
