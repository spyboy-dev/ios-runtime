# ipswrun — reference notes (oracle)

Source: https://github.com/KishanBagaria/ipswrun (MIT, Go, created
2026-11-18). Checked 2026-12-10 at the repo README and recent commits.

## What it is

Runs an arm64 Mach-O binary against the real system libraries of macOS
11+, iOS/tvOS 14+, visionOS, or watchOS 26+, fetching only the needed
parts of Apple's IPSW/OTA (150-600 MB per release, cached after first
fetch). Native execution via Hypervisor.framework on Apple silicon,
Unicorn fallback elsewhere; prebuilt binaries include linux-arm64.
The kernel side is emulated in the tool: launchd job semantics
(keep-alive by path, coalition ownership across exec), mach_vm_map
tags and purgeable memory, mach_vm_region share modes, WindowServer
drawing over a paravirtual GPU with screenshot capture.

## Why it matters here

Our registry marks every API real / stub / missing, but "real" is
judged against documented semantics. ipswrun is a behavior oracle: the
same probe binary runs against genuine iOS 14.0 and 18.7.12 libraries
and prints what the real framework returns. That gives our probe gates
an expected-output source for Foundation/UIKit semantics instead of
hand-written expectations, and settles version-difference questions
(the guest surface spans iOS 15-18) with evidence.

It is a development-time oracle only. Nothing fetched from an IPSW
ships in our APK; our implementations stay our own code written from
documented semantics and observed behavior.

## What transfers

1. **Oracle probe harness.** Run small guest probes under ipswrun
   (iOS 18.7.12) to capture expected outputs for registry entries,
   then diff our runtime's answers against them. Slice:
   `verify/oracle-probes`.
2. **Partial-fetch technique.** Range-fetching only the dyld cache
   parts a binary needs, rather than whole images — the same shape as
   our prebound guest image packaging, from the fetch side.
3. **Kernel-semantics details** worth matching where our HLE covers
   them: mach_vm_map tag/purgeable behavior, launchd coalition
   ownership surviving exec.

## Round 10 update (2026-12-10): port-set rotation, launchd re-arm

Source: ipswrun commits 02aee0a and e41ed9f (MIT; behavior oracle,
no code copied).

1. **Mach port-set receive rotates the port.** A kevent that
   receives a message through a port set moves that port to the
   back of the set's line, because the kernel's machport filter
   receives by the same routine as a direct receive
   (`filt_machportprocess`, read from source there, not measured
   of a kevent). Semantics for our kqueue/Mach layer: port sets
   are fair round-robin queues under load, not priority to the
   first ready member; a busy port cannot starve its set-mates.
   Slice: `verify/mach-portset-rotation`.
2. **launchd job monitors re-arm after every notification.**
   Routine 1002: `OSLaunchdJob` sends it each time it has been
   told of its job — job handle, a send right to the monitor
   port, and a send-once right for the next report. The routine
   is answered by nothing except keeping those rights with the
   job; an unimplemented 1002 broke runningboardd's connection
   to launchd from the first job that ended. Semantics for our
   XPC/launchd surface: monitor subscriptions are one-shot and
   must be re-armed by the client; the server side must accept
   the re-arm silently and keep the send-once right for the
   next job-state report. Folded into the same slice's probe
   expectations.

## Round 25 update (2026-12-11): extension endpoint ports go to the manager only

Source: ipswrun 27a6d68 + ee47b95 (MIT, oracle).

- launchd routine 712 (a job's attributes by pid) answers an
  extension's endpoints as dictionaries: XPCServiceEndpointName,
  XPCServiceEndpointActive (the service's provider is the target
  and active), XPCServiceEndpointNeedsActivation true,
  XPCServiceEndpointNonLaunching false, XPCServiceEndpointEvent
  false. Event streams the target asked for appear as separate
  endpoint entries.
- XPCServiceEndpointPort (a send right to the service) is added
  only when the asker is the extension's manager: entitlement
  com.apple.private.xpc.launchd.job-manager equal to the
  _ManagedBy name (com.apple.runningboard for every extension
  taken). Routine 1009 (attributes by handle) passes no asker
  and never carries ports.
- Why it matters: runningboardd builds its launch answer from
  the named endpoints that have a port
  (-[RBLaunchdProperties _parseEndpoints:withAdditionalProperties:]
  leaves out a portless endpoint), and the host creates its
  connection from that port (xpc_endpoint_create_bs_from_port).
  A portless answer made every host report "Failed to get XPC
  endpoint" for an extension that was running.
- Evidence level: non-manager portlessness measured natively
  (macOS 27.2, wallpaper extension); the manager-side answer is
  read from runningboardd's handling code, not measured. Treat
  the manager rule as code-read, the non-manager rule as
  measured.
- Our gap: darwin-kernel launchd.rs has the service registry
  and job monitors (1001/1002) but no extension endpoint model
  and no manager gating. Adoption: verify/extension-endpoints.

## Round 27 update (2026-12-11): service-bundle endpoint answer (b7fff80)

- launchd routine 712 must answer for a framework service bundle's
  process (ViewBridgeAuxiliary, started by a login): an XPC bundle
  named as its bundle, service type 5, adaptive, with its bundle's
  version or 1.0.0. No answer stopped the request, broke
  runningboardd's launchd connection for good, and no app extension
  launched after it. Measured natively (macOS 27.2).
- Folded into extension-endpoint expectations: routine 712 answers
  cover service-bundle processes, not only extension jobs. No
  separate slice; the verify/extension-endpoints slice's guest MIG
  712/1009 dispatch wiring carries this case.

## Round 52 update (2026-12-12): shared ulock ordering (c5a14ef)

MIT, oracle. Shared ulock waiters (op 3,
UL_COMPARE_AND_WAIT_SHARED) queue by backing shared memory
plus byte offset, so mappings of the same shared lock at
different addresses in different processes rendezvous. Wake
selection uses a machine-wide wait sequence, kept separate
from per-process wait accounting (getrusage); the sequence
high-water mark is restored from saved threads so ordering
survives snapshot restore. Their stated limit: machine-wide
wait order, without XNU priority inheritance or adaptive
spinning.

Our state: Ulock6 (darwin-kernel round6) accepts only op 1/2
(shared op 3 is EINVAL) and queues by raw address with tid
only: no pid, no shared-object-plus-offset key. Adoption:
verify/shared-ulock (op 3 accepted, queue key is shared
object id plus offset, machine-wide sequence ordering across
pids, per-process counts separate).

## Round 53 update (2026-12-12): task introspection, set-ID std fds

MIT, oracle.

Task introspection (bddad6e + cc43e74): guest task enumeration
grants flavor-specific rights, with port-space and
purgeable-memory queries, ledger templates resolved from the
kernelcache with process ceilings applied, and processor-set
rights validated and preserved across snapshots (psetpriv
probe measured on both 27.2.1 images). Our state: task_info
returns fixed test values (darwin-kernel exceptions.rs/lib.rs),
no processor-set rights surface, no port-space accounting,
purgeable state exists in guest-memory with no task-level
query. Helpers that introspect tasks/psets get
plausible-but-wrong answers today. Adoption:
verify/task-introspection (flavor rights on task enumeration,
port-space counts, purgeable totals, pset rights validation;
probe: enumerate two guest tasks, rights differ by flavor,
port-space matches live ports).

Set-ID exec std fds (f74b91d): a setuid/setgid image never
starts with fd 0/1/2 closed; exec fills closed standard
descriptors following XNU so the first open() cannot land on
a std slot, with regular spawn and ownership behavior verified
on both platforms. Our state: no set-ID exec path and no
closed-std-fd fill in the spawn surface; a guest helper
spawned with closed std fds would hand its first opened file
a std descriptor number. Adoption: verify/setid-std-fds
(spawn fills 0/1/2 with /dev/null-equivalent when set-ID,
regular spawn unchanged; probe: closed-std set-ID spawn first
open gets fd >= 3, non-set-ID keeps closed slots).

## Round 56 update (2026-12-12): sparse POSIX shm, loopback identity

MIT, oracle.

Sparse POSIX shared memory (d1f4a1a): no size cap on shm
objects; sparse backing is reserved up front and only touched
pages materialize, touched pages survive snapshots, measured
IPC permissions are applied, resident pages are counted once
across aliases, and POSIX object lifetimes are tracked. Our
state: NamedShm5 (darwin-kernel round5) is a dense Vec<u8> and
shm_truncate zero-fills the whole object eagerly, so sizing a
large guest shm allocates its full size immediately; there is
no touched/resident accounting and shm_open ignores mode.
Adoption: verify/sparse-shm (paged sparse backing; truncate
reserves without allocating, writes materialize pages,
untouched reads return zero, shrink drops pages past the new
end, resident-page count exposed; probe: 256 MiB truncate with
one touched page stays at 1 resident page).

Mapped and scoped TCP loopback (653bb7c): a v4-mapped address
(::ffff:127.0.0.1) and a scoped address (sin6_scope_id set) are
distinct identities from native 127.0.0.1 and ::1, preserved
through bind, connect, accept, and snapshot restore; family
switches and simultaneous loopback listeners are exercised.
Our state: SocketTable (darwin-kernel round2) binds and
connects by opaque string address, accepts only domains 1/2
(no AF_INET6), and matches listeners by string equality, so
mapped/scoped/native loopback cannot be told apart. Adoption:
verify/loopback-address-identity (typed address identity:
family, bytes, scope; distinct identities hold simultaneous
listeners; connect reaches only the matching listener; the
string API stays as a wrapper).

Directory ACLs (1431226) and the limits inventory refresh
(1b2d5f3): add/delete rights enforced on create, remove,
clone, and rename, with temporary backing modes restored
through pinned directory descriptors. Our files.rs has no ACL
surface; recorded for oracle-probes expectations, no slice.

## Round 70 update (2026-12-13): first-message Mach activation

ipswrun 0bfb6d9 + d3a7cf4 (MIT, oracle). A Mach provider
starts on the first queued message, not at lookup. Lookup
reserves the service name and preserves the idle port;
when one sibling service triggers, the job's other
triggers disarm together; disabled and duplicate names
are excluded; RunAtLoad and prewarming stay immediate.
Hidden services keep their queues without being visible,
check-in does not launch the job, and legacy check-in
never hands out the receive right twice.

Our verify/on-demand-xpc starts on connect; it has no
queued-message trigger, sibling disarm, hidden queue, or
check-in semantics. Adoption: verify/first-message-activation,
stacked on verify/on-demand-xpc. Related rule from iDroid
092e93f: a service that can never answer must not stay
advertised, or synchronous clients deadlock on it.

## Round 71 update (2026-12-13)

- Bootstrap domains (30e8b41, 34e5865): per-user bootstrap
  ports, stable send rights for routine 209, domain
  identity preserved through snapshots. The domain is
  selected before set-ID execution; the inherited domain
  serves parent rights and default service lookup through
  spawn, exec and snapshot restore; explicit login
  transitions remain authoritative. Our launchd model has
  no domains yet: verify/bootstrap-domain adds them.
- Workqueue thread stacks (2396684): libpthread
  workq_create_threadstack maps stack + pthread struct
  read/write and denies the lowest page. Fixed-size stack,
  hard guard: overflow faults instead of growing (unlike
  the main-thread stack) or corrupting the pthread struct.
  verify/workq-stack-guard adopts the layout + fault rule.

## Round 72 update (2026-12-13): task exit cancels name requests

ipswrun 3e945ce (MIT, oracle): on task exit, detach the exiting
IPC space and release receive rights before the remaining
entries (XNU order); outstanding dead-name and send-possible
requests are cancelled and PORT_DELETED is delivered to
surviving notification ports. Compared against native macOS on
both restore images there. Our mach-notify slice covers name
removal and task_destroy send drop, not exit-time cancellation
of requests other tasks hold. Slice: verify/task-exit-notify.
