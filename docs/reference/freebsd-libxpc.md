# freebsd-libxpc plan (oracle)

Source: https://pkgdemon.github.io/freebsd-libxpc-plan.html
(checked 2026-12-13). Survey/plan, no license stated; oracle
only. It maps porting Apple XPC to FreeBSD on a Mach kmod.

## Genealogy

Apple never released libxpc as source; headers ship as
declarations only. Every open libxpc descends from the
iXsystems/NextBSD skeleton written against Apple's public
headers. ravynOS carries the usable fork; darling-libxpc is
the most maintained cross-check for newer declarations.

ravynOS deltas over NextBSD that matter semantically:

- Connection is an embedded member of the xpc object with
  proper retain/release, routed through one primitive-create
  path; lifecycle is uniform across types.
- Wire packing measures first (`xpc_pack` with null buffer
  for size), then fills, then frees properly.
- `xpc_fd_create`/`xpc_fd_dup` ride fileport conversion;
  fd passing is a first-class object type, as are shmem and
  endpoint objects.
- `xpc_dictionary_create_reply` type-checks its argument.

## Surface size

169 exported decorations reduce to roughly 70 real entry
points; about 100 are constants, error-dictionary globals,
and type-token symbols. The activity API is declared but
stubbed in that tree. Counting exports overstates coverage;
count entry points by category.

## Warnings that transfer

- Substituting the wire format (there, libnv for bplist)
  means messages never bit-exchange with Apple binaries.
  API-surface compatibility is not wire compatibility.
- `DISPATCH_SOURCE_TYPE_MACH_RECV` must actually wire to
  Mach ports; exposing the symbol is not delivery.
- Bootstrap lookup (named service check-in/look-up) is the
  biggest gap, ahead of object types.

## Gap in this project

darwin-kernel `xpc.rs` carries name+payload messages only:
no typed object model (dictionary, array, primitives, fd,
shmem, endpoint), no type tokens, no reply-dictionary or
error-dictionary shape, no fd passing.

Adopted 2026-12-13: verify/xpc-object-model (typed object
core with retain/release, reply type check, measure-then-fill
pack accounting, error dictionary shape).
