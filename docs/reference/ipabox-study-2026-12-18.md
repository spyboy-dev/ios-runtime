# IpaBox study (2026-12-18)

Reference: wkbin/IpaBox v0.16.0, GPL-3.0-or-later, built on
tiann/iDroid. Studied as feature reference only; no code copied
into this repo.

## Route not adopted

IpaBox is an app-centric container on the iDroid route: online
runtime download or local IPSW setup, about 50 GB free storage
(about 39 GB with a local IPSW), 8 GB RAM recommended, decrypted
IPAs only, phantom process limit disabled on Android 12+. That
is the full-IPSW container route already closed for this project:
ios-runtime stays a Rust HLE runtime with guest dylibs in one
guest image, no firmware download, no IPSW.

## Transferable launcher features

- Home-screen shortcuts: pinned shortcuts per app plus dynamic
  shortcuts, a translucent trampoline activity, disable on
  uninstall. Adopted in this slice, adapted to the single
  MainActivity: the shortcut intent carries the bundle id and
  resolves against the app library at tap time.
- Per-app settings: display zoom, refresh rate cap, orientation,
  floating bar, fast switching, pin/search, sandbox inspect and
  clear, clean IPA export. Not yet adopted; per-app orientation
  and refresh cap are the useful subset for this launcher.
- File sharing: container file manager, DocumentsProvider,
  optional shared folder. Not yet adopted; a DocumentsProvider
  over each app sandbox is the transferable shape.
- GPU selection: Auto / Turnip / System driver choice, Turnip
  modes, Container Lite and Safe modes, launch and crash
  diagnostics. Partially present here already (GPU check card,
  safe mode, crash log share); driver selection is not.
- Developer debug bridge: local web console on 127.0.0.1:8765
  plus a CLI for install and log streaming. Not adopted; the
  crash log share covers the diagnostics half.
- Install routes: share-sheet IPA import and itms-services OTA.
  Share-sheet import already exists here; OTA does not.
