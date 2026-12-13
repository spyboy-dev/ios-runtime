# LiveSimBooter (oracle)

Source: https://github.com/khanhduytran0/LiveSimBooter
(head d68e361, checked 2026-12-14). Native iPhone host for an
arm64 iOS Simulator runtime; simulator programs run in separate
LiveProcess instances. License: MIT for original code,
APSL 2.0 for Apple-derived portions. Oracle only.

## Semantics that transfer

- Synchronous XPC pipe ABI: `xpc_pipe_receive` takes three
  arguments (port, message out-pointer, flags). There is no
  separate reply-port argument; flags 0 in their use.
  Companion calls: `xpc_pipe_create_from_port`,
  `xpc_pipe_routine`, `xpc_pipe_routine_reply`, with
  `bootstrap_look_up` for port discovery.
- Simulator and native libxpc use different graph markers
  despite both reporting wire version 5: simulator
  `0x7870633f`, native iOS `0x40585043`. A shim adapts the
  marker; version equality alone does not prove wire
  compatibility.
- Pinned runtime build is not interchangeable: patches and
  private interfaces are pinned to one build (23A343); a
  different 26.x/27 runtime is not a drop-in input.
- Broker shape: bootstrap service name registered before the
  guest spawns, one raw Mach send right passed to the child by
  numeric name replacing any inherited value, check-in retries
  bounded while the launch reply is pending, rights released
  before handoff.

## Audit against this runtime (2026-12-14)

No `xpc_pipe` or graph-marker references in crates/. The
round-81 xpc_object core has typed objects and measure-then-fill
pack, but no wire marker, no pipe receive shape, and no
simulator-vs-native marker distinction.

Adopted: verify/xpc-pipe-wire.
