# Metal on Adreno: device proof plan

Status: prep only, 2026-12-22. No Adreno device proof exists yet.
Nothing in this document claims one. Coverage is unchanged:
34.4% host / 35.0% guest-adjusted, not re-audited.

## What has to be proven

One guest Metal app, imported and run on a real Adreno-class
Android device, whose shader draws execute on the GPU through
Vulkan, not on the CPU rasterizer. A screenshot of the triangle
alone does not prove this: a Vulkan failure falls back to the CPU
path with the same pixels (`execute_draw` and `execute_compute`
in `crates/android-bridge/src/guest_metal.rs`). The proof is the
screenshot plus the execution-evidence log line naming the
backend that ran.

## Current state, with evidence

- Capability surface exists. `GpuCapabilityReport::compact()` in
  `crates/metal-compat/src/vulkan.rs` emits one line:
  `device=;vulkan=;d32=;verdict=;depth=;detail=;floor=;tier=;`
  `optional=;driver=;driverid=;workarounds=;timing=;fetch=;`
  `roa=;tile=;ext=;psb=;nulldesc=;r32blend=`. The launcher
  `GpuCheck.java` parses it in a sacrificial `:gpucheck` process,
  caches it, and shows a home line plus a Settings detail line
  (device, Vulkan version, depth format, tier, missing features).
  `guest_metal::gpu_capability_string()` serves it over JNI, and
  the first Metal device creation logs it once as
  `guest-metal: gpu capability <line>`.
- Driver floor exists. `crates/metal-compat/src/driver_floor.rs`
  splits required from optional features, with full / small /
  below-floor tiers. The core floor (`shaderInt64`, `largePoints`,
  `nullDescriptor` or its dummy-descriptor fallback, workgroup
  size) gates the GPU path; `shaderOutputLayer` and
  `shaderOutputViewportIndex` gate only draws that use them. A
  core miss renders on CPU and the verdict names the missing
  features. Nothing is inferred from the device name.
- Turnip is selection logic only. The floor module can select a
  Turnip driver loaded through libadrenotools, but no Turnip,
  shim, or libadrenotools binaries are in the repo; bundling them
  is a packaging step that has not happened. On Adreno today the
  system driver is the only candidate. The known below-floor case
  in the code is Adreno 740, whose Qualcomm driver lacks
  `shaderInt64`, large point size, and the layer/viewport outputs.
- Execution path exists. Guest Metal (`GuestMetal.m`) submits
  validated command blocks to the host bridge; MSL compiles to
  SPIR-V; draws and compute dispatches run through
  `metal_compat::vulkan` (ash, `libvulkan.so` dlopen on Android)
  when a device is available, else the CPU rasterizer/interpreter.
  Presentation copies the drawable texture into the CAMetalLayer
  host mirror. So even a passing proof is GPU submission plus
  readback copy, not zero-copy scanout. State it that way.
- Fixture exists. `tests/fixtures/guest-metal-app.ipa` (source
  `tools/guest-dylib/fixture-metal/main.m`) creates a device,
  compiles MSL from source, draws a red triangle on a blue clear
  into a CAMetalLayer drawable, and the Move button rewrites the
  vertex buffer and redraws. It also exercises compute, depth,
  stencil, texture, and blit paths; labels read `Guest Metal`,
  `Metal OK` (or `No Metal device`), `Status:`, `Result:`, `PSB:`.
  `crates/android-bridge/tests/guest_metal_probe.rs` proves this
  on host/qemu with pixel checks and guest-served dispatch counts,
  and the app gate carries a hard `guest-metal` row. Host proof
  uses lavapipe or the CPU path; it is not Adreno evidence.
- This branch adds the missing evidence. Before it, `render_scene`
  and `dispatch_compute_buffers` errors were swallowed by `.ok()`
  and nothing recorded which backend executed. Now
  `guest_metal::note_execution` counts Vulkan vs CPU draws and
  compute dispatches plus Vulkan failures, logs the first
  execution per backend and kind and the first failure with its
  error, and `metal_execution_evidence()` returns
  `vulkan_draws=<n>;cpu_draws=<n>;vulkan_compute=<n>;`
  `cpu_compute=<n>;vulkan_failures=<n>`. Clear-only draws execute
  no shader and are not counted.

## Exact device steps

Target class: a real Snapdragon/Adreno phone (the test phone on
record is Snapdragon 720G, Adreno 618, Vulkan 1.1; confirm from
the capability line itself, do not assume). Use a published APK
that contains this branch. Fixture only; never the SPYTube IPA.

1. Install the APK. Launch it. Screenshot the home screen GPU
   line and the Settings GPU detail line. Record the full detail:
   device name, Vulkan version, depth format, tier, missing
   features.
2. `adb logcat -c`, then `adb logcat` to a file for the whole run.
3. Import `guest-metal-app.ipa` in the launcher and run it.
4. Screenshot the fixture: `Guest Metal`, `Metal OK`, red
   triangle on blue, `Status:` and `Result:` labels settled.
5. Tap Move. Screenshot again: the triangle has shifted right.
   This proves a second draw with rewritten vertex data, not a
   static first frame.
6. Stop logcat. Grep `guest-metal:` and crash markers
   (`FATAL EXCEPTION`, `Fatal signal`, `SIGSEGV`, `SIGABRT`).

## Pass criteria, all required

- Capability line in logcat and Settings agree: `device=` names
  the Adreno part, `vulkan=` is the device version, `driver=` is
  `system` (Turnip is not packaged), `floor=` is `pass` or
  `small:<named>`, `verdict=ready`, `depth=` is a real format.
- Execution line for the fixture run:
  `guest-metal: execution kind=draw backend=vulkan` with
  `vulkan_draws` at least 1, `cpu_draws=0`, `vulkan_failures=0`.
  Compute the same way if the fixture dispatch ran:
  `kind=compute backend=vulkan`, `cpu_compute=0`.
- Both screenshots correct, Move visibly shifts the triangle,
  no `No Metal device` label.
- No crash markers in logcat for the run.

Anything less is not GPU proof. Report the exact line that
failed instead of rounding up.

## Failure reading

- `floor=fail:<features>` with `verdict=limited`: the system
  driver is below the core floor and rendering is CPU. The named
  features are the blocker. Next slice is packaging the Turnip
  binaries the floor module already selects for, then rerunning
  this plan; until then Adreno GPU proof on that part is blocked,
  not failed silently.
- `backend=cpu` with `failure=<error>` and floor passing: the
  device enumerated and cleared the floor but submission failed.
  The error text is the next fix target; the CPU pixels in the
  screenshot must not be reported as GPU rendering.
- `vulkan_draws` above zero and `cpu_draws` above zero: mixed
  execution. Name which draw fell back from the failure line;
  proof is partial until `cpu_draws=0` for the fixture.
- `No Metal device`: device creation returned ENODEV. Check the
  capability line first; if it says ready, that mismatch is a bug
  to fix before any proof attempt.

## Tester steps (not device proof)

The emulator tester runs the same import, run, Move tap,
screenshots, and logcat grep. Its Vulkan device is a software
implementation, so a pass proves the import/run/tap/UI path and
the evidence lines fire correctly. It proves nothing about
Adreno. Label tester results as tester results.

## Blockers and limits

- No Adreno device evidence exists as of 2026-12-22; this plan
  plus the evidence counters are the prep, the run is still owed.
- Turnip binaries are not packaged, so a below-floor Adreno
  system driver has no fallback driver today.
- Presentation is a CPU copy of the drawable into the mirror
  layer; frame rate on device is unmeasured and out of scope for
  this proof.
- `IOS_RUNTIME_METAL_BACKEND` and `IOS_RUNTIME_METAL_GPU` are
  host-side overrides with no device UI; a device run exercises
  the automatic path, which is the path being proven.
