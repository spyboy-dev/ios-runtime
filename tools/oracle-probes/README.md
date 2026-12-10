# Oracle probes

Behavior-oracle harness for registry semantics. The same
probe binary runs against real iOS Foundation (via
[ipswrun](https://github.com/KishanBagaria/ipswrun), MIT) and
against this runtime; the diff lists every registry "real"
claim that real Foundation contradicts.

Background: `docs/reference/ipswrun.md`.

## Layout

- `probes.m` — 32 Foundation cases where documented
  semantics are ambiguous (NSString/NSNumber/NSArray/
  NSDictionary edges, NSDateComponents, NSCharacterSet,
  NSURL parsing, NSNumberFormatter/NSDateFormatter). Each
  case prints one `CASE <id> <value>` line via write(2).
- `FoundationProbe.h` — our own declarations of the public
  API the probes use.
- `stub-libs/` — .tbd link stubs (real install names).
- `build-probe.sh` — builds `build/oracle-probes` and
  `tests/fixtures/oracle-probes-app.ipa`.
- `run-oracle.sh` — ipswrun (iOS 18.7.12, iPhone11,2) →
  `fixtures/expected-ios18.7.12.txt`.
- `run-ours.sh` — qemu-aarch64 probe test →
  `fixtures/ours.txt`.
- `diff-report.py` — compares the fixtures, writes
  `DIFF-REPORT.md`.
- `crates/android-bridge/tests/oracle_probe.rs` — the qemu
  gate: launches the IPA with the guest system image and
  re-prints CASE lines as `OURS|...`.

## Run

```sh
tools/oracle-probes/build-probe.sh
IPSWRUN=/path/to/ipswrun tools/oracle-probes/run-oracle.sh
tools/oracle-probes/run-ours.sh
python3 tools/oracle-probes/diff-report.py
```

## Boundaries

ipswrun and everything it fetches from Apple's IPSW are
development-time oracles only. Nothing Apple ships in this
repo: the checked-in artifacts are our probe sources and
the observed text outputs. Our implementations stay our own
code, corrected against observed behavior.

Adding a case: add it to `probes.m` (keep values space-free;
nil as `nil`, doubles scaled), rebuild, recapture both
fixtures, regenerate the report. Order fault-prone cases
last so a crash still leaves a diffable prefix.
