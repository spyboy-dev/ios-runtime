# freebsd-launchd-mach — bootstrap namespace oracle

Source: https://pkgdemon.github.io/freebsd-launchd-mach-plan.html
(survey/plan, written 2026-05-10; oracle only, no code copied).
Companion to `freebsd-libxpc.md` (round 81). Semantics below are
the documented launchd bootstrap behavior the plan relies on.

## What transfers

- launchd creates the MachServices port and publishes the name in
  the bootstrap namespace before the job's process exists.
  Clients hold a name, never a PID.
- `bootstrap_look_up` returns a send right. The first message
  queues on the port whose receive right launchd still holds;
  pending traffic on a dormant job's port is the on-demand launch
  trigger.
- `bootstrap_check_in` hands the job the receive right with the
  queued messages intact. Errors split:
  `BOOTSTRAP_UNKNOWN_SERVICE` (name not in the job's MachServices)
  vs `BOOTSTRAP_SERVICE_ACTIVE` (already checked in).
- Job exit or receive-right close returns the receive right to
  launchd rather than destroying the port: the name stays
  registered, clients keep their send right, the next message
  relaunches the job. `ResetAtClose=true` opts out: clients get
  port-death notifications and the port is recreated atomically.
- `HideUntilCheckIn` reserves the name but `bootstrap_look_up`
  fails until the job checks in. Incompatible with XPC's
  constant-availability assumption.
- Bootstrap context: a task's bootstrap port scopes which names
  it can look up. Direct descendants get privileged ports;
  untrusted tasks get a subset port limiting visible services.

## Audit of ours (2026-12-13)

`crates/darwin-kernel/src/launchd.rs` (142 lines) is a
name-to-program registry: register/lookup/remove, no port
rights, no check-in/look-up split, no activation queue, no
recycle/ResetAtClose, no subset contexts.

## Adoption

`verify/bootstrap-namespace`: namespace core with pre-created
service ports, look-up send right, check-in receive handoff
preserving queued messages, recycle vs ResetAtClose,
HideUntilCheckIn, subset visibility, typed bootstrap errors.
Probe-gated; guest C dispatch and real spawn wiring are
follow-ups.
