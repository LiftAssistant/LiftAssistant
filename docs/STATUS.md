# Project status

Updated: 2026-11-30

## Current milestone

**M6 is HUMAN-ACCEPTED and COMPLETE. M7.0 + M7.1a are HUMAN-ACCEPTED and
COMPLETE. M7.1b is COMPLETE: explicit recovery, outcome-unknown retirement and
safe resumption passed deterministic, process-crash and official Hotel
validation. Work is stopped at the separate HUMAN HIL/bench-controller
environment decision.**

M6C.2 is HUMAN-ACCEPTED with its `PARTIAL_MAPPING` result and negative evidence
unchanged. The [full implementation-backed audit](M6_COMPLETION_AUDIT.md)
found no remaining M6 blocker after fixing interrupted controlled submission
and controlled/external withdrawal fencing. M6C.3 is not required: another
equivalent KONE run would not test a distinct generic hypothesis. Missing
positive vendor lifecycle mappings remain backend-specific/future evidence.

The HUMAN milestone decision accepted the audit on 2026-11-20. It preserves
M6B.3 `SEMANTIC_MISMATCH`, M6C.2 `PARTIAL_MAPPING`, the private Evidence v0
retention boundary and every backend-specific/future-evidence limitation.
M6C.3 is not required without a new falsifiable hypothesis. M7 authorization is
limited to software, simulation, HIL and bench-oriented work; no passenger
operation, real controller/CAN/OEM/OPC access or public write API is authorized.

M7.0 keeps Engine as the owner of Principal/grant, `IntentId`, receipt,
reconciliation, canonical observation authority and physical completion. The
RMF gateway process owns only its backend transport/session, native correlation,
deadlines, reconnect, readiness and bounded durable unresolved-operation state.
M7.1a is limited to one explicitly mapped logical car, car-specific
`ServeFloor`, a local private Unix-domain ingress authenticated by OS peer
identity, and the official Hotel simulation as the only external peer. Existing
Headless HTTP/SSE, CLI and Flutter surfaces remain read-only.

The concrete [`liftassistant-rmf-gateway`](M7_RMF_GATEWAY.md) maps one
kernel-authenticated local UID to one configured Principal and a fresh
process-local Engine grant. It supports only one car-specific `ServeFloor`,
commits one bounded unresolved operation before RMF publication, preserves the
same `IntentId` across restart and never automatically resends. Configuration,
state version/revision/permissions, caller, authority, floor, capability,
backend availability and current Operational evidence all fail closed. A local
advisory lock prevents overlapping processes at the configured socket.

Deterministic tests cover the required A--E crash analysis, including an
independent child killed after a possible send and a successor that recovers
`IntentId(1)`, reconciles through canonical observations and leaves the send log
at exactly one entry. Withdrawal window E is explicitly unsupported, so this
slice exposes no withdrawal command. Persistence contains only a version,
configuration revision, `IntentId` watermark and at most one unresolved record;
grants, credentials, ROS identities and observation incarnations are not stored.

The official Hotel simulation supplied the external successful path from local
caller through grant, durable operation and real `/lift_requests` publication to
correlated `/lift_states`, Engine reconciliation and durable cleanup. A real
gateway `SIGKILL` after correlated progress restarted `RecoveryRequired`, did
not republish, recovered the same operation from new canonical observations and
advanced the next accepted identity to `IntentId(2)`. A deliberately late
restart retained unresolved work because holder/progress evidence was no longer
observable; target-floor state alone was not treated as completion. Pausing and
resuming Hotel also reproduced DDS discovery without a first payload and proved
bounded subscriber-generation recreation without changing SourceSession. The
proof used only the official simulator and accessed no real lift, controller,
CAN/OEM/OPC endpoint, passenger equipment or site network.

Closing local validation passed formatting, locked workspace all-target Clippy,
179 workspace tests with one expected ignored test, the exact Rust/Cargo 1.85.0
all-target check, all nine TUI scenarios and all four non-live Headless
scenarios. Focused RMF tests include 22 unit and two independent-process tests.
Model/Core/Engine dependency boundaries, bounded queues/state, private ingress,
read-only public surfaces and secret patterns were re-audited. A final resource
review replaced an unbounded historical set of unknown RMF names with one
process-bounded diagnostic latch. HUMAN accepted M7.0 + M7.1a, including the
late-restart negative evidence, without converting target-floor state into
completion or remote-inactivity proof. M7.1b has now closed that explicit
operator recovery path; no later M7/HIL item is READY without another HUMAN
decision.
Hosted [CI run 44699464154](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44699464154)
passed Stable format/Clippy/test and the Rust 1.85 workspace check on the M7
implementation and documentation commit.

M6C.0, M6C.1a, M6C.1b and M6C.2 are HUMAN-ACCEPTED. M6C.1b implements the
[frozen internal lifecycle and recovery contract](M6C_DISPATCH_OWNERSHIP.md#m6c1b-external-dispatch-lifecycle-and-recovery).
Only proven non-submission permits explicit retry of the same CallId. Correlated
receipts and serving evidence retain their own meanings. Revoked grants fence
commands while remote evidence remains eligible. Proven prevention retires the
unstarted operation. Fresh Operational observations complete serving calls
through the shared call registry. The virtual checkpoint preserves active and
recent retired work, revokes grants and invalidates physical evidence.

Local validation passed formatting, locked workspace all-target Clippy, 163
workspace tests with one expected ignored test, the exact Rust/Cargo 1.85.0
all-target check, nine TUI scenarios and four non-live Headless scenarios. The
deterministic retirement regression exercises 129 physical completions and 129
preventions, with zero active records and 128 retained tombstones of each kind
at the end. The implementation uses in-memory fixtures and existing crate
dependencies.

The [M6C.2 validation contract and executed matrix](M6C2_KONE_LANDING_VALIDATION.md#executed-official-sandbox-validation)
completed its official-Sandbox-only two-normal-call budget. All five current
inventory candidates exposed direct enabled LandingCall UP/DOWN actions. The
same nine-lift logical fixture class won deterministic ranking; configured
floor/side plus the live action descriptors mapped one landing to HallCall
`2F UP` and `2F DOWN` without guessed resource identities.

Both requests were reserved by the real M6C Engine sink before WebSocket send,
then recorded Submitted. Both native responses returned correlated
`success: true` plus a call session, but no explicit controller-acceptance
disposition, so receipt remained Indeterminate (`NO_RECEIPT_MAPPING`). Call A
was not resubmitted across controlled session resume. No correlated call-state,
allocation, Serving or terminal event arrived in the 8 + 90 second Call A
windows. Independent monitoring retained 22 position and 40 door messages,
including one uncorrelated door cycle, but supplied no authority to invent a
`CarId` or physical completion. Call B delete was sent once; no correlated
acknowledgement arrived in 20 seconds and no terminal event arrived in the
following 30 seconds, so withdrawal correctly remained Requested.

The terminal A--L matrix is PASS for A/B/C/H/I/J/K/L and PARTIAL for D/E/F/G.
Overall result is `PARTIAL_MAPPING`, not a generic semantic mismatch. Private
Evidence v0 remains outside Git with seven files, 52 causal events, 88 sanitized
protocol messages and zero drops; credential/token scans passed. The focused
recorded regression preserves Submitted + Indeterminate + Pending, no resume
resend and Requested withdrawal through actual Engine APIs.

**M7.1b governing invariant:** retiring a local unresolved operation does not
prove physical completion, does not prove the remote operation stopped, and
does not by itself authorize another write. Retirement must enter a durable
`ResumptionRequired` boundary. A separately authorized, audited safe-resumption
decision must recheck current control-domain ownership, configuration,
Operational evidence, command transport, holder/correlation compatibility and
local activity before write readiness can return. Residual uncertainty may be
accepted explicitly and durably, but it remains uncertainty.

**Current terminal status:** `M7.1b COMPLETE — explicit recovery, retirement and safe-resumption boundary validated. Awaiting HUMAN HIL/bench-controller environment decision. No real controller or passenger-equipment write path authorized.`

### LCE-R0 — Recorded Read-only Compatibility Probe

**COMPLETE — `RECORDED_READONLY_PARTIAL`; awaiting HUMAN review.** This is an
independent research slice and does not reopen M7 or make any HIL/serial item
READY.

The [focused evidence matrix](LCE_RECORDED_READONLY_COMPATIBILITY.md) separates
KONE-origin interface/lock evidence, current independent commercial monitoring
evidence, weaker historical terminal-table semantics and community anecdotes.
The sources support a conservative recorded subset of `STA`, `CMD`, `MDE` and
`GRP` without changing canonical semantics. They do not establish a production
parser across LCE software generations, raw framing, lifecycle/freshness,
hardware access, or write safety.

The R0 model-only `liftassistant-lce` implementation parses bounded
original-synthetic row/column fixtures and maps only justified evidence through
the existing `CarObservationUpdate` and Engine binding/session path. Level requires stopped,
door-zone and at-level evidence; advance position remains context; motion needs
consistent speed/direction; exact simple door states map while composite values
remain unknown; only normal/fire/out-of-service MDE modes have strong canonical
equivalents; CMD/GRP destinations are reported observations; native group/lift
identities require explicit configuration. `CAL` calls, fault IDs and `N` nodes
do not become canonical calls, equipment faults, modes or car identities.

Focused regressions cover stationary/moving/ambiguous evidence, supported and
source-specific/unknown modes, known/unknown/unmapped destinations, configured
and unconfigured group rows, malformed/truncated/bounded input, incremental
assembly, explicit unknown replacement, omitted-field preservation, unbound
rejection and session fencing. No serial dependency, terminal emulator,
command generator, LCEUIO/unlock logic, hardware fixture, real KONE endpoint,
controller/elevator access, write surface, M7 authority change or public schema
was added.

Closing validation passes formatting, locked warning-free workspace/all-target
Clippy, 199 workspace tests with one expected ignored test, the exact
Rust/Cargo 1.85.0 locked all-target workspace check, all nine TUI scenarios,
all four non-live Headless scenarios, ten focused LCE tests, normal-dependency
isolation, bounded-input review, secret scanning and diff/whitespace review.
The validation uses only checked-in original synthetic fixtures and requires no
KONE material, hardware, proprietary binary, external service or network peer.

### LCE-R1 — Community-Corpus-First Offline Read-only Adapter Foundation

**COMPLETE — `OFFLINE_TRANSCRIPT_PARTIAL`; HUMAN-CHECK reached.** This bounded
offline slice does not reopen M7 or authorize the pending HIL/bench decision.

The [raw-terminal compatibility record](LCE_RAW_TERMINAL_COMPATIBILITY.md)
classifies the 2013 KCM831 HyperTerminal report as `FIELD_REPORT_ONLY`: it
corroborates that real parameter/LON text captures existed, but neither that
capture nor another verifiable public raw LCE transcript file was found. Later
forum reports corroborate field terminal use without exposing corpus bytes.
Historical manual samples remain `VENDOR_MANUAL_SAMPLE`, and all committed
fixtures remain `LIFTASSISTANT_SYNTHETIC`; no external capture, PDF, screenshot,
OEM binary, site data or proprietary terminal dump entered Git.

`LceTranscriptDecoder` now consumes arbitrary bounded offline byte chunks and
extracts only the existing `RecordedLceFrame` `STA`, `CMD` and `MDE` records
from a deliberately normalized three-row fallback. Whole, bytewise and
irregular partitions, split headers/columns/values/CRLF, LF and CRLF, multiple
records, unknown banner/prompt/echo/help text, malformed/truncated/non-ASCII
input, explicit line/block/chunk/line-count bounds and bounded recovery are
covered. Raw `GRP` remains unsupported because termination is not established;
`CAL`, `N`, `SPB` and `RST` produce no canonical evidence.

Every successful event retains the exact bounded raw block and the complete
native record. The existing R0 mapper then produces only justified canonical
fields while source-only `ADV_POS`, `FLT_ID`, `TERM_LIM`, `LOAD`, `CORR_DRV`
and other values remain in `LceSourceContext`. The Engine regression proves
explicit logical-car/floor mapping, source-session fencing, no old-session
field inheritance, reported rather than desired destination, and no implicit
identity creation. No Core or Engine behavior/type changed, and no dependency
was added.

Closing validation passes formatting, warning-free workspace all-target
Clippy, 221 workspace tests with one expected ignored soak child, the exact
Rust/Cargo 1.85.0 locked all-target workspace check, all nine TUI scenarios,
all four non-live Headless scenarios, 21 focused LCE tests, normal-dependency
isolation, bounded-input review and diff/whitespace review. Current evidence
does not establish real-controller grammar, firmware coverage, serial
lifecycle, query safety or production compatibility.

**Terminal boundary:** `HUMAN-CHECK — LCE-R1 offline compatibility complete;
real-controller evidence remains gated. NO serial, LCEUIO, unlock, CPU561
connection, active terminal query, passenger-equipment access or KONE
write/control path is authorized.`

### LCE-R2 — Offline / PTY Read-only Terminal Connector Foundation

**COMPLETE — `PTY_READONLY_CONNECTOR_PARTIAL`; HUMAN-CHECK reached.** R2 adds a
synchronous typed session above R1 without opening a real device or changing
Core/Engine authority. Its only query variants generate `STA\r`, `CMD\r` or
`MDE\r`; there is no arbitrary command/write method. The historical
9600/8N1 runtime profile is explicit and target-unvalidated, while the
CPU561 115200 SD/bootloader servicing profile is explicitly unsupported.

The session preserves `Unknown`/`Available`/`LockedOrUnavailable` interface
state and proceeds only after the historical-manual `?` boundary. Banners,
fragmentation and optional echo are bounded; an unknown interactive prompt,
family mismatch, unsupported family, malformed/oversized response, timeout,
partial response or disconnect fails closed without generating a follow-up
keystroke. There is no automatic poll/retry, baud scan, printer-mode entry,
pagination, escape, unlock or LCEUIO behavior.

Each synthetic session records bounded exact TX/RX bytes, typed query and
session/parser markers, monotonic relative time, profile and end reason in an
internal versioned capture. Finalization computes SHA-256; loading revalidates
the artifact and replay sends only RX bytes through a fresh R1 decoder. A Linux
kernel PTY regression runs a scripted `LIFTASSISTANT_SYNTHETIC` peer through
whole/bytewise/irregular output, CRLF splits, echo/no echo, delayed response,
all three allowed families, disconnect and new-session recovery. Portable core
tests cover the same fail-closed semantics without PTY.

The [compatibility dossier](LCE_RAW_TERMINAL_COMPATIBILITY.md) retains the
evidence hierarchy: KONE-origin LCEUIO and commissioning documents establish
interface/lock and CPU561 XDB1 serial-port identity; the historical terminal
manual plus independent field reports support the 9600/8N1 read-query
hypothesis; no public raw real capture was found. All committed bytes remain
synthetic. No Core or Engine type/behavior changed. Normal dependencies add
`serde`/`serde_json` for the bounded internal capture and `sha2` for its
integrity; `rustix` is dev-only for the Linux PTY proof.

**Next gate:** `LCE-R3 — FIRST REAL READ-ONLY EVIDENCE ACQUISITION`, pending a
new explicit HUMAN authorization. Exact firmware banner, prompt/echo/newline,
screen layout, timing, pagination, target lock state and LCEUIO pass-through
remain unknown. R2 makes no `REAL_LCE_COMPATIBLE`, `CPU561_VALIDATED`,
`LCEUIO_VALIDATED`, `LIVE_SERIAL_VALIDATED` or `PRODUCTION_READY` claim.

Closing validation passes formatting, warning-free workspace all-target
Clippy, 237 workspace tests with one expected ignored soak child, exact
Rust/Cargo 1.85.0 locked all-target check, nine TUI scenarios, four non-live
Headless scenarios, 34 focused LCE unit tests, two Linux PTY integration tests
and one compile-fail public-API regression. No live/external LCE evidence was
run or claimed.

**Terminal boundary:** `HUMAN-CHECK — NO /dev/tty*, USB-RS232, CPU561, XDB1,
LCEUIO, unlock, controller probing/TX, live serial, passenger equipment or KONE
write/control path was used or authorized.`

### LCE-R2.1 — Evidence Metadata Consistency Fix

**COMPLETE — `EVIDENCE_METADATA_CONSISTENT`; HUMAN-CHECK reached.** The
experimental capture schema is now v2. Its top-level
`initial_interface_state` means only caller-supplied construction-time
knowledge; it is neither final state nor inferred state and is never rewritten.
The existing `KnownBoundary` marker remains the sole recorded evidence that an
initially unknown live R2 session later became `Available`, avoiding a redundant
state-transition model.

Artifact loading now rejects a `QueryIssued` marker or TX bytes without a prior
`KnownBoundary`, even when an artificial artifact has a newly computed SHA-256.
It also rejects a known-boundary claim from a locked/unavailable initial state.
The old v1 field name is not aliased or migrated because all existing artifacts
are synthetic and the format remains internal/experimental. Focused regressions
preserve unknown and locked initial truth, marker evidence, exact typed TX,
checksum/round-trip behavior and the PTY live-state-versus-capture-metadata
distinction.

Closing validation passes formatting, warning-free locked workspace all-target
Clippy, 238 workspace tests with one expected ignored soak child, exact
Rust/Cargo 1.85.0 locked all-target check, nine TUI scenarios, four non-live
Headless scenarios, 35 focused LCE unit tests, two Linux PTY integration tests
and the compile-fail public-API regression. No dependency, Core/Engine source,
terminal query, hardware path or authority changed. R2 remains
`PTY_READONLY_CONNECTOR_PARTIAL`; R3 remains separately HUMAN-gated.

**Terminal boundary:** `HUMAN-CHECK — NO /dev/tty*, USB-RS232, CPU561, XDB1,
LCEUIO, unlock, controller probing/TX, live serial, passenger equipment or KONE
write/control path was used or authorized.`

### LCE-R2.2 — Transport TX Evidence Accuracy

**COMPLETE — `TRANSPORT_TX_EVIDENCE_ACCURATE`; HUMAN-CHECK reached.** R2.2
separates query preparation from transport evidence before any real field
capture. `issue_query` now creates only a private, session-bound typed token
and records `QueryPrepared`; the session enters `Transmitting` and accepts no
RX until the caller reports exactly one transport write result.

Only bytes reported accepted by that write attempt are stored as
`TRANSPORT_ACCEPTED_TX`, and those bytes are derived from the fixed typed token
rather than supplied by the caller. A complete four-byte `STA\r`, `CMD\r`
or `MDE\r` acceptance records `QueryTransportAccepted` and starts the
response timeout. Zero/failed or short writes fail closed without automatic
retry; a short accepted prefix remains evidence but cannot enter the response
state. Tokens are bound to their `ObservationSessionId` and local sequence, so
cross-session/stale transport confirmation is rejected.

Capture format is now v3 and validates the prepared -> accepted-prefix ->
complete-transport-acceptance lifecycle. `TRANSPORT_ACCEPTED_TX` means only
that the caller-owned byte transport accepted those bytes; it does **not** claim
UART/USB drain completion or physical-wire observation. The SHA-256 remains an
integrity checksum, not provenance authentication. No serial/USB runtime,
device enumeration, Core/Engine change, new dependency, KONE unlock behavior or
authority expansion was added.

The design was checked against Rust short-write semantics, pySerial/POSIX drain
separation, Linux SocketCAN confirmation semantics and Modbus serial
single-pending-request behavior. These are generic transport architecture priors,
not KONE protocol evidence.

Final hosted code validation at commit `9fd0c76387d262f5563e6943d1f9719b74c8fffc`
passes stable Format, warning-free Clippy and workspace tests plus the exact
Rust 1.85 MSRV workspace check. The workspace reports 242 passed tests with one
expected ignored soak child; `liftassistant-lce` has 39 unit tests plus two
Linux PTY integration tests, with the existing compile-fail public-API
regression retained.

**Terminal boundary:** `HUMAN-CHECK — NO /dev/tty*, USB-RS232, CPU561, XDB1,
LCEUIO, unlock, controller probing/TX, live serial, passenger equipment or KONE
write/control path was used or authorized. R3 remains separate.`

### LCE-R2.3 — Terminal Context Fail-Closed

**COMPLETE — `TERMINAL_CONTEXT_FAIL_CLOSED`; HUMAN-CHECK reached.** R2.3
corrects the last pre-field terminal-context assumption found during the R2.2
comparison audit. Historical LCE terminal evidence distinguishes a main-level
`?` prompt from the `VTEST1` context in which `STA`, `CMD`, `MDE` and
other V-test functions are used. A responding interface therefore does not by
itself prove that an observation query is valid in the current terminal
context.

The session now records exact `?` as `MainLevelBoundary` and enters
`MainLevelReady`. That can move an initially unknown interface to
`Available`, but `issue_query()` remains forbidden. Only an exact observed
`VTEST1` records `VTestBoundary` and enters `VTestReady`, where the
existing three fixed observation queries remain available. Observing `?`
again returns to `MainLevelReady` and revokes query readiness. Capture format
v4 validates the same context lifecycle and rejects a prepared query outside
V-test context or a context transition while a query is pending.

R2.3 adds **no** printer/V-test entry, `V`/space navigation, RETURN pagination,
Escape, Ctrl-C, generic terminal command or new TX family. A first future field
session can therefore stop after preserving a main-level prompt rather than
guessing how to enter V-test. If V-test entry is required, that is a separate
R3 evidence/authorization decision.

Hosted code validation at commit
`1485b6002a6f73eb3f320ffa27d3514bf64a1656` passes Format, warning-free
Clippy, workspace tests and the exact Rust 1.85 MSRV check. The workspace
reports 245 passed tests with one expected ignored soak child;
`liftassistant-lce` has 42 unit tests plus two Linux PTY integration tests and
the compile-fail public-API regression. No new dependency, Core/Engine change,
serial runtime, device enumeration or authority expansion was introduced.

A remaining R3 configuration gap is explicit rather than guessed: the reviewed
historical LCE evidence establishes 9600/8N1 and null-modem prior art, but does
not independently establish runtime flow control. A real serial backend must
not silently inherit an unstated library/OS flow-control default.

**Terminal boundary:** `HUMAN-CHECK — NO /dev/tty*, USB-RS232, CPU561, XDB1,
LCEUIO, unlock, V-test navigation TX, controller probing/TX, live serial,
passenger equipment or KONE write/control path was used or authorized. R3
remains separate.`

### LCE-R3A.0 — Software RX-only acquisition foundation

**COMPLETE — `SOFTWARE_RX_ONLY_CAPTURE_FOUNDATION`; HUMAN-CHECK reached.**
R3A.0 adds the bounded Linux acquisition software needed before a separately
approved first field session. It does not perform or authorize that session.

The Linux-only experimental example requires one explicit absolute tty path,
uses `O_RDONLY | O_NOCTTY | O_NONBLOCK | O_CLOEXEC`, immediately requests
`TIOCEXCL`, verifies `TIOCGEXCL` when available, and checks the observed file
status remains read-only/nonblocking/close-on-exec. It records normalized
termios before and after applying an explicit local 9600/8N1 raw-capture policy.
No input flush, modem-output ioctl, break, device enumeration, automatic
reopen/reconnect, serial command, R2 typed query, Core/Engine path or authority
change exists.

The separate internal passive-capture v1 artifact preserves only bounded
relative-time `LINUX_TTY_DELIVERED_RX` chunks returned by `read(2)`, requested
profile/open policy, observed termios/exclusive evidence, end reason and
SHA-256. Bounds are 128-byte session ID, 4096 entries, 64 KiB per entry, 1 MiB
aggregate RX, 5 MiB serialized JSON and 1–300 seconds. EOF, peer hangup,
read/poll error, duration or evidence limit ends the one-shot session without
reconnect. SHA-256 is integrity evidence, not authentication. RX can be
replayed offline through R1 and the existing R2.3 context classifier without
generating TX.

A real Linux kernel PTY regression proves exact banner/`?`/`VTEST1`/binary/
CR-LF preservation, `F_GETFL & O_ACCMODE == O_RDONLY`, synthetic write
`EBADF`, no tty echo/no peer-observed application TX, observed exclusive mode
with a later ordinary open fenced, requested/observed 9600/8N1 raw settings,
artifact round-trip/checksum/bounds, and offline `MainLevelBoundary` plus
`VTestBoundary`. Compile-fail API checks cover absence of raw/string send,
write, query, transmit and RTS/DTR methods.

The field precheck records ModemManager/serial-getty/gpsd/brltty/other-opener
risk and requires permission-limited inspection to remain `Unknown`. It never
stops services or changes system configuration. Linux/USB serial drivers may
still change RTS/DTR or device state during open/close, so software RX-only is
not physical passivity.

Closing local validation passes formatting, warning-free locked workspace
all-target Clippy, 259 workspace tests with one expected ignored soak child,
the exact Rust/Cargo 1.85.0 locked all-target workspace check, all nine TUI
scenarios, all four non-live Headless scenarios, 46 focused LCE unit tests,
four Linux PTY integration tests and nine compile-fail public-API regressions.
The Linux example builds as an all-target workspace member. Normal dependencies
are unchanged; Linux dev/example scope adds only direct `libc` for the missing
`TIOCGEXCL` wrapper and expands existing `rustix` features for open/poll/kernel
random/termios. `serialport`, Tokio, async runtime, udev and device enumeration
remain absent.

**Subsequent gate refinement:** later HUMAN review inserted R3A.0.2 evidence
freeze and then split field assurance into a lower software-RX-only path and a
higher physical-RX-only path. R3A.0 itself did not authorize a real field
session; R3A.1 still requires a separate explicit HUMAN decision.

**Terminal boundary:** `HUMAN-CHECK — NO real /dev/ttyUSB* or /dev/ttyS* field
session, CPU561, XDB1, LCEUIO, controller, passenger equipment, hardware TX,
V-test navigation or unlock was used. REAL_FIELD_CAPTURE absent;
CPU561_VALIDATED=false; LCEUIO_VALIDATED=false; PHYSICALLY_PASSIVE=false/
unproven; LIVE_LCE_QUERY=false.`

### LCE-R3A.0.1 — TTY evidence fidelity and source provenance

**COMPLETE — `TTY_EVIDENCE_FIDELITY_HARDENED`; HUMAN-CHECK reached.** The
synthetic-only passive artifact is now format v2; passive v1 is explicitly
rejected as `UnsupportedVersion`, while interpreted R2 capture remains format
v4. V2 preserves the exact bounded requested Linux pathname bytes separately
from `fstat` character-device major/minor, without path canonicalization,
device scanning or a persistent-hardware-identity claim.

The Linux example observes `TIOCGETD` before and after policy application and
fails closed unless both values are `N_TTY`. It never calls `TIOCSETD`. The
normalized before/after evidence and read-back validator now include
`IGNBRK`, `BRKINT`, `IGNPAR`, `PARMRK`, `INPCK` and Linux `IUCLC` in addition
to the existing transformation, flow-control, local, framing, speed and
`VMIN`/`VTIME` fields. A kernel PTY regression deliberately inherits
`IGNPAR`, `INPCK`, `IXOFF`, `IXANY`, `IUCLC`, `ECHO` and `ICANON`, proves those
values appear in before evidence, and proves the complete local capture policy
in after evidence.

After post-policy `tcgetattr` and `TIOCGETD`, v2 records best-effort `TIOCINQ`
as observed queued bytes or a typed unavailable result. It never flushes or
hides queued input. Bytes later delivered by `read(2)` may already have been
processed under inherited tty state during the open-to-policy window; zero
queued bytes does not prove pristine earlier history. Each entry now uses
`read_observed_at_micros`, meaning application observation time for one read
chunk, not UART arrival, wire, controller-send or per-byte time. A
`DurationElapsed` artifact is valid only at the exact requested duration
boundary.

The strongest claim remains that the LiftAssistant acquisition application
exposes no explicit tty data-TX or modem-output operation. `O_RDONLY` does not
prove the line discipline/kernel generated no output. Automatic inherited
termios restoration is intentionally absent because it can itself re-enable
`ECHO`, `IXOFF`, `HUPCL` or other behavior; any restoration is a HUMAN
post-disconnect action. Input flush, automatic reopen, line-discipline change,
signal framework and driver-dependent `TIOCGICOUNT` telemetry remain absent.

Closing validation passes formatting, warning-free locked workspace all-target
Clippy, 262 workspace tests with one expected ignored soak child, the exact
Rust/Cargo 1.85.0 locked all-target workspace check, the Linux example build,
all nine TUI scenarios and all four non-live Headless scenarios. Focused LCE
validation reports 49 unit tests, four Linux PTY integration tests and nine
compile-fail public-API regressions. Normal and Linux dev/example dependencies
are unchanged; `serialport`, Tokio, async runtime, udev/device enumeration,
Core/Engine changes and authority changes remain absent.

**Subsequent gate refinement:** R3A.0.2 freezes connector/path evidence. A later
explicit HUMAN architecture decision then separated assurance levels:
software-RX-only is sufficient to *consider* a separately approved
observational R3A.1 session while remaining
`PHYSICALLY_PASSIVE=false/unproven`; R3A.0.3/R3A.0.4 remain the stronger
required path for a physical-passivity claim.

**Terminal boundary:** `HUMAN-CHECK — NO real /dev/tty* field capture, CPU561,
XDB1, LCEUIO, controller, passenger equipment, real TX, V-test navigation or
unlock was used. REAL_FIELD_CAPTURE absent; CPU561_VALIDATED=false;
LCEUIO_VALIDATED=false; PHYSICALLY_PASSIVE=false/unproven;
LIVE_LCE_QUERY=false; REAL_LCE_COMPATIBLE not claimed;
LIVE_SERIAL_VALIDATED not claimed; PRODUCTION_READY not claimed.`

### LCE-R3A.0.2 — XDB1 serial-path evidence freeze

**COMPLETE — `EVIDENCE_FROZEN`; NO REAL-HARDWARE AUTHORIZATION.** The
[authoritative matrix](LCE_R3A_XDB1_EVIDENCE.md) now separates `DIRECTLY
CONFIRMED`, `STRONGLY SUPPORTED / HIGH-CONFIDENCE INFERENCE`, `UNKNOWN / NOT
DEMONSTRATED` and `OUT OF SCOPE` claims before any physical design is accepted.

KONE-origin evidence directly establishes an LCECPU561 RS-232 path, CPU561
XDB1's serial-port identity, the scoped LCE CPU cable's conductors 2/3/5,
LCEUIO's active unlock/communication role, the LOPCB-specific switch
distinction and a classic LCE Terminal 9600/8N1 context. It does not directly
establish a CPU561/XDB1-specific per-pin direction table. The conventional
pin-2 CPU-RX / pin-3 CPU-TX / pin-5 signal-ground reading therefore remains a
high-confidence inference, not a field wiring fact.

Useful unsolicited idle traffic and a universal CPU561 XDB1 baud rate remain
not demonstrated. A full requested interval with no nonempty userspace read now
derives `PassiveSilent`; it is valid, inconclusive evidence and cannot diagnose
wiring, baud, lock state, controller behavior or protocol shape. Early
EOF/HUP/error with no bytes remains `EndedWithoutPayload`, while setup and
artifact-integrity failures remain typed errors. This is derived from passive
artifact v2 and does not alter its serialized format.

### LCE-R3A.0.3 — Physical RX-only design contract

**DESIGN CONTRACT ESTABLISHED — `BENCH_VALIDATION_NOT_PERFORMED`.** The
[contract](LCE_R3A_PHYSICAL_RX_ONLY_DESIGN.md) defines one invariant: no host
data, modem-control or unintended power path may have intentional electrical
capability to drive the controller-side receive path. The physical boundary is
separate from the Linux backend, raw artifact, offline analysis and canonical
model, so a parser or software permission cannot create a transmit path.

The threat model covers host UART/USB TX, DTR/RTS, adapter initialization,
background probing, accidental writes, ground potential, unexpected power,
adapter/component/cable faults, connector orientation, pin-interpretation
error and future software regression. It defines only requirements and future
isolated bench evidence. It provides no schematic, component selection, pin
connection recipe, approved construction or live-elevator procedure.

**Hardened-path next stage:** `LCE-R3A.0.4 — ISOLATED BENCH VALIDATION`,
separately HUMAN-authorized and currently **NOT READY**. It remains mandatory
before any future `PHYSICALLY_PASSIVE` claim, but is no longer a prerequisite
for the lower-assurance software-RX-only R3A.1 path.

Closing validation passes format, locked warning-free workspace all-target
Clippy, 264 workspace tests with one expected ignored soak child, the exact
Rust/Cargo 1.85.0 locked all-target workspace check, the Linux example build,
all nine TUI scenarios and all four non-live Headless scenarios. Focused LCE
validation reports 51 unit tests, four Linux PTY integration tests and nine
compile-fail public-API regressions. Dependency files, passive artifact v2,
Core, Engine and authority are unchanged.

**Terminal boundary:** `HUMAN-CHECK — NO real /dev/tty* access, USB-RS232,
CPU561, XDB1, LCEUIO, controller, passenger equipment, controller or
site-network interaction, hardware TX, terminal query, baud probe, V-test
navigation or unlock was used. R3A.0.4 and R3A.1 were not started;
PHYSICALLY_PASSIVE remains false/unproven.`

### LCE-R3A software-RX-only field assurance path

**DESIGN CONTRACT ESTABLISHED — FIELD CAPTURE STILL HUMAN-PENDING.** The
[field contract](LCE_R3A_SOFTWARE_RX_ONLY_FIELD_PATH.md) records the deliberate
lower-assurance option for the first observational session. It preserves the
existing application boundary: explicit tty path, `O_RDONLY`, exclusive mode,
no serial write API, no modem-output API, no query/unlock/navigation and no
active fallback. It also states the residual risk truthfully: a normal RS-232
adapter may retain an electrical TX path, idle line-driver state and
driver/open/close side effects, so `PHYSICALLY_PASSIVE=false/unproven`.

The contract does not approve a cable or actual field session. Before R3A.1 a
HUMAN must still review the actual CPU561/XDB1-compatible connector/cable,
confirm a true RS-232 (not TTL-UART) adapter and exact tty identity, establish
process/service isolation, retain the reviewed capture policy, and explicitly
accept the software-only assurance level. Silence remains `PassiveSilent`;
nothing may respond to silence by transmitting.

**Current decision boundary:** the repository may now consider a separately
approved `LCE-R3A.1 — FIRST REAL SOFTWARE-RX-ONLY FIELD CAPTURE` without first
completing R3A.0.4. No real hardware access is authorized by this commit.

### LCE-R3A final pre-field software correctness

**COMPLETE — `PRE_FIELD_SOFTWARE_CORRECTNESS_COMPLETE`; R3A.1 remains
HUMAN_PENDING.** The
Linux-only example now requires the exact acknowledgements `--assurance
software-rx-only` and `--profile historical-9600-8n1`. Its `--plan` mode parses
the full normal configuration and reports the assurance boundary while doing
no session generation, output creation, tty open, ioctl, device enumeration,
service inspection, or host mutation. All six singleton options (`--assurance`,
`--profile`, `--device`, `--output`, `--duration-seconds`, and `--plan`) reject
a second occurrence immediately, so a later valid value cannot hide an earlier
contradictory one.

Real execution now states the evidence scope exactly:
`SOFTWARE_RX_ONLY=true`, `APPLICATION_PROTOCOL_TX_REQUESTED=false`,
`KERNEL_DRIVER_TX_FREE=false/unproven`,
`PHYSICALLY_PASSIVE=false/unproven`, and `REAL_LCE_COMPATIBLE=unproven`.
This says the application requested no controller protocol TX; it does not
claim kernel, line-discipline, USB-serial driver, or wire silence. Interrupted
`poll(2)` waits retry on the same monotonic interval and deadline; other poll
errors keep the existing bounded `ReadError` finalization. The EINTR branch is
kept direct rather than adding a poll abstraction or fragile process-signal
timing solely for test injection.

Create-new/no-overwrite semantics remain ahead of the tty open. A local guard
removes the reserved output after ordinary setup/acquisition/serialization/
write/sync failure and commits only after complete write plus `sync_all`.
SIGKILL, abort, kernel crash, and power loss remain outside that guarantee and
may leave an empty or partial file; artifact v2 parsing and integrity remain
authoritative. The acquisition backend, `PassiveSilent`, passive artifact v2,
R2 artifact v4, dependencies, Core, Engine, authority, and the stronger
R3A.0.3/R3A.0.4 path are unchanged.

PTY/synthetic regressions cover required and invalid assurance/profile values,
duplicates of every singleton option, absolute path and duration validation,
no-I/O plan behavior with a nonexistent absolute tty, no output creation in
plan mode, incomplete-output cleanup, no-overwrite preservation, and the
existing O_RDONLY/no-TX/no-echo/offline replay contract. A runner-level PTY
success test now covers parsing through fresh session, acquisition, finalized
artifact serialization, complete write, sync, commit, v2 parse/integrity
verification, exact synthetic RX, and absence of unexpected master-side bytes.
No real `/dev/tty*`, USB-RS232, CPU561, XDB1, LCEUIO, controller, passenger
equipment, or site network was accessed.

Closing validation passes format, locked warning-free workspace all-target
Clippy, 271 workspace tests with one expected ignored soak child, current
toolchain locked all-target check, the exact Rust/Cargo 1.85.0 locked all-target
check, 51 focused LCE unit tests, nine passive-runner/PTY integration tests,
two typed-session PTY tests, nine compile-fail no-TX API regressions, the Linux
example build, a manual no-I/O plan run, and diff/transport/dependency/artifact
audits.

**State:** `LCE PRE-FIELD SOFTWARE CORRECTNESS PASS COMPLETE — OFF-ELEVATOR
ADAPTER/PLATFORM VALIDATION NEXT; R3A.1 REAL FIELD CAPTURE HUMAN_PENDING / NOT
AUTHORIZED; SOFTWARE_RX_ONLY=true; APPLICATION_PROTOCOL_TX_REQUESTED=false;
KERNEL_DRIVER_TX_FREE=false/unproven; PHYSICALLY_PASSIVE=false/unproven;
REAL_LCE_COMPATIBLE=unproven.`


### LCE-R3A PL2303GT raw-USB off-elevator backend

**IMPLEMENTED AS AN OFF-ELEVATOR EXPERIMENT; REAL CONTROLLER USE REMAINS
HUMAN_PENDING / NOT AUTHORIZED.** The Linux example
`lce_pl2303_usb_rx_capture` provides a second acquisition path for the
already-observed CableCreation `067b:23c3 / bcdDevice 0305` PL2303GT when
Android/DroidSpaces exposes `/dev/bus/usb` but the Android kernel has no
`CONFIG_USB_SERIAL_PL2303` tty driver.

The path uses Linux usbfs directly and adds no new dependency. It validates
the raw USB device descriptor, claims interface 0 without detaching another
owner, reads current line coding, sets 9600/8N1 only if needed, verifies HXN
flow control is already NONE without modifying it, then performs bounded bulk
IN only on endpoint `0x83`. It does not use bulk OUT, DTR/RTS, BREAK, device
reset, endpoint reset, flow-control writes, discovery, baud scanning, terminal
navigation, unlock, or controller commands.

The assurance is deliberately named `pl2303-serial-payload-rx-only`, not
`USB_RX_ONLY`: usbfs requires an RW file descriptor and adapter line-coding
configuration may require a USB control-OUT request. Therefore
`SERIAL_PAYLOAD_TX_REQUESTED=false` while `PHYSICALLY_PASSIVE=false/unproven`
and `REAL_LCE_COMPATIBLE=unproven` remain explicit. The existing tty R3A
artifact/backend and the R3A.1 HUMAN gate are unchanged.

A real off-elevator execution on the current Android/DroidSpaces host completed
on 2026-11-25 against the loose CableCreation adapter at
`/dev/bus/usb/001/002`. The artifact reports `067b:23c3`,
`bcdDevice=0305`, verified interface/endpoint topology, unchanged
`9600/8N1` line coding before/after, HXN flow-control NONE, zero serial
payload TX, zero bulk-OUT use, zero modem-control/break/reset requests,
`DURATION_ELAPSED`, and `raw_bytes=0`. The stored SHA-256 exactly matched
an independent recomputation. Because line coding was already
`[0x80,0x25,0,0,0,0,8]`, the allowed `SET_LINE_CODING` control-OUT path was
not exercised in this run.

This closes the adapter/platform execution gate for this exact host/adapter
combination. It does **not** validate the DB9 electrical receive path, prove
physical passivity, establish unsolicited CPU561/XDB1 output, or authorize
controller connection.

**State:** `OFF-ELEVATOR PL2303GT USBFS ADAPTER/PLATFORM VALIDATION PASS —
DB9 PHYSICAL RX PATH UNVALIDATED; CPU561/XDB1 FIELD USE HUMAN_PENDING / NOT
AUTHORIZED.`

### LCE-R3A evidence consolidation and Android USBFS software-RX-only field runner

**SOFTWARE PREPARATION COMPLETE — REAL FIELD CAPTURE REMAINS HUMAN_PENDING /
NOT AUTHORIZED.**

The [authoritative XDB1 evidence record](LCE_R3A_XDB1_EVIDENCE.md) has been
independently re-verified and consolidated without upgrading unproven claims:

- KONE *LCEUIO Dongle User Manual* (`EDMS 884634en.A.2`, Global R & D / GSC,
  `© 2006 KONE Corporation`, reviewed via public mirror) directly confirms the
  LCE `6.X.X`+ 10,000-start UI lock, LCEUIO unlocking of both UI and CPU serial
  port (`6.7.18`+), Port A D9 on LCECPU40/LCECPU561/LOPCB (via cable or direct
  connector), Port B D9 for `LCETERM`, distinguishable LED communication/open/
  error states, and 200-use tool lockout requiring re-initialization. The
  unlock algorithm is not disclosed and remains unknown/out of scope.
- KONE `AM-11.65.040-USK` (2022, KCM831 with KDM drive) directly confirms that
  `XDB1` remained an active `Serial Port` resource on modern CPU561/KCM831
  systems (requiring disconnect during MoGUI use and reconnection afterward),
  without establishing pinout, baud rate, or protocol.
- KONE wiring drawing `51217204E01` Issue C (E00 position `375`, page 13/13
  and Connection 210 page 2.3) directly confirms `CPU (375)` `XDB1`, logical
  `Tx / Rx / GND`, and the `2 / 3 / 5` conductor family on `LCECPU XDB1`
  (independently corroborating the 2011 KONE CHN training material while keeping
  the 2011 straight-through/crossing provenance distinct). Because no reviewed
  OEM source explicitly labels `XDB1 pin 2 = CPU RX` and `XDB1 pin 3 = CPU TX`,
  exact CPU561 pin-2/pin-3 directions remain **STRONGLY SUPPORTED /
  HIGH-CONFIDENCE INFERENCE**.
- Later KONE LCEUIO instruction `AS-10.22.030` establishes
  `884633 — LCEUIO Reinitialisation Tool` as **OEM-REFERENCED** only; the
  actual `884633` document/program/protocol was not found and remains
  **UNKNOWN / OUT OF SCOPE**.
- Prolific PL2303GT data sheet (`DS-23181001` Rev. 0.4) directly confirms the
  built-in EIA/TIA-232F transceiver with 3 RS-232 drivers, 5 always-active
  RS-232 receivers, full UART RS-232 pins, and HW/SW flow control, concretely
  explaining why `SOFTWARE_RX_ONLY` does not imply `PHYSICALLY_PASSIVE` without
  claiming unstated startup/lifecycle voltages.
- Upstream `usb-serial-for-android` `ProlificSerialDriver` is documented as a
  general-purpose full-duplex architectural prior (not portrayed as defective)
  whose normal open/config/close operations (force-claim, FIFO purge/reset,
  `SET_CONTROL_LINE_STATE`, flow-control writes, `SET_LINE_CODING`, DTR/RTS,
  BREAK, bulk OUT) are deliberately omitted from LiftAssistant's custom Linux
  `usbfs` field runner.

The Android/DroidSpaces raw-USB path now cleanly separates the preserved
off-elevator validator (`lce_pl2303_usb_rx_capture`) from a dedicated strict
read-only field runner (`lce_pl2303_usb_software_rx_field_capture`) and a
portable offline artifact inspector (`lce_pl2303_usb_artifact_inspect`),
sharing low-level read-only `usbfs` and artifact-validation helpers without
adding any crate dependency or touching `crates/liftassistant-lce/src/*`:

- The field runner requires `--assurance software-rx-only`,
  `--profile historical-9600-8n1`, an explicit numeric `/dev/bus/usb/<bus>/<dev>`
  non-symlink character-device node (`O_NOFOLLOW | O_NOCTTY | O_CLOEXEC`,
  `S_IFCHR`, Linux `USB_DEVICE_MAJOR=189`), a create-new `--output`, and
  `--duration-seconds` in `1..=300`, rejecting duplicates of every singleton
  argument. `--plan` performs zero hardware I/O, generates no session ID, and
  creates no artifact.
- Field execution validates `067b:23c3 / bcdDevice=0305` and exact single
  interface 0 alt 0 + `0x81 / 0x02(unused) / 0x83` topology, claims interface 0
  without detaching or resetting (with lifetime-bound release before close),
  requires existing `9600/8N1` line coding and HXN `NONE` flow control (failing
  closed with **no `SET_LINE_CODING`** and **no configuration repair**), and
  starts the bounded duration clock and `CAPTURE_STARTED` only after preflight
  succeeds to perform bounded bulk-IN reads on `0x83`. Zero control-OUT,
  bulk-OUT, modem-control, BREAK, reset, detach, arbitrary-ioctl, baud-scan,
  discovery, reconnect, query, unlock, or active-fallback paths exist in the
  field runner.
- Field artifacts record `origin=FIELD_EVIDENCE_CANDIDATE`,
  `purpose=ANDROID_USBFS_SOFTWARE_RX_ONLY_FIELD_CAPTURE`, truthful raw-USB
  assurance `kernel_usb_stack_side_effect_free="false/unproven"` (avoiding
  mechanical copy of tty-specific `KERNEL_DRIVER_TX_FREE` where no kernel
  PL2303 tty driver is bound), `physical_passivity="false/unproven"`,
  `real_lce_compatibility="unproven"`, explicit inconclusive
  `outcome=PASSIVE_SILENT` on completed zero-byte duration, and canonical
  sorted-key SHA-256 verified offline (rejecting non-regular files before open,
  verifying SHA-256 before semantic checks, and rejecting forged limits or
  control-character injection) by `lce_pl2303_usb_artifact_inspect`.

Closing validation passes `cargo fmt --all -- --check`, warning-free locked
workspace all-target Clippy on active Rust 1.85.1 plus warning-free locked
`-p liftassistant-lce --all-targets` Clippy on Rust 1.97.1,
`cargo check --workspace --all-targets --locked` on current toolchain and exact
Rust 1.85.0 MSRV, `cargo build -p liftassistant-lce --examples --locked`,
285 passing workspace tests (1 expected ignored soak child), 91 passing focused
`liftassistant-lce` tests (51 unit, 9 passive tty/PTY, 14 PL2303 USBFS field/
artifact/inspector, 2 typed-session PTY, 5 off-elevator example, 1 inspector
CLI, 9 compile-fail no-TX API doc regressions), zero-I/O CLI `--plan` smokes,
and valid/tampered/forged offline inspector smokes. No real elevator,
CPU561/XDB1, or field USB device was opened; no dependencies or Core/Engine/
library transport surfaces changed. See
[`docs/LCE_R3A_PL2303_USBFS.md`](LCE_R3A_PL2303_USBFS.md) and
[`docs/LCE_R3A_SOFTWARE_RX_ONLY_FIELD_PATH.md`](LCE_R3A_SOFTWARE_RX_ONLY_FIELD_PATH.md).

**State:** `OFF-ELEVATOR PL2303GT VALIDATION ALREADY PASSED; ANDROID USBFS
SOFTWARE-RX-ONLY FIELD RUNNER & OFFLINE INSPECTOR READY; REAL FIELD CAPTURE
LCE-R3A.1 HUMAN_PENDING / NOT AUTHORIZED; PHYSICALLY_PASSIVE=false/unproven;
REAL_LCE_COMPATIBLE=unproven; CPU561_UNLOCK_STATE=unknown.`

### Operator Surface Foundation — Reconnect-safe Simulator ServeFloor Workflow

**COMPLETE (Simulator-only development slice).** This vertical slice connects
existing LiftAssistant canonical observations, Engine controlled-intent
admission (`PrincipalId`, `AuthorityGrant`, `IntentId`, receipt, reconciliation),
`VirtualController(SimRuntime)`, and the independent Flutter client into the
first real executable `ServeFloor` workflow without altering M7 authority or
recovery, freezing a public control schema, or touching RMF, LCE, HIL, or real
hardware.

Implemented behavior and invariants:

- **Isolated Simulator-only control surface (`sim-dev-server`):** added as an
  `[[example]]` target in `liftassistant-headless` consuming `liftassistant-sim`
  exclusively through `[dev-dependencies]` (keeping `liftassistant-headless`'s
  normal dependency tree free of `liftassistant-sim` and leaving
  `crates/liftassistant-headless/src/*` untouched). `/api/experimental/v0/snapshot`
  and `/api/experimental/v0/events` remain strictly read-only GET (405 on
  POST/PATCH). `/api/dev-sim/v0/*` (`capabilities`, `serve-floor/preview`,
  `serve-floor/submit`, `submissions/{submission_key}`) is disabled by default,
  requires explicit `--enable-dev-sim-control`, refuses non-loopback bind
  addresses, enforces 4 KiB request bounds and `deny_unknown_fields`, and
  returns `Cache-Control: no-store` with no wildcard CORS.
- **Single truth owner:** `liftassistant-engine` gained only side-effect-free
  read-only inspection (`PrincipalId::as_str`, `Engine::controlled_controller`,
  `Engine::active_intent`, and `Engine::preview_write_readiness`, which
  `Engine::write_readiness` delegates to). Engine remains the sole owner of
  controlled-intent admission, `IntentId`, receipt, reconciliation, and
  canonical Operational observations; `sim-dev-server` uses only a process-local
  development Principal (`dev-sim-operator`) and per-car Engine grants.
- **Submission correlation (`submission_key`) separate from `IntentId`:**
  Flutter mints a 128-bit random `submission_key` before any possible side
  effect. It stays outside `liftassistant-model`, `liftassistant-core`, and
  `liftassistant-engine`, mapping `submission_key -> admitted submission ->
  Engine IntentId`. Same key + identical `(car, floor)` is idempotent without
  creating a second `IntentId`; same key + different `(car, floor)` returns HTTP
  409 conflict; pre-side-effect rejections remain terminal rejected for that
  key; a fresh key + same `(car, floor)` is a new user submission evaluated by
  live Engine admission. Server memory is bounded (128 submission records) while
  preserving active Engine operations during eviction.
- **Reconnect and process-restart honesty without automatic resend:** transport
  or response loss after submit enters first-class `Unknown` (`response_lost`)
  with zero automatic resend. Within the same ephemeral `control_instance_id`
  lifetime, reconnect queries read-only
  `GET /api/dev-sim/v0/submissions/{submission_key}` to project latest Engine
  `IntentRecord` facts (`accepted`, `in_progress`, `completed`, `diverged`,
  `rejected`, `not_found`, `knowledge_unavailable`). Across a `sim-dev-server`
  restart, a mismatched `expected_instance_id` returns `knowledge_unavailable`
  (`control_process_restarted`) — and restarting without `--enable-dev-sim-control`
  (HTTP 404) transitions tracked state to `knowledge_unavailable`
  (`control_surface_unavailable`) — rather than claiming the request never
  happened or retaining stale active badges, and never automatically resends.
- **Backend-agnostic Flutter Operator workflow (`State + ServeFloor` only):**
  keeps `support`, `control_path_availability`, `authorization` (honestly
  `dev_process_local_grant`, never fabricated multi-user `authorized = true`),
  and advisory `eligible` / `WriteBlocker` distinct; populates target floors
  exclusively from Engine `ExecutionCapabilities`; enforces floor select ->
  advisory server preview -> transaction-bound review -> submit -> projected
  operation status; disables controls on configured-but-unavailable cars
  (preserving the A–H matrix and Auxiliary non-eligibility); omits control UI on
  normal read-only Hosts; and includes zero backend-specific Flutter switches,
  mode controls, or Setting/Parameter surfaces.

Validation: `cargo fmt --all -- --check`, warning-free locked workspace
all-target Clippy, 210 Rust workspace tests passing with 1 expected ignored test
(including 43 `liftassistant-engine` tests and 10 `sim-dev-server` unit/HTTP
tests including barrier-synchronized concurrent duplicate/conflict submits),
exact Rust/Cargo 1.85.0 locked all-target check, TUI/Headless scenarios
(`m2-call-lifecycle`, `m6a-write-adapter-profile`,
`headless-read-only-lifecycle`, `headless-experimental-read-model`), live
`liftassistant-cli snapshot` and HTTP 405/404/loopback proofs, `dart format`,
`dart analyze --fatal-infos` (0 issues), all 47 Flutter tests passing (including
real multi-process `sim-dev-server` + TCP fault-injected response-loss proxy +
process-restart and read-only 404 restart proofs, in-flight SSE query coalescing,
oversized response abort, and narrow `320x568` + `2.0x` text scaling), and
`flutter build web --no-web-resources-cdn` (including Wasm dry run).

**M7.1b — COMPLETE; HUMAN HIL/bench environment decision pending.** The
private gateway now distinguishes an explicit recovery UID/Principal from the
ordinary caller, exposes private inspection, durably retires an unresolved
operation only as outcome unknown, enters restart-stable `ResumptionRequired`,
and requires a second authorized decision with fresh compatible Operational
evidence, available command transport, an empty current RMF holder, the current
local control-domain lease and explicit residual-uncertainty acceptance. The
retirement fences the old ordinary grant; restart creates a normal fresh process
grant without skipping resumption. No Engine CallState/receipt semantics or
public read-only surface changed.

Durable state v2 keeps one unresolved or resumption-required operation, the
monotonic Intent watermark and 32 recent recovery audit records; v1 state is
read conservatively. Configuration/native mapping is rechecked, commissioning
requires current observed floor compatibility, and a local lock keyed by RMF
domain plus native lift fences the same control domain across different socket
paths. Queue overload atomically revokes Operational evidence before command
admission and recovers only on a fresh compatible payload. Focused validation
passes 30 RMF library tests, one gateway queue test and three
independent-process tests.

The final official-Hotel rerun killed the real gateway after `IntentId(1)` had
become correlated and recorded progress, then allowed Hotel to reach L2 and
clear the holder before starting an independent successor. The successor stayed
`RecoveryRequired` through repeated L2/stopped/empty-holder snapshots, and an
independent 14-second `/lift_requests` listener observed no resend. Missing and
ordinary Principals were rejected; authorized inspection preserved the same
identity, correlation and progress without claiming completion. Authorized
retirement recorded outcome unknown and entered `ResumptionRequired`; an
ordinary command remained blocked, and another process restart preserved that
gate. Resumption rejected an ordinary Principal and rejected a recovery
Principal that had not explicitly accepted residual uncertainty. Only current
complete Operational evidence, compatible commissioning, available transport,
the local control-domain lease, empty current holder, a fresh command grant and
explicit uncertainty acceptance restored `Ready`. The next request was
`IntentId(2)` with RMF holder `liftassistant-m7-2`; Hotel completed it naturally.

The first late-rerun attempt exposed a concrete defect before the successful
matrix: persisted progress plus a periodic target-floor snapshot could restore
Engine state and falsely clear the old operation after the backend holder had
already disappeared. The fix requires the successor to observe the exact old
holder before restoring persisted progress. A focused regression preserves the
negative case, and the successful rerun above confirms the gateway now leaves
that uncertainty for explicit operator handling.

Closing validation passed formatting, locked all-target Clippy with warnings
denied, 189 workspace tests with one expected ignored test, the actual
Rust/Cargo 1.85.0 all-target check, all nine TUI scenarios and all four non-live
Headless scenarios. Resource/dependency/public-surface/secret/diff audits pass.
Hosted [CI run 44709641539](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44709641539)
passed Stable and Rust 1.85 on the final code fix; the documentation closeout is
validated separately before handoff. The official image was pinned at
`sha256:601a6bb7c04d559fb9ec654d9b7a41650918990e35712036d836f072a6430db5`.
The rootless Hotel container did not exit on SIGTERM within 10 seconds and was
therefore killed by Podman during cleanup; the named container, image and test
temporary directories were removed without pruning or touching unrelated
resources.

### M6B.3, M6C.0 and M6C.1a evidence

The [M6B.3 live Sandbox run](M6B3_KONE_SANDBOX_VALIDATION.md#executed-live-sandbox-validation) completed the frozen A–K matrix with two bounded normal destination calls. All five official-inventory candidates passed read-only topology/actions audit. The deterministic ranking selected the only nine-lift group; its chosen normal route had three common eligible lifts. Exact group scope was sufficient.

The evidence establishes a semantic mismatch rather than a failed experiment. KONE accepted `group + source + destination` without a car selector and later exposed `allocated_lift_deck`; the observed Sandbox stream contained no field named `liftId`. LiftAssistant `Intent::ServeFloor` names a car before admission. Call A separated construction, socket send, successful action response, `being_served`, simulated position/door evidence and `served`. Official session resume returned `ok`/201, but the requested 30-second latest-state window produced no replay in the bounded observation; re-subscribing then produced `served`. Call B's immediate delete received an adjacent 201 acknowledgement, while no correlated typed cancellation or terminal event arrived in the bounded window. No call resubmission or idempotency claim was made.

Private Evidence v0 remains outside Git and passed credential/token-bearing URL/header scans. An earlier candidate-audit PTY attempt locally echoed the already supplied inputs before formal validation enabled terminal echo suppression; no credential value was committed or retained in Evidence v0. The final run used hidden standard input. No production KONE adapter, Core/public semantic change, write route, real installation, M7 work or production claim was introduced.

Closing local validation passed formatting, locked all-target Clippy, all 144 workspace tests with one expected ignored test, the actual Rust/Cargo 1.85.0 all-target check, nine TUI scenarios and four non-live headless scenarios. Secret-free hosted [CI run 44575372614](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44575372614) passed its Stable and Rust 1.85 jobs on the evidence commit.

M6B.3 is **HUMAN-ACCEPTED** as bounded validation evidence. Its result remains
`SEMANTIC_MISMATCH`: group-owned submission and late native allocation do not fit
the existing car-specific controlled-intent admission path. HUMAN acceptance did
not turn `allocated_lift_deck` into `CarId`, `served` into physical
`Reconciliation::Satisfied`, or delete acknowledgement into proven
cancellation.

The [M6C dispatch-ownership contract](M6C_DISPATCH_OWNERSHIP.md) freezes the
smallest additive response. Existing car-specific intents and per-car authority
stay unchanged. An internal external-owned path starts from `HallCall`/`CallId`,
remains pending after submission, requires separate dispatch-scope authority and
may assign a logical car only through explicit native identity mapping. M6C.1a
is limited to a deterministic in-memory proof through `Assigned(CarId)`; serving,
completion, receipt, cancellation, reconciliation, live KONE and M7 remain out
of scope.

M6C.1a adds a separate Engine-owned external-dispatch scope, sink and delivery
record without modifying `Intent` or `ControlledIntentSink`. A scope binds one
configured controller, explicit native-assignment-to-`CarId` mappings and one
current Principal-held grant. Revocation and replacement fence old grants. An
external call remains `Pending` after submission; only valid assignment evidence
from the configured controller advances it to `Assigned(CarId)`. Unknown mapping,
wrong controller/scope, duplicate, conflicting and terminal/retired assignment
cases are typed and non-destructive. External pending calls are excluded from
LiftAssistant retry dispatch, and car-specific runtime feedback cannot advance
them to `Serving` or `Completed`.

The ten focused tests cover all fourteen required contract regressions, including
unchanged LiftAssistant-owned `ServeFloor` behavior, no external Intent, pending
submission, mapped assignment, no implicit identity, idempotent duplicate,
preserved conflict, late terminal evidence, controller/authority fencing,
per-car/vendor non-authority and no assignment-to-completion promotion. Closing
local validation passed formatting, locked all-target Clippy, 153 workspace tests
with one expected ignored test, the exact Rust/Cargo 1.85.0 all-target check, all
nine TUI scenarios and all four non-live headless scenarios. Core/model/runtime
dependencies did not change; Engine gained no transport, wall clock, filesystem,
HTTP or vendor dependency. Secret-free hosted
[CI run 44600147449](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44600147449)
passed both Stable format/Clippy/test and Rust 1.85 jobs on the final code commit.

M6C.0 and M6C.1a subsequently passed that HUMAN review and authorized M6C.1b.

M1 Interactive Simulator is closed and human-accepted.

M4 is COMPLETE. M4.10 HUMAN-CHECK was accepted on 2026-11-17 after all four slices and the live-evidence-exposed dispatch regression passed review.

M5 and M6A remain complete within their read-only and virtual scopes. Second-family live validation remains `EXTERNAL_VALIDATION_PENDING`. M6B.1 was HUMAN-accepted on 2026-11-19 after the official Open-RMF Hotel simulation completed the frozen A-H semantic validation matrix without changing M6A public semantics or production write surfaces.

### M6B.2 completion audit

M6B.2 is COMPLETE and HUMAN-accepted. HUMAN accepted the result under the [M6B.2 CiA 417 / CANopen over Linux vcan validation contract](M6B2_CIA417_VCAN_VALIDATION.md), including the unmodified peer's encoding differences and the limits of wire-level correlation.

M6B.2 is limited to a version-pinned, source-backed protocol subset on a positively identified virtual CAN interface with an independent peer process. It does not authorize real CAN hardware, controller cabinets, OEM networks, passenger equipment, production write routes, or M7 work. Evidence v0 is an experimental validation artifact only; it is not a public schema or new infrastructure platform.

The four HUMAN-supplied CiA 417 2.0.0 PAS documents passed SHA-256 verification. The [Hall Call Up matrix](M6B2_CIA417_VCAN_VALIDATION.md#executed-hall-call-up-matrix) passed A–I against the pinned independent panel and Call Controller after two documented fixture encoding adjustments. The unmodified CANoopEnDemo negative control remains FAIL for D and has no validation as a CiA 417 2.0.0 reference. The [normative audit](M6B2_CIA417_VCAN_VALIDATION.md#pinned-peer-comparison) records that Part 3-1 Table 84 and Part 2 Table 11 give different request receiver mapping references. The tested Hall Call Up wire exchange carries neither a LiftAssistant operation ID nor an incarnation ID. Old-evidence fencing in this proof relies on harness/runtime provenance.

Closing validation passed formatting, locked all-target Clippy, 144 workspace tests, the exact Rust 1.85.0 workspace check, nine TUI scenarios and four non-live headless scenarios. [Hosted CI](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44487952786) passed Stable and Rust 1.85 on the implementation commit. The fixture introduced no product runtime changes. Real CAN, controllers, physical motion, passenger safety, OEM compatibility, conformance and production operation remain unverified. M7 and real hardware require separate HUMAN authorization.

### M6B.1 completion audit

- **External system and isolation.** The official ROS 2 Kilted Hotel image was pinned by digest and ran independently from the Rust probe. Both processes were confined to a temporary rootless Podman container on a gateway-free internal subnet. The probe verifies that isolation before it can publish. No real lift, controller, CAN interface, OEM endpoint or site network was contacted.
- **Lifecycle and physical evidence.** A Lift1 L1-to-L2 trip separated Engine admission, local publication, holder observation, accepted receipt and a later stopped-at-L2 physical outcome. Ten Engine retries did not resubmit. An identical transport republish produced no second trip. Accepted never implied Satisfied.
- **Stale state and restart.** A first Intent reached L2, its RMF holder was explicitly released, and the adapter began a new LiftAssistant source session. Replaying the old completion did not restore operational state. A different IntentId for L2 remained pending until a new holder produced a new closed-to-open door cycle. Separate proofs restarted before dispatch and after dispatch, withheld observations for 20 seconds while Hotel reached L3, then reconciled the original operation from new-session evidence without resubmission.
- **Failure and mapping.** Requesting L2 while fault-injecting an L3 native target produced explicit divergence. Hotel rejected a nonexistent floor in its own log but supplies no typed rejection receipt, so the operation stayed physically Pending and its delivery became Indeterminate at the adapter deadline. Lift1 maps explicitly to A and Lift2 to B; Lift2 is rejected by an adapter configured only for Lift1, with no implicit `CarId` creation.
- **Identity and authority.** Principal, grant and Intent identities remain Engine-owned. RMF lift names, holder strings, source clocks and message/session context remain adapter-local. Transport recreation and source-session restart do not grant authority, create a Principal, allocate a replacement Intent or imply physical completion. Core and Engine gained no RMF, ROS, network, wall-clock or filesystem dependency. The normal Host/API/CLI/Flutter surfaces remain read-only.
- **Software safety boundary.** Hotel supplied normal AGV semantics, not credible emergency behavior. A focused Engine regression proves OutOfService Operational state blocks controlled admission before submission; mapper regressions retain exceptional-mode distinctions. This is `SIMULATED SOFTWARE SEMANTICS ONLY`, not safety validation.
- **Negative evidence.** Some first RustDDS reader or writer generations did not see the peer even while the official topic existed. Bounded transport recreation recovered without changing the source session, authority or operation. This reinforces that discovery is not payload, acceptance or completion evidence. Intermediate harness assertions also exposed the need to release an RMF holder before testing a distinct same-floor lifecycle; those failures were not erased by the final passing run.
- **Validation.** Local gates passed: formatting; locked all-target workspace Clippy with warnings denied; 144 workspace tests; all nine TUI scenarios; four non-live headless scenarios; and the actual Rust/Cargo 1.85.0 all-target workspace check. Hosted [CI run 44438524440](https://github.com/LiftAssistant/LiftAssistant/actions/runs/44438524440) passed both stable format/Clippy/test and Rust 1.85 jobs on the implementation commit.
- **Limits.** Real elevator behavior, hardware, field safety, CAN/CANopen/CiA 417, KONE/LCI/OEM compatibility, production readiness, process-crash durability and certification remain NOT VERIFIED. No raw simulator log or temporary container state is part of the repository evidence.

### M6A completion audit

- **Identity and retry.** `CallId` identifies the hall call and `IntentId` identifies one lower operation. Ten same-ID retries send once. Changed intent or call binding conflicts even after terminal eviction. A retained result can be queried. An evicted request remains fenced. A newer request for one car leaves an unsubmitted request for a different car eligible when its observations recover.
- **Authority and readiness.** A controlled car needs an explicit controller and one current writer grant. Revocation and restore fence old grants. A controller connection or vendor holder is independent of the Principal. Current Operational evidence, acceptable mode and occupancy, availability, supported operation and configured execution floors gate execution. Lost Operational evidence blocks new work. Auxiliary evidence cannot complete an intent.
- **Receipt and physical outcome.** An Accepted receipt leaves reconciliation pending. A lost receipt can remain indeterminate while a fresh physical outcome settles the operation. A late uncertainty notification preserves a definitive receipt. Changed reported destinations do not change desired work. Wrong targets produce bounded divergence evidence. A still-queued same-floor intent cannot be settled by an unchanged idle snapshot.
- **Withdrawal and recovery.** A queued operation can be prevented by the supporting virtual controller. Unknown or underway execution stays conflict-fenced until evidence resolves it. Cancel and expiry do not fabricate a stop. A consume-and-restore checkpoint fences old grants and stale evidence and preserves unresolved identities. The matrix verifies both recovery by receipt lookup and observation-only recovery while the command link remains disconnected.
- **Bounds and failure isolation.** One unresolved intent per controlled car. The 1,024-operation churn retains 128 recent terminal outcomes in each of Engine and the virtual controller. A separate 1,024-call run leaves zero active calls after completion and retains 128 recent completions. A stalled car leaves another configured car eligible. Flight Recorder and its incident windows capture identity conflict, unexpected and inconsistent receipts, divergence, authority rejection and readiness loss. Detector replay reproduces the incident classifications, and the executable delivery scenario reproduces its Engine outcomes from fresh instances.
- **Dependencies and evidence.** Core depends on model only. Engine adds no clock, transport, hardware, filesystem or vendor dependency. The executable write-adapter profile validates typed `ServeFloor` and `ParkAt` against the virtual composition. Headless HTTP remains GET-only and has no simulated controller dependency. M6A introduces no external write interface or new infrastructure.

Validation on the closing implementation includes formatting, locked workspace Clippy, 143 passing workspace tests, the actual Rust 1.85.0 workspace check, nine TUI scenarios, and four non-live headless proofs. The separate-process HTTP/SSE soak also passed, including slow-peer shutdown and same-port restart. Official Hotel live proofs were not re-run. External correlation, hardware/sandbox behavior, and production process-crash durability remain outside this evidence.

## Validated baseline

M1 established and validated:

- canonical model types for cars, floors, motion, doors, modes, capabilities, calls, and intents;
- pure deterministic nearest-eligible-car dispatch;
- runtime trait and semantic runtime events;
- deterministic fixed-duration simulator stepping;
- simulated movement, arrival, and door-open state;
- interactive two-car/eight-floor TUI;
- valid hall-call boundary handling;
- pause/resume/single-step/reset/quit controls;
- bounded decision/runtime trace;
- deterministic in-memory replay;
- availability fallback with OutOfService cars;
- no-eligible-car behavior;
- terminal restoration on normal/error exit paths.

Automated validation at M1 close:
- `cargo fmt --all -- --check`: passed;
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed;
- `cargo test --workspace --locked`: 12 passed;
- Rust 1.85 all-target workspace check with committed lockfile: passed;
- PTY smoke checks passed.

Human validation on 2026-11-14:
- TUI launched and rendered correctly in Konsole;
- tested key-driven functions behaved as expected;
- M1 developer TUI accepted as the first usable version.

No remaining M1 HUMAN_PENDING item.

## M2 completion summary

M1 call handling was one-shot:

~~~text
HallCall
  -> immediate dispatch
  -> ServeFloor
  -> runtime target
~~~

M2.1 through M2.5 now provide persistent call identity/lifecycle, multiple pending calls without target replacement, runtime-feedback-driven serving/completion/reassignment, structured dispatch explanations, and explicit served-floor topology. M2 implementation and machine review are complete.

## M2.1 — Call identity and lifecycle

**Implemented.**

Introduce the smallest durable call model needed to represent active hall calls.

Target lifecycle:

~~~text
Pending
  -> Assigned(car)
  -> Serving(car)
  -> Completed
~~~

Requirements:
- perform a targeted prior-art check using `docs/PRIOR_ART.md` before finalizing lifecycle terminology;
- calls have stable identity;
- duplicate active floor+direction calls are not multiplied unnecessarily;
- lifecycle state is observable;
- keep semantics deterministic;
- do not introduce a generic workflow/state-machine framework.

Implemented behavior:
- deterministic `CallId` allocation starts at `#1` and is replay-stable;
- Core owns a persistent `CallRegistry` with `Pending`, `Assigned(car)`, `Serving(car)`, and `Completed` states;
- duplicate active floor+direction calls reuse the existing identity; a still-pending duplicate may retry assignment, while an assigned/serving duplicate is not resubmitted;
- completed calls remain distinguishable and a later same floor+direction request receives a new identity;
- the developer TUI observes Core call records and semantic call-state events;
- runtime feedback now advances successfully submitted calls through `Assigned`, `Serving`, and `Completed` as described in M2.3.

Targeted prior-art findings and the deliberate internal lifecycle divergence are recorded in `docs/PRIOR_ART.md`.

## M2.2 — Multiple pending calls

**Implemented.**

- multiple hall calls may coexist;
- one active trip must not be overwritten by a later call;
- idle eligible cars may take pending work;
- if no eligible idle car exists, the call stays pending;
- after service completion, pending work is reevaluated deterministically;
- keep dispatch policy intentionally simple before optimizing group control.

Implemented behavior:
- Pending calls are considered in deterministic `CallId` order;
- dispatch only selects Normal, capable cars without an active runtime target or an Assigned/Serving Core call;
- successful assignment immediately makes a car busy for later calls in the same scheduling pass;
- multiple calls coexist and excess work stays Pending without replacing either active target;
- availability changes trigger pending-work reevaluation;
- dispatch/no-eligible/intent trace events identify the relevant `CallId`;
- deterministic replay covers the `7F UP -> A`, `5F DOWN -> B`, `2F UP -> Pending` scenario.
- completion feedback releases the assignment and invokes the pending scheduler through M2.3.

## M2.3 — Runtime feedback drives lifecycle

**Implemented.**

Use semantic runtime feedback to advance call state rather than treating runtime events as display-only logs.

At minimum:
- accepted assignment becomes serving at an appropriate deterministic point;
- arrival/service completion marks the relevant call completed;
- replay verifies call lifecycle as well as physical car state.

Implemented behavior:
- `IntentAccepted(ServeFloor)` advances the matching Core call from Assigned to Serving;
- matching `Arrived(car, floor)` records Core-owned arrival evidence, including when door feedback arrives in a later event batch;
- `DoorStateChanged(Open)` completes only an arrived Serving call for that car;
- each completion immediately reevaluates Pending calls while still excluding cars whose Core calls remain Assigned/Serving;
- the three-call scenario deterministically completes #1, assigns #3 to newly released A, and later completes #3;
- replay verifies identical call identities, lifecycle events, assignments, Core state, and physical simulator state.

## M2.4 — Decision reasons / diagnostics

**Implemented.**

Evolve opaque `Option<Intent>`-style outcomes toward structured, explainable decisions without building a policy DSL.

Useful diagnostics include:
- selected car;
- eligibility/rejection reason;
- mode/capability constraints;
- deterministic distance/tie-break information;
- no-eligible-car reason.

Implemented behavior:
- Core returns a structured `DispatchDecision` rather than an opaque `Option<Intent>`;
- every car is reported in deterministic ID order with mode, semantic/runtime busy status, serve-floor capability availability, and distance;
- rejection reasons distinguish non-Normal mode, Busy, unavailable capabilities, and unsupported ServeFloor;
- successful selection identifies `OnlyEligible`, `Nearest`, or deterministic `CarIdTieBreak` basis;
- semantically occupied cars remain visible as rejected candidates instead of being filtered before evaluation;
- TUI trace and replay expose the structured candidate/selection results with their `CallId`;
- these explanations are intentionally distinct from equipment fault/alarm diagnostics, as recorded in `docs/PRIOR_ART.md`.

## M2.5 — Capability/configuration refinement

**Implemented.**

Only after the lifecycle path is working:
- reduce TUI-only hard-coded semantic assumptions where there is a demonstrated need;
- refine building topology/capability/configuration inputs;
- compare terminology and concepts with existing standards before freezing public semantics.

Any safety/authority-model change remains HUMAN-REVIEW.

Implemented behavior:
- model owns a canonical, sorted, duplicate-free, nonempty `BuildingTopology` of served floors;
- Core validates floor membership and terminal UP/DOWN availability from topology rather than TUI constants;
- TUI selection/rendering iterates configured floors, including non-contiguous floor sets;
- invalid call events distinguish unserved floors from unavailable terminal direction;
- reset and replay preserve and compare the same topology alongside semantic and physical state;
- runtime-provided per-car execution capabilities remain the dispatch input; no speculative building/door/capability DSL was introduced;
- the deliberate boundary from BACnet floor indexes and SAREF4LIFT service/space graphs is recorded in `docs/PRIOR_ART.md`.

## M2 completion review

**AUTO review complete.**

- Core owns call identity, lifecycle, arrival evidence, deterministic scheduling, and decision explanations;
- the TUI remains the only composition root and does not own semantic state;
- runtime feedback remains correct across event-batch boundaries rather than relying on simulator grouping;
- replay compares semantic events, Core state, topology, and physical simulator state;
- M2 added no crate, dependency, framework, public schema, or vendor branch;
- targeted prior-art findings and deliberate vocabulary/model divergences are recorded in `docs/PRIOR_ART.md`;
- formatting, all-target linting, 25 workspace tests, and PTY reference flows passed at the checkpoint.

**HUMAN_PENDING (non-blocking):** review M2 semantic architecture and terminology before any normative public schema is frozen. The implemented model remains internal and reversible, so independent internal bridge work may continue.

## M3.1 — Executable reference scenario and trace inspection

**Implemented.**

Implemented behavior:
- `cargo run -p liftassistant-tui -- --scenario m2-call-lifecycle` runs without a TTY through the existing App/Core/Runtime/Simulator composition;
- the built-in scenario submits `7F UP`, `5F DOWN`, and `2F UP`, then advances 13 explicit fixed steps;
- two fresh executions must match in semantic events, Core call state, topology, recorded commands, step count, and physical simulator state;
- the scenario also checks its expected outcome: all three calls completed, A open at 2F, and B open at 5F;
- output includes the complete semantic trace and final call/car state;
- unknown scenario names fail before terminal initialization;
- the representation remains internal Rust code: no scenario file format, public schema, new crate, or conformance/certification claim was introduced.

Validation: formatting, all-target linting, 27 workspace tests, and the real non-interactive scenario/help/list commands passed.

## M3.2 — Controlled simulator fault injection

**Implemented.**

Implemented behavior:
- `SimRuntime::reject_next_intent` deterministically rejects exactly one subsequent intent without changing car state or queuing acceptance feedback;
- the control is recorded/replayed as a simulator-only developer command and is not exposed as a Core semantic, equipment fault, alarm, or fault DSL;
- `cargo run -p liftassistant-tui -- --scenario intent-rejection-recovery` arms rejection, submits `7F UP`, observes the runtime error while call `#1` remains Pending, then retries the same active call identity and completes service;
- two executions must match, and the scenario checks exactly one injected error, duplicate reuse of `#1`, final completion, and A open at 7F;
- targeted BACnet, SAREF4LIFT, and Open-RMF review confirmed that this integration-path control must remain distinct from reported equipment fault semantics.

Validation: formatting, 29 workspace tests, both real non-interactive scenarios, and final all-target linting passed. The first all-target clippy attempt found one `useless_format` in the new CLI error path; it was corrected, and the subsequent all-target clippy run passed.

## M3 review checkpoint

**AUTO review complete.**

Review result:
- the scenario command was introduced only after the lifecycle path had a real non-interactive caller, and its two scenarios share execution/reporting without defining a file schema or new framework;
- each scenario checks two-run determinism and its own expected semantic/physical result, rather than treating identical wrong runs as success;
- simulator rejection is one-shot, state-preserving, recorded/replayable, and kept outside Core/runtime protocol semantics and equipment-fault vocabulary;
- Core, runtime contract, package/dependency boundaries, and interactive TUI behavior remain unchanged;
- generic multi-backend conformance machinery is deferred until a second backend exists;
- protocol mappings are deferred until a concrete recorded/read-only bridge supplies evidence;
- there is no conformance/certification claim and no HUMAN-REVIEW boundary was crossed.

## M4.1 — Native-semantic recorded/read-only runtime

**Implemented.**

Implemented behavior:
- `RecordedRuntime` is a second `ElevatorRuntime` implementation that plays in-memory native `RuntimeEvent` frames according to explicit elapsed durations;
- partial ticks preserve remaining frame time, and one tick may deterministically release every frame whose delay is covered;
- position/arrival/door observations update the backend's canonical observed car state;
- construction rejects events for unknown cars rather than silently manufacturing state;
- source-side observation coverage advertises position/door evidence, while the recorded feed exposes no `IntentSink` and supplies no execution capability to Engine;
- every submitted intent is rejected without changing state or disturbing later playback;
- `cargo run -p liftassistant-tui -- --scenario recorded-read-only-observation` runs the recording twice, checks identical batches/states, verifies the no-write boundary, and shows that frames release at 500 ms and 1000 ms but not at 250 ms or 999 ms;
- the recording is internal Rust data: no file schema, protocol mapping, network transport, hardware access, or write path was added.

Validation: formatting, final all-target linting, 34 workspace tests, and the real recorded/read-only command passed. The first all-target clippy attempt found the new playback loop could use `while let`; it was corrected before the final workspace gate.

## M4.2 — Recorded external-state mapping experiment

**Implemented with Open-RMF `LiftState`.**

Implemented behavior:
- the internal recorded input mirrors the relevant official Open-RMF `LiftState` fields without adding ROS/message dependencies;
- every string floor label requires explicit configuration, and reported current/destination floors must also appear in `available_floors`;
- lift name, stopped/open at-floor position, Fire/Offline mode, destination, available floors, source modes, and session identity are mapped/preserved;
- `DOOR_MOVING` is rejected because LiftAssistant distinguishes Opening from Closing;
- a closed door did not confirm the exact at-floor position required by the then-current `CarState`, so that complete-state mapping was rejected;
- `MOTION_UP`/`MOTION_DOWN` were rejected because a string `current_floor` did not provide the then-current model's continuous position; `MOTION_UNKNOWN` was also rejected;
- Human/AGV control modes are rejected rather than conflated with LiftAssistant operating modes; unsupported/unknown/emergency modes remain explicit errors;
- mapped observations feed the existing recorded/read-only runtime, which still rejects every intent;
- `cargo run -p liftassistant-tui -- --scenario rmf-recorded-read-only` verifies two identical mappings/playbacks, retained session context, final observed state, no-write behavior, and visible ambiguity errors;
- no live ROS/network connection, request publication, hardware I/O, public protocol schema, or write path was introduced.

Self-review evidence preserved: the first moving-state implementation mapped `MOTION_UP` plus `current_floor=L3` to an exact `3.0F` position. That fabricated precision was removed; moving states failed mapping until M4.9b added an explicit floor-level operational location. The review then applied the same rule to stopped/closed states, which do not confirm an exact continuous at-floor coordinate. A subsequent focused build also exposed and removed one unused import.

Validation: formatting, all-target linting, 39 workspace tests, and the real Open-RMF recorded/read-only command passed.

## M4 review checkpoint

**AUTO review complete — M4 recorded/read-only foundation implemented; broader M4 remains open.**

Review result:
- the native recorded runtime is a genuine second backend with explicit-time determinism, state validation, observation-only capabilities, and unconditional intent rejection;
- the Open-RMF experiment is adapter/runtime-side and does not leak source concepts into Core;
- no dependency, crate, file schema, live transport, middleware connection, protocol write, hardware access, or conformance claim was added;
- external `LiftState` evidence proves the current complete `CarState` cannot honestly represent common partial observations such as moving-with-floor-label-only, undirected door movement, or source-specific control modes;
- continuing to reject incomplete state is safe but makes this mapping foundation-only, not a generally usable Open-RMF backend;
- adding a partial/uncertain observation type would change the foundational model/runtime contract and must not be smuggled in as an adapter-local convenience;
- another recorded mapper would largely duplicate the same limitation without resolving that contract decision.

**RESOLVED BY HUMAN REVIEW (2026-11-16):** keep operational `CarState` complete and introduce a separate internal/reversible canonical partial-observation layer before operational-state resolution. Do not freeze this as a public schema yet. The approved implementation direction is specified in M4.3 below.

Environment evidence for later virtual CAN work:
- Linux has `ip`, but no vcan interface is present;
- `candump` and `cansend` are not installed;
- creating a kernel interface or installing system packages was not performed as part of this repository-only read-only scope;
- no controller capture, bench device, or documented controller API was supplied.

Remaining M4 work is therefore classified as:
- **foundation complete:** native recorded/read-only runtime and conservative recorded Open-RMF mapping;
- **resolved:** canonical partial-observation/runtime-boundary direction approved for internal/reversible M4.3 work;
- **external-input pending:** virtual CAN environment or recorded controller/protocol evidence;
- **not started:** live read-only transport, CiA 417/T/GSET mapping, HIL/bench integration, and any writes.

## Explicit non-goals in completed M2/M3 and current M4 work

- real passenger-elevator control;
- real CAN/CANopen/BACnet controller writes;
- complex group-control optimization;
- destination-control optimization;
- large policy/service-profile DSL;
- production web/mobile UI;
- Home Assistant integration;
- database/cloud infrastructure;
- plugin marketplace or plugin ABI;
- broad CI/coverage/fuzzing programs;
- certification/conformance claims;
- license selection without human review.

## Repository governance status

- `AGENTS.md` is the single authoritative agent guide.
- `agent.md` is a generic compatibility/navigation pointer only.
- `docs/PRIOR_ART.md` defines when external research is required and which established references to check.
- Project state is carried by repository documentation, not by vendor-specific agent files.
- Git commits should use the intended owner identity `Axiaobo7788`.


## M4 next plan — reviewed 2026-11-16

The current recorded/Open-RMF experiments have supplied enough evidence to move beyond the original all-in-one runtime contract.

### M4.3 — Canonical partial observation proof

**Implemented.**

Implemented behavior:

- complete operational `CarState` remains unchanged;
- the internal canonical `CarObservation` carries configured source identity, deterministic source sequence, car identity, and explicit position/motion/door/operating-mode evidence;
- floor-reference-only position, unknown motion, undirected door movement, unknown mode, and source-specific mode are represented without fabricating an exact position, door direction, or LiftAssistant operating mode;
- the deterministic resolver returns either a complete `CarState` or machine-readable unresolved fields; it does no history inference, probability, or source-specific reasoning;
- this slice initially promoted a stopped/open floor reference to an exact at-floor position; M4.9b later corrected that overstatement by preserving it as `CarLocation::Floor`;
- the Open-RMF mapper now produces canonical observations and separately retains raw current/destination labels, available/current source modes, and session identity;
- declared Open-RMF `MOTION_UNKNOWN` and Human/AGV/Emergency modes are valid partial evidence, while unrecognized enum values and invalid/unconfigured floor labels remain mapping errors;
- the real `rmf-recorded-read-only` scenario runs the mapper/resolver flow twice and checks the expected incomplete `L3 + UP + DOOR_MOVING` result, the resolved `L4 + STOPPED + OPEN` result, source-specific AGV-mode non-resolution, provenance/sequence, and the existing no-write boundary;
- the model remains internal/reversible: no generic quality/confidence/timestamp system, storage format, ROS dependency, live transport, or public schema was added.

Focused prior-art review rechecked the official Open-RMF `LiftState` definition and OPC UA `DataValue`. The implementation preserves the demonstrated source semantics and provenance distinction without copying OPC UA quality/timestamp machinery that has no current caller.

Validation: formatting, all-target linting, 43 workspace tests, and the real Open-RMF recorded/read-only scenario passed.

### M4.4 — Separate observation, intent, and simulation-driving contracts

**Implemented.**

Implemented behavior:

- the all-in-one `ElevatorRuntime` trait was replaced by separate read, intent, and driving responsibilities; the then-current resolved-state `ObservationSource` trait was later retired by M4.9d in favor of canonical update ingestion plus Engine-owned state;
- `IntentSink` accepts only LiftAssistant high-level `Intent`; no low-level motion, drive, door-force, or safety primitive was introduced;
- `SimulationDriver::advance(Duration)` owns explicit-time simulator/replay progression and is not required by observation sources or intent sinks in general;
- `SimRuntime` is an active deterministic simulator that emits canonical observation updates and implements intent plus driving behavior;
- `RecordedRuntime` emits canonical observation updates and implements replay driving only; the previous always-error `submit_intent` method and its `IntentSink` capability are gone;
- TUI composition imports only the contracts it actually uses, and recorded/Open-RMF scenarios exercise observation/replay without attempting a write;
- existing simulator replay, runtime feedback, timing, partial-observation resolution, and scenario behavior remain deterministic.

No async runtime, database, message bus, network protocol, IPC, plugin ABI, or new package was added.

Validation: formatting, all-target linting, 43 workspace tests, and all four executable developer scenarios passed.

### M4.5 — Extract the demonstrated Engine boundary

**Implemented.**

Implemented behavior:

- a focused `liftassistant-engine` crate now owns building topology, call registry/lifecycle, dispatch, pending scheduling, high-level intent submission/result handling, runtime-feedback transitions, and machine-readable `EngineEvent` output;
- Engine exposes canonical observation resolution through the existing deterministic resolver rather than making the TUI or source adapter decide operational truth; M4.9d later added Engine-owned assembly and operational state;
- Core remains deterministic and I/O-free; Engine depends on Core/model/runtime but not simulator, terminal UI, networking, storage, or wall-clock time;
- the TUI `App` retains only simulator instance/control, selection/pause/step state, bounded display trace, and replay input recording;
- interactive execution and non-interactive simulator scenarios now use the same Engine orchestration; the recorded Open-RMF scenario uses the same Engine resolution boundary;
- simulator-specific mode/rejection controls remain in the developer composition and do not leak into Engine events;
- one direct Engine test protects intent generation, Assigned/Serving/Completed lifecycle, and runtime-feedback processing, while all existing replay/scenario tests protect migration parity.

The sixth crate was justified by actual reuse across interactive, non-interactive, resolver, and subsequently demonstrated headless callers; no service framework or generic application platform was introduced.

Validation: formatting, final all-target linting, 44 workspace tests with the updated lockfile, and all four executable developer scenarios passed.

### M4.6 — Diagnostics substrate

**Implemented.**

Implemented behavior:

- Engine owns a count-bounded in-memory `FlightRecorder` over canonical observations and all machine-readable `EngineEvent` values, including calls, dispatch candidates/selections, generated intents, structured intent rejection, state transitions, and runtime feedback;
- diagnostic entries receive deterministic local sequence numbers and the recorder retains at most its configured live capacity;
- two deliberately narrow invariant detectors flag non-increasing observation sequence per source and runtime intent acceptance without a matching generated Engine intent;
- a rejected generated intent is removed from detector state, so a later retry/acceptance does not create a false unsolicited-acceptance anomaly;
- an anomaly freezes up to eight preceding/trigger entries plus two following entries in one of at most eight in-memory incident snapshots; trigger evidence is retained even when the live recorder capacity is smaller than the incident window;
- a frozen incident reruns the same deterministic detector, and the executable `diagnostic-incident-replay` scenario proves bounded live retention, complete after-window capture, matching replay anomaly, and two-run determinism;
- anomalies remain invariant evidence rather than equipment-fault, alarm, root-cause, or maintenance claims.

This slice adds no database, file format, cloud telemetry, ML, public diagnostic-code registry, or broad taxonomy.

Validation: formatting, all-target linting, 46 workspace tests, and all five executable developer scenarios passed.

### M4.7 — Headless/read-only production host proof

**Implemented.**

Implemented behavior:

- a focused `liftassistant-headless` binary is the first non-TUI Engine composition and depends only on Engine/model/runtime, not the TUI, simulator, transport, or an `IntentSink` implementation;
- its internal recorded feed exposes only canonical observations and has no submission/write method;
- lifecycle and readiness are distinct: the process starts `Starting/NotReady`, partial evidence remains `Synchronizing/NotReady`, sufficient complete evidence reaches `ReadyReadOnly/ReadOnly`, and a duplicate source sequence produces `Degraded/NotReady`;
- the host preserves the last resolved state for inspection after degradation but does not treat it as current readiness evidence;
- Engine observation resolution and structured diagnostics run in the headless process, and the sequence anomaly is the machine-readable degradation trigger rather than an equipment-fault or root-cause assertion;
- new incidents are detected by their monotonic diagnostic-entry sequence rather than retained incident count, so readiness remains revoked even after the bounded eight-incident retention queue starts replacing old incidents;
- the executable proof runs twice and checks identical lifecycle/readiness, state, diagnostic, and degradation results.

This is an internal/reversible host proof. It adds no async/service framework, IPC/network API, durable state, supervision, freshness/reconnect semantics, passenger-elevator write, deployment claim, certification claim, or stable public API.

Validation: formatting, all-target linting, 52 workspace tests with the updated lockfile, all five TUI scenarios, and the real headless lifecycle scenario passed.

### M4.8 — Second independent observation-source validation

**Implemented with recorded BACnet Lift-object properties.**

Official evidence: ASHRAE Addendum 135-2012aq defines the BACnet Lift object and the selected property semantics used by this experiment. It establishes required `Car_Position`, `Car_Moving_Direction`, `Car_Door_Status`, and `Out_Of_Service`; optional `Car_Mode` and `Next_Stopping_Floor`; universal-floor-number position; per-door arrays; and object decoupling when `Out_Of_Service=true`.

Implemented behavior:

- a focused internal typed projection represents only the decoded Lift properties used by the mapping experiment; it is not a BACnet object, packet, codec, transport, or public schema;
- explicit configuration maps BACnet universal floor numbers to LiftAssistant floors and derives the experiment topology; unconfigured positions/targets and missing door entries are structured errors;
- `Car_Position` remains `FloorReference` rather than fabricated continuous/exact position, and standard moving direction maps to known/unknown motion evidence;
- per-door `Car_Door_Status` is retained in source context; identical safely mapped statuses may aggregate, while disagreeing doors, `UNKNOWN`, and `LIMITED_OPENED` produce unknown aggregate door evidence;
- optional clearly equivalent modes map to existing internal modes, while absent/unknown and standard but non-equivalent modes remain unknown/source-specific instead of being guessed;
- BACnet object `Out_Of_Service=true` makes position, motion, door, mode, and target operational evidence unknown because the standard says the object is decoupled from the represented lift; it is deliberately not mapped to LiftAssistant `OperatingMode::OutOfService`;
- canonical `PositionEvidence::Unknown` and `DoorEvidence::Unknown` plus machine-readable resolver reasons were added to express these demonstrated gaps while keeping operational `CarState` complete;
- the executable `bacnet-recorded-read-only` scenario runs twice and proves partial movement, sufficient stopped/open resolution, object decoupling, mixed multi-door handling, provenance, source context, and the existing no-write runtime boundary.

This second independent source exercises different ambiguity than Open-RMF without freezing public semantics. No live BACnet device, discovery, network, packet fixture, property read/write, conformance claim, hardware path, or passenger-elevator authority was added.

Validation: formatting, all-target linting, 59 workspace tests, all six TUI scenarios, and the headless lifecycle scenario passed.

### Live read-only environment proof

**ACQUIRED — official Open-RMF Hotel simulation, 2026-11-17.**

- the official ROS 2 Kilted demo published `rmf_lift_msgs/msg/LiftState` on `/lift_states` for `Lift1` and `Lift2` through one source/publisher;
- unchanged complete snapshots arrived periodically at about 1 Hz per lift and interleaved at about 2 Hz overall;
- late subscription and observer restart recovered complete snapshots, and explicit source restart recovered both lifts;
- transport discovery alone did not prove payload delivery, and source process death did not immediately remove the DDS graph endpoint;
- `lift_time` reset with the simulation/source lifetime while RMF `session_id` remained empty, so neither becomes LiftAssistant `ObservationSessionId`;
- the test remained simulation-only and read-only: no LiftAssistant write path, request publication, real elevator, host ROS installation, or privileged interface was introduced.

This evidence removes the previous external-input gate for a bounded Open-RMF live adapter proof. It does not establish a production freshness timeout, deployment profile, write authority, or second live production source.

## Preserved production ideas

Longer-term production/debugging ideas are preserved in `docs/PRODUCTION_DESIGN_NOTES.md`. They are constraints/candidates, not a mandate to implement them all during M4.

The highest-priority future themes include observation quality/freshness, reconciliation, shadow debugging, incident capsules/replay, stable diagnostic codes, adapter validation profiles, sandboxing, semantic maturity/versioning, safe update/rollback, sanitized diagnostic bundles, and a community recorded-fixture corpus.


## M4 semantic-boundary audit — 2026-11-16

A cross-project/code audit after M4.8 found that the current read-only prototype is healthy enough to continue, but live adapters would expose four semantic ambiguities that should be corrected before M5 or any write-capable work.

### Finding A — reported destination is not the same as desired intent (resolved by M4.9a)

The pre-M4.9a `CarObservation.target: Option<Floor>` and `CarState.target: Option<Floor>` could not distinguish:

- source explicitly reports no destination;
- the source does not provide/know a destination;
- simulator/Engine has a desired target;
- an external controller reports a next stop/destination.

Core also treated `car.target.is_some()` as one busy signal. That was safe for the simulator but was not a reliable production interpretation of optional external state.

Open-RMF itself separates reported `LiftState.destination_floor` from requested `LiftRequest.destination_floor`; BACnet `Next_Stopping_Floor` is optional. Desired/reported state must therefore remain distinct.

### Finding B — one whole-car observation cannot represent live partial updates cleanly (resolved by M4.9c)

The pre-M4.9c model exposed only whole-car `CarObservation` snapshots. A live protocol may update only one property/frame at a time, so it could not distinguish:

- this update omitted a field / did not change it;
- the source explicitly reports that field as unknown.

This distinction matters for BACnet COV, CiA 417 PDOs, and other incremental streams. A later live source must not erase valid evidence merely because one message did not contain every field.

### Finding C — floor reference is not continuous position (resolved by M4.9b)

The pre-M4.9b resolver promoted `FloorReference(floor) + Stopped + DoorOpen` into `Position::at_floor(floor)`, which encoded an exact continuous coordinate.

The reviewed standards do not justify that precision in general: Open-RMF reports a floor label; BACnet `Car_Position` reports a universal floor number; CiA 417 defines a distinct car-position unit for measured physical position. Stopped/open may establish landing/floor presence, but not an exact continuous encoder coordinate.

### Finding D — Engine did not own operational state (resolved by M4.9d)

Before M4.9d, `Engine::resolve_observation` recorded and resolved evidence but did not retain the resulting operational state. Headless/TUI callers retained or queried state outside Engine, and dispatch read `car_states()` from the backend through the then-current `ObservationSource` trait.

M4.9d replaces that split path with canonical update ingestion, Engine-owned assembly/evidence/resolved state and capabilities, and Engine-owned dispatch/read views. The misleading resolved-state trait is removed; `IntentSink` remains independent.

## M4.9 — Observation semantics hardening

**IMPLEMENTED — M4.9a–M4.9d complete; HUMAN-CHECK accepted by the explicit M4.10 authorization on 2026-11-16.**

Work through these sub-slices in order. Keep all changes internal/reversible and run the prior-art gate before changing the model.

### M4.9a — Separate reported destination from desired/control state

**IMPLEMENTED.**

- canonical observation/state now carry tri-state `ReportedDestination::{Known, None, Unknown}`;
- Engine desired destinations remain in call/intent state, while the simulator keeps its execution target privately and reports destination separately;
- Core considers only explicit reported `None` eligible as idle evidence; reported `Unknown` remains conservatively busy, and Engine call occupancy remains independent;
- undocumented empty Open-RMF destination, absent BACnet `Next_Stopping_Floor`, and decoupled BACnet state map conservatively to `Unknown`; explicit `None` is used only where the source/runtime actually establishes no reported destination;
- regression coverage preserves all three reported states and proves that an Engine desire for 7F survives unknown reported next-stop state.

Validation: formatting, warning-free workspace clippy, all 62 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. No new blocker was found; the live read-only external-input blocker remains unchanged.

Do not design the future authority/lease model here.

### M4.9b — Correct location precision semantics

**IMPLEMENTED.**

- operational `CarState` now carries `CarLocation::Floor` or `CarLocation::Continuous` explicitly;
- any canonical floor reference can resolve as floor-level location when the other operational fields are sufficient, without fabricating a `floor_position`;
- simulator/native continuous observations retain `Position`, while arrival-only recorded evidence remains floor-level;
- dispatch uses discrete floor coordinates for floor-level location and the genuine coordinate for continuous location, preserving deterministic nearest-car behavior without a spatial graph.

Validation: formatting, all 63 workspace tests, focused Open-RMF/BACnet/recorded scenario inspection, and the M4.9a regressions pass. No new blocker was found; the live read-only external-input blocker remains unchanged.

### M4.9c — Add incremental observation assembly

**IMPLEMENTED.**

- `CarObservationUpdate` uses outer optional fields for omitted/not-updated values while existing evidence variants retain explicit unknown/unavailable semantics;
- `ObservationAssembler` merges updates deterministically per source and car without cross-source evidence mixing;
- each assembled field retains the provenance of the update that last supplied it, while a snapshot records the latest accepted update provenance;
- non-increasing sequence is rejected without mutating current evidence; M4.10b later scoped this source-global ordering to each explicit source session, and sequence remains ordering evidence rather than freshness;
- no persistence, clock/freshness policy, probability, history smoothing, or telemetry framework was added.

Validation: formatting, warning-free workspace clippy, all 66 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. Focused regressions cover omitted-vs-explicit-unknown merge, per-field provenance, rejection without mutation, and source isolation. No new blocker was found; the live read-only external-input blocker remains unchanged.

### M4.9d — Make Engine own resolved operational state

**IMPLEMENTED.**

- canonical `CarObservationUpdate` values enter Engine through one ingestion boundary;
- Engine owns incremental per-source/car evidence, resolved operational state, and capabilities used by dispatch and read-side clients;
- incomplete or unresolved evidence removes the affected resolved state instead of leaving a stale operational snapshot;
- dispatch reads only Engine-owned state/capabilities; its backend generic requires `IntentSink` alone and cannot provide state;
- the old resolved-state `ObservationSource` trait is removed, while `IntentSink` stays separate;
- simulator and recorded runtimes emit canonical updates; TUI, scenarios, and headless lifecycle read Engine state;
- arrival and door lifecycle events no longer bypass canonical observations to mutate the recorded operational view;
- runtime-event ordering is preserved: dispatch cannot see an adapter state update that appears later in the same event batch;
- diagnostics record canonical incremental updates, and deterministic replay plus the no-write read-only host remain intact.

Validation: formatting, warning-free workspace clippy, all 71 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. Open-RMF and BACnet both pass through the corrected Engine ingestion path. Focused regressions cover omitted-vs-explicit-unknown merge, stale-state invalidation, reported-vs-desired destination, floor-level-vs-continuous position, per-field provenance, source isolation, recorded-feed cross-source rejection, construction-time recorded-sequence rejection, lifecycle-event non-mutation, non-increasing sequence rejection, and event-order-visible dispatch. No new blocker was found; the live read-only external-input blocker remains unchanged.

## M4.10 — Source / Entity Binding & Observation Authority

**IMPLEMENTED — M4.10a–M4.10d complete; HUMAN-CHECK accepted on 2026-11-17.**

Observation authority in this milestone selects the configured observation stream that may become Engine operational truth. It does not grant command/write authority, change `IntentSink`, or establish failover.

### M4.10a — Explicit logical-car/source binding

**IMPLEMENTED.**

- Engine requires an explicit `(ObservationSourceId, CarId)` binding with `Operational` or `Auxiliary` role before accepting an observation;
- one source may bind multiple logical cars and one car may bind multiple sources, while at most one source may have the Operational role for a logical `CarId`;
- duplicate bindings and a second Operational source fail explicitly rather than selecting by registration or update order;
- `CarId` remains LiftAssistant logical car identity and `ObservationSourceId` remains configured feed identity; equal text does not imply a relationship;
- the Open-RMF mapper receives logical `CarId` explicitly and preserves native `lift_name` in source context. The executable fixture deliberately maps `rmf-lift-east` to logical car `lift-A`, proving name equality is not identity resolution;
- Simulator, recorded runtime, Open-RMF, BACnet, diagnostics, and headless composition roots install their observation bindings explicitly;
- this slice establishes the binding boundary only. Operational/Auxiliary state isolation, source-session lifecycle, and capability ownership remain the following M4.10 slices.

Validation: three focused binding regressions, focused Open-RMF mapper tests, all 74 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. M4.10a adds no public binding schema, configuration service, database, broker, transport, write authority, or failover policy.

### M4.10b — Explicit source sessions

**IMPLEMENTED.**

- canonical observation provenance includes an opaque `ObservationSessionId` separate from source identity and message sequence; the token has identity semantics only and no numeric ordering, freshness, or wall-clock meaning;
- Engine requires `begin_source_session(source, session)` before accepting bound observations and rejects updates when no session is active or when their session is not the active one;
- explicitly switching a source session removes that source's assembled evidence and resolved states and resets its sequence expectation; the transition reports the previous session and invalidated logical cars deterministically;
- an activated session becomes retired when replaced. Delayed updates from it are rejected, and a later lifecycle call cannot reactivate the retired token;
- ordering is source-global and session-local: `car A seq=1`, `car B seq=2`, `car A seq=3` is valid within one source session, and a new explicitly activated session may restart at `seq=1`;
- diagnostic sequence tracking uses `(source, session)`, so an explicit new session does not create a false non-increasing anomaly; observation and anomaly records now retain the session identity;
- Simulator, recorded runtime, Open-RMF, BACnet, diagnostics, and headless fixtures start deterministic internal sessions explicitly. Open-RMF `LiftState.session_id` remains source context and is not reused as the LiftAssistant adapter/session lifetime token;
- no sequence reset is interpreted as a restart, and no heartbeat, freshness, deadline, liveliness, quality, or automatic failover semantics were added.

Validation: focused session-restart and source-global ordering regressions, all 76 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. The restart regression proves `session A seq=100 -> explicit session B -> seq=1`, old evidence/state invalidation, delayed `session A seq=101` rejection, retired-session non-reactivation, and continued same-session non-increasing rejection.

### M4.10c — Operational vs Auxiliary state ownership

**IMPLEMENTED.**

- Engine now maintains a unique operational state map keyed only by logical `CarId`, plus a separate per-source state/evidence view for inspection;
- `car_states()`, Core dispatch, and readiness-relevant headless state consume only the configured Operational binding. Multiple sources reporting one car cannot create duplicate operational entries;
- bound Auxiliary observations still assemble, resolve, and enter the Flight Recorder with source, session, sequence, logical car, and binding role context, while remaining excluded from operational state and dispatch;
- complete but contradictory Auxiliary state cannot change dispatch selection, overwrite authority state, or become an automatic backup;
- when Operational evidence becomes incomplete or unresolved, its logical car leaves the operational view even if a complete Auxiliary state exists. No per-field or whole-state fusion occurs;
- restarting an Auxiliary source clears only its own evidence/source state and preserves healthy authority state; restarting an Operational source invalidates that car's operational state;
- headless lifecycle follows the same boundary: Operational session reset revokes `ReadyReadOnly` until the new session supplies complete state, while an Auxiliary sequence anomaly remains visible in diagnostics/events without revoking healthy operational readiness;
- no automatic promotion, failover, disagreement alarm, timestamp comparison, equipment-fault inference, or write authority was introduced.

Validation: focused uniqueness/dispatch isolation and no-fusion regressions, focused headless Operational-reset and Auxiliary-anomaly regressions, all 80 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass.

### M4.10d — Capability ownership cleanup

**IMPLEMENTED.**

- the former mixed `Capabilities` type is replaced by Core-facing `ExecutionCapabilities`, containing only the current high-level `serve_floor` and `park` execution abilities;
- Engine owns execution capability by logical `CarId`, and Core dispatch accepts only that execution-capability map;
- source observation coverage no longer masquerades as execution capability. RecordedRuntime keeps its demonstrated position/door `ObservationCoverage` locally in the source/adapter layer and does not write false execution capability into Engine;
- Simulator exposes execution capability explicitly for composition, while the TUI reads the Engine-owned execution view;
- an Auxiliary read-only source cannot remove or disable the logical car's configured execution capability, and observation authority still grants no `IntentSink` or write authority;
- Simulator checks `ServeFloor` and `ParkAt` against their independent execution capability rather than reusing the serve-floor flag;
- no observation-coverage negotiation, write-authority model, principal, lease, quality score, or adapter capability framework was introduced.

Validation: the dispatch capability regressions, per-intent Simulator capability regression, recorded source-boundary regression, and authority/dispatch isolation regression pass with the split types; all 81 workspace tests pass.

## M4.10 completion review

**PASS — HUMAN-CHECK accepted on 2026-11-17.**

- `CarId` remains LiftAssistant logical car identity; source-native identities remain adapter context and require explicit mapping;
- every accepted observation requires explicit source/car binding and an explicitly active opaque source session;
- each logical car has at most one Operational observation authority and exactly one operational state entry when that authority has complete resolvable evidence;
- Auxiliary evidence remains inspectable and diagnostic but cannot enter dispatch truth, fill authority gaps, trigger failover, or revoke healthy authority readiness merely because it has an anomaly;
- source restart invalidates that source's evidence/state, resets session-local ordering, and cannot be inferred from sequence values or reversed by delayed retired-session data;
- execution capability is independent from observation coverage and authority; `IntentSink` remains unchanged and no write ownership was added;
- no field fusion, automatic source failover, freshness/liveliness deadline, cross-source disagreement alarm, public binding schema, configuration service, transport, or M5 implementation was added.

Final validation at this checkpoint: formatting, warning-free workspace clippy, all 81 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass after the durable architecture/memory documentation update.

Accepted slice results:

- M4.10a explicit logical-car/source binding: PASS;
- M4.10b explicit source sessions: PASS;
- M4.10c Operational/Auxiliary authority isolation: PASS;
- M4.10d execution-capability ownership: PASS.

## M4 closeout and M5 entry

**M4 COMPLETE; M5 READY.**

All M4 exit gates are now satisfied:

1. M4.9 observation semantic hardening is complete;
2. M4.10 binding, session, authority isolation, and capability ownership are complete and human-accepted;
3. recorded Open-RMF and BACnet mappings still pass through the corrected canonical Engine path;
4. official Open-RMF live read-only evidence exists for the next bounded live slice;
5. live idle evidence corrected Core's overly broad destination-based Busy policy.

The Busy policy now treats a stopped car reporting its current floor as destination as idle unless Engine owns an Assigned/Serving call. A different known destination, motion, an unknown destination, or Engine call occupancy remains conservatively busy. The official `LiftState`/`LiftRequest` separation and live Hotel idle snapshots support this narrow correction without introducing an activity/occupancy framework.

Closeout validation: formatting, warning-free all-target workspace clippy, all 84 workspace tests, all six TUI scenarios, and the headless read-only lifecycle scenario pass. The recorded Open-RMF and BACnet mappings, M4.10 regressions, and live-evidence Busy regressions are included in that gate.

## M5 execution queue

### M5.1a — Rust-native ROS 2 transport compatibility proof

**IMPLEMENTED.**

The bounded proof succeeded without changing the workspace or host toolchain:

- `ros2-client` 0.8.2 declares Rust 1.82 and resolved to RustDDS 0.11.8, which declares Rust 1.73, preserving the workspace Rust 1.85 MSRV;
- an adapter-local `serde` wire type matching the official `rmf_lift_msgs/msg/LiftState` field order decoded real Kilted payloads without the experimental message generator;
- a BestEffort, Volatile, KeepLast reader received complete `Lift1` and `Lift2` snapshots from the official Hotel `/lift_states` publisher through host-side RustDDS;
- a Reliable reader was discovered by the ROS graph but received no payload during the bounded window, so discovery was again insufficient evidence and the proven live reader profile is BestEffort;
- no system ROS installation, write publisher, generic adapter framework, sidecar protocol, host middleware change, or project-wide MSRV bump was introduced.

The proof used the official rootless Kilted image at digest `sha256:601a6bb7c04d559fb9ec654d9b7a41650918990e35712036d836f072a6430db5`. Temporary proof source and raw output remain outside the repository.

### M5.1b — RMF-owned live subscription and canonical ingestion

**IMPLEMENTED.**

The M5.1a payload proof reproduced the official Hotel source's steady-state `current_mode=MODE_AGV`. Open-RMF defines `MODE_AGV` and `MODE_HUMAN` as RMF interaction/control modes, while the same field may also report exceptional lift states such as fire or offline. They therefore remain source-specific evidence by default and are not globally redefined as LiftAssistant operating modes.

The approved resolution keeps operational `CarState` completeness and the existing Resolver unchanged. An RMF adapter may use an explicit, per-configured-source mapping policy to promote `MODE_AGV` and/or `MODE_HUMAN` to `OperatingMode::Normal` only when that source/site configuration deliberately asserts that the RMF interaction mode represents ordinary LiftAssistant service availability for that integration. This is an adapter-side projection, not a universal equivalence.

Required boundaries:

- the default remains conservative: without an explicit source-local projection, `MODE_AGV`/`MODE_HUMAN` remain `OperatingModeEvidence::SourceSpecific` and the operational state stays unresolved;
- the policy is opt-in per configured RMF source, not a global default and not inferred from `available_modes`, source names, payload history, or convenience;
- raw `current_mode`, `available_modes`, and RMF session context remain preserved as source context even when a configured projection supplies canonical `OperatingMode::Normal` evidence;
- `MODE_FIRE` continues to map to `FireService`, `MODE_OFFLINE` to `OutOfService`, and `MODE_UNKNOWN` remains unknown; `MODE_EMERGENCY` remains source-specific/unresolved unless separately reviewed;
- this approval does not authorize arbitrary RMF-mode mappings to `Independent`, `Inspection`, or other canonical modes;
- the official Hotel simulation may explicitly opt in to `MODE_AGV -> Normal` for its live validation profile, but that test configuration must not become a production default;
- do not weaken Resolver completeness, bypass canonical `CarObservationUpdate`, or add a generic mode-mapping framework.

M5.1b implementation should introduce only the smallest RMF-owned configuration/type required by this policy, share the existing RMF semantic mapper between recorded and live paths, keep ROS/RMF dependencies out of model/Core/Engine, use explicit native `lift_name` to logical `CarId` mapping and existing binding/session semantics, and prove the configured/default mode paths with focused regressions.

#### M5.1b-1 — Explicit RMF interaction-mode projection

**IMPLEMENTED.**

- the RMF-specific mapper owns a deliberately narrow `RmfInteractionModeProjection` with independent explicit opt-ins for AGV-as-Normal and HUMAN-as-Normal;
- the existing `map_rmf_lift_state` entry point remains conservative, while the explicit projection entry point shares the same floor, motion, door, destination, exceptional-mode, and source-context mapping logic;
- default AGV/HUMAN evidence remains source-specific and unresolved, while an otherwise complete explicitly projected observation resolves with `OperatingMode::Normal`;
- FIRE, OFFLINE, UNKNOWN, and EMERGENCY retain their approved mappings regardless of interaction projection;
- raw current mode and available source modes remain preserved, and applying a projection for one configured source does not change another source's conservative policy.

Focused RMF regressions and the complete workspace gate pass: formatting, warning-free all-target clippy, and all 86 workspace tests. The slice changes no canonical type, Resolver completeness, source/session/authority semantics, or write boundary.

#### M5.1b-2 — RMF-owned live subscription and Engine ingestion

**IMPLEMENTED.**

Implemented behavior and evidence:

- a concrete `liftassistant-rmf` package owns the shared recorded/live semantic mapper, explicit native `lift_name` bindings, adapter session/source-global sequence, and Rust-native `/lift_states` subscriber; ROS 2/RustDDS dependencies do not enter model, Core, or Engine ownership;
- `Lift1 -> A` and `Lift2 -> B` are explicit configuration in the Hotel proof; an unconfigured native name is rejected even when its text matches a logical `CarId`;
- the adapter's opaque `ObservationSessionId` is independent of RMF control `session_id` and `lift_time`, and restarting the adapter resets its source-global sequence only after an explicit Engine session transition;
- Headless readiness requires complete Engine-owned operational state for every configured Operational car rather than becoming ready after the first car resolves;
- the official Hotel source produced two operational cars and `ReadyReadOnly`; an explicit session transition invalidated both old states, a delayed old-session update was rejected, and the restarted source restored both cars under a new session starting at sequence 1;
- an independent simulation-only request moved `Lift1` to `L2`; the subscription observed moving and undirected door-moving evidence followed by stopped/open resolved state at `L2` while preserving raw RMF mode context;
- `liftassistant-rmf` contains no publisher, `LiftRequest`, or `IntentSink`, so observation authority grants no write authority.

The validated transport profile remains BestEffort, Volatile, KeepLast. The live proof used the official rootless Kilted Hotel image at the M5.1a digest, then removed only its named test container and image. The official simulation did not exit within Podman's ten-second SIGTERM window during restarts/cleanup and required SIGKILL; this is preserved as external lifecycle evidence, not reclassified as an elevator fault or a LiftAssistant adapter failure.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 91 workspace tests, all six TUI scenarios, the headless recorded lifecycle scenario, dependency/source pollution checks, and the official live two-lift/restart/movement proof pass.

### M5.2 — Source Lifecycle / Freshness / Health

**IMPLEMENTED.**

Implemented behavior and evidence:

- Engine now accepts an explicit invalidation action scoped to the currently active source/session. It deterministically removes assembled evidence, per-source resolved state, and Operational state contributed by that source while retaining the active session and sequence watermark;
- a stale event carrying an old session token is rejected and cannot revoke a newer active session; duplicate/non-increasing same-session data remains rejected after invalidation, while a genuinely newer complete update may rebuild state;
- invalidation is recorded in the bounded Flight Recorder with source/session/car context but is not an anomaly, equipment fault, root cause, or maintenance action;
- the internal host tracks transport/discovery evidence, payload activity, source-session activity, per-car observation availability, and Engine readiness separately. Discovery/subscriber creation without payload cannot make the host ready;
- the RMF adapter owns an explicit nonzero maximum-payload-silence policy with no default. The timer runs outside Core and only arms after that subscription has received payload, so initial DDS discovery delay cannot be misclassified as stale data-plane activity;
- Operational staleness changes `ReadyReadOnly -> Synchronizing/NotReady` and removes current operational truth. Auxiliary staleness remains visible without changing healthy Operational readiness, promoting authority, fusing fields, or failing over;
- official Hotel validation used an explicitly configured 3000 ms source policy: one continuous subscriber established two-car readiness, source silence revoked both operational states, and source recovery restored both cars under the same adapter session with source-global sequences continuing from 63/64.

Negative evidence retained: the first live attempt armed the timer on creation of a second reader and falsely declared stale during DDS discovery despite a healthy publisher. The implementation now distinguishes pre-payload Awaiting from post-payload Stale and the corrected continuous-subscription proof passes. A cold official-simulation start also had no `/lift_states` publisher during its initial asset-download window and an adjacent fleet adapter failed independently; container/process existence was not accepted as payload readiness.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 98 workspace tests, all six TUI scenarios, the headless recorded lifecycle scenario, missing-policy rejection, Core wall-clock isolation, RMF write-boundary checks, and the official live stale/recovery proof pass. The named Podman container and image were removed after validation; no global prune was used.

### M5.3 — Production Read-only Host

**IMPLEMENTED.**

Implemented behavior and evidence:

- `liftassistant-headless --run-rmf-read-only` is a real long-running composition using the existing RMF subscriber/mapper, canonical update path, Engine state, health/readiness supervision, and stale invalidation;
- its internal CLI requires an explicit ROS domain, source identity, nonzero source-specific silence setting, at least one configured floor, explicit `native lift_name = logical CarId : Operational/Auxiliary` bindings, and optional source-local AGV/HUMAN projections. Missing freshness, duplicate native identity, and an Auxiliary-only host are rejected before transport starts;
- the host creates an opaque ingestion-lifetime source session from host process context. RMF `session_id`, `lift_time`, and observation sequence never become that session token;
- the process reports `Starting/NotReady`, `Synchronizing/NotReady`, and `ReadyReadOnly/ReadOnly` changes. On payload stale or transport/mapping failure it revokes current source truth before reconnecting or exiting;
- after stale invalidation it reconnects under the same adapter lifetime/session, keeps source-global sequence ordering, and requires sufficient new canonical evidence before readiness returns;
- SIGINT/SIGTERM use cooperative flags. Shutdown supervision is independent of freshness and is checked both on a short host-control interval and after every payload, so no-publisher startup and high-rate payload flow cannot prevent graceful exit;
- the composition contains no RMF publisher, `LiftRequest`, `IntentSink`, plugin/config framework, database, daemon protocol, or stable public API.

Live official Hotel validation with explicit `Lift1 -> A` and `Lift2 -> B` Operational bindings reached `Starting -> Synchronizing -> ReadyReadOnly`, then handled SIGTERM with a successful graceful exit. A second run on a domain with no publisher also exited successfully from `Starting/NotReady` before any payload, proving shutdown is not dependent on discovery or data flow.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 100 workspace tests, all six TUI scenarios, the headless lifecycle scenario, invalid production-config rejection, dependency/write-boundary checks, the official live production composition, and the no-publisher shutdown path pass. The named Podman container and image were removed; no global prune was used.

### M5.4 — Production Diagnostics

**IMPLEMENTED.**

Implemented behavior and evidence:

- the headless composition now owns a fixed-capacity host diagnostic recorder with monotonic internal sequence numbers; eviction never reuses a sequence;
- private machine-readable identities and explicit layers distinguish Transport subscriber/discovery/failure evidence, Source session/stale evidence, Mapping rejection, Observation incomplete/unresolved/resolved/rejected evidence, and Engine readiness transitions;
- applicable entries preserve `ObservationSourceId`, `ObservationSessionId`, logical `CarId`, Operational/Auxiliary role, and source-native entity context. Auxiliary acceptance/rejection remains visible while a healthy Operational authority stays ready;
- the production RMF host emits the retained typed entries as line-oriented operator/developer diagnostics while the existing Engine Flight Recorder continues to retain canonical observations, Engine events, invalidations, and invariant anomalies;
- connect/receive errors, unconfigured or invalid RMF mapping, topology mismatch, payload stale, resolution loss, readiness change, and recovery are no longer collapsed into one health boolean or one generic fault. None is labelled an elevator fault, root cause, maintenance action, or public/stable diagnostic registry;
- runtime validation exposed that DDS port arithmetic panics for domain 233. Targeted official ROS 2 review confirmed the possible DDS-backed range is 0 through 232; both CLI parsing and the RMF transport boundary now reject larger values before RustDDS construction. The original panic is retained as negative evidence rather than erased by the corrected run;
- a no-publisher production run on domain 231 emitted distinct `readiness.changed`, `source.session-activated`, and `transport.subscriber-created` records, then exited cleanly on SIGINT. Focused tests exercise all five diagnostic layers, source/session/car/role/native context, bounded retention, Engine evidence coexistence, and Auxiliary isolation.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 103 workspace tests, all six TUI scenarios, the headless lifecycle scenario, no-publisher typed-diagnostic/SIGINT runtime, invalid-domain regression, canonical dependency/wall-clock isolation, and read-only write-boundary checks pass. No Podman resources were created for this slice, and the prior RMF validation resources remain absent.

### M5.5 — Incident Capsule / Deterministic Replay

**IMPLEMENTED.**

Implemented behavior and evidence:

- the existing headless host now records an independent fixed-capacity window of explicit observation bindings and ordered `begin source session`, canonical observation update, and explicit source-invalidation actions; when long-running ingestion evicts actions from that bounded window, pre-window active-session, assembled per-car evidence, and invalidation sequence-watermark state are emitted as explicit preamble actions within the capsule action limit rather than inferring lifecycle from sequence values or recording wall-clock delays;
- `liftassistant.incident-capsule/1` is a private serde/JSON wire layer owned only by headless. It converts current canonical values without adding serde/wire dependencies to model, Core, Engine, or RMF semantics;
- each capsule contains a producer/version, served-floor topology, explicit source/car/role bindings, bounded ordered actions, a typed deterministic trigger, and expected lifecycle/readiness. File input is capped at 1 MiB and internal collection counts are bounded;
- capsule validation rejects unknown versions, duplicate topology/binding data, conflicting operational authorities, unbound actions, invalid active-session invalidation, and any observation window that lacks a preceding explicit source-session action. Replay never guesses a restart or activates a session from payload sequence/timestamps;
- replay creates a fresh `ReadOnlyHost`/Engine, rebuilds bindings, explicitly performs recorded session transitions, replays observations and invalidations, then requires the typed trigger and final lifecycle/readiness to match;
- the executable `headless-incident-capsule-replay` proof covers initial readiness, payload-stale invalidation, same-session recovery, explicit session B reset, incomplete resolution, readiness recovery, and a final duplicate-sequence anomaly. Two captures produce identical JSON; a separate process reads the temporary file and reproduces `observation.sequence-not-increasing`; the file is then removed;
- production RMF configuration may opt into one create-new `--incident-capsule-out <path>`. The first payload-stale trigger freezes a replayable capsule; existing files are never overwritten and later stale cycles do not produce an unbounded archive;
- the format remains internal/versioned/experimental. There is no database, background uploader, public schema, coredump claim, root-cause inference, equipment-fault claim, or write path.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 106 workspace tests, all six TUI scenarios, the headless lifecycle scenario, the fresh-process capsule scenario, capsule round-trip/version/stale-capture regressions, dependency/wall-clock/write-boundary checks, temporary-artifact cleanup, and Podman-absence checks pass.

### M5.6 — Sanitization / Community Fixture Path

**IMPLEMENTED.**

Implemented behavior and evidence:

- `--sanitize-incident-capsule <private> <candidate>` reads but never mutates the private capsule and writes a distinct create-new candidate only after both private and candidate replay pass;
- the private `deterministic-pseudonymization/1` profile maps sorted source identities to stable `source-NNN`, preserves per-source session lifetimes through stable `session-NNN`, maps shared logical cars consistently to `car-NNN`, and remaps sorted topology floors to `1..N`;
- floor references and reported destinations use the same floor map. Exact continuous positions preserve their offset from the remapped nearest floor instead of retaining the original site floor coordinate;
- binding roles, source-to-car relationships, one source's session structure, source-global sequences, omitted-vs-unknown evidence, action ordering, invalidations, trigger kind, and expected lifecycle/readiness remain intact. Candidate replay must reproduce the same deterministic trigger;
- every candidate embeds `profile=deterministic-pseudonymization/1` and `manual_review_required=true`. Already-sanitized candidates are rejected from silent re-sanitization;
- the executable `headless-sanitized-capsule-replay` proof performs sanitization in a separate process, verifies that private identifiers are absent from the candidate, checks the source capsule remains byte-identical, replays the written candidate, reports the manual-review gate, and removes both temporary artifacts;
- no artifact is uploaded, published, added to a fixture corpus, or called perfectly/security-certified anonymized. The candidate remains internal/experimental until a human reviews it.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 107 workspace tests, all six TUI scenarios, all three non-live headless scenarios, dependency/wall-clock/write-boundary checks, private/candidate temporary-artifact cleanup, and Podman-absence checks pass.

### M5.7 — Adapter Validation Profiles

**IMPLEMENTED.**

Implemented behavior and evidence:

- the developer-only `adapter-validation-profiles` executable scenario runs the same fixed checklist against the concrete Open-RMF observation adapter and the existing recorded BACnet Lift mapper; it introduces no adapter trait, registry, public schema, plugin boundary, or canonical domain type;
- both profiles verify explicit native-to-logical identity, mandatory Engine binding, explicit source-session activation, source-global/session-local sequence, ambiguity as present canonical evidence rather than omission, restart invalidation and old-session rejection, unique Engine-owned operational state, and an observation-only path with no write action;
- the RMF profile proves one source maps `Lift1` and `Lift2` to distinct logical cars, rejects logical-CarId text as an unconfigured native lift, separates RMF `session_id` from the adapter SourceSession, preserves door-moving/empty-destination/source-specific-mode ambiguity, and resets its sequence only under an explicit new adapter session;
- the BACnet profile proves `Object_Name` remains source context while the caller supplies the logical CarId, rejects unconfigured universal floors, preserves multi-door disagreement as `DoorEvidence::Unknown`, and exercises the same Engine binding/session/restart path across two logical cars;
- evidence scope remains explicit in machine-executable output: RMF is backed by the official live Hotel proof plus recorded regression, while BACnet is recorded mapping only and has no supplied live production endpoint;
- two runs produce an identical report. The output says these are internal engineering checks and not certification; no family is called certified, conformant, safety-validated, or live when that evidence does not exist.

Validation: focused warning-free TUI clippy, all 22 TUI tests, deterministic execution of the new profile scenario, warning-free workspace all-target clippy, all 109 then-current workspace tests, all seven TUI scenarios, all three non-live headless scenarios, dependency/write-boundary checks, diff/whitespace review, and Podman-absence checks pass.

### M5.8 — Second Production Source Family

**COMPLETE — HUMAN ACCEPTED AT THE ARCHITECTURE-VALIDATION BOUNDARY.**

Implemented behavior and evidence:

- a headless test-only dependency reuses the existing recorded BACnet Lift mapper; the normal production dependency tree remains Engine/model/RMF/runtime plus host support and still contains neither `liftassistant-sim` nor a BACnet stack;
- real mapped BACnet canonical evidence now drives the protocol-neutral `ReadOnlyHost` from explicit binding/session through `ReadyReadOnly`, explicit payload-stale invalidation, `Synchronizing/NotReady`, newer same-session recovery, ambiguous multi-door resolution loss, explicit source-session restart, sequence restart, and delayed old-session rejection;
- an actual unconfigured universal-floor mapping error enters the Mapping diagnostic layer with source/session/native-object context. Resolved, unresolved, stale, readiness, and inactive-session events retain the corresponding generic source/session/car/role context without becoming elevator faults;
- a BACnet-origin stale incident capsule replays in a fresh host, passes the same deterministic pseudonymization/manual-review path, removes the private source/session/car identifiers, and reproduces the same trigger after sanitization;
- source-specific BACnet semantics remain outside Engine: `Object_Name` stays native context, universal floors require configured mapping, and disagreeing car-door entries remain `DoorEvidence::Unknown` rather than being fused or guessed;
- M5.7's executable checklist and this host-level check therefore cover adapter mapping, canonical ownership, runtime health, diagnostics, incident replay, and sanitization with a second independent family. They do not implement or claim BACnet transport, COV/liveliness semantics, discovery, live freshness timing, controller compatibility, writes, conformance, certification, or second live production-source validation.

Validation: the focused recorded-BACnet headless test, `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 110 workspace tests, all seven TUI scenarios, all three non-live headless scenarios, normal-dependency-tree isolation, canonical dependency/wall-clock/write-boundary checks, diff/whitespace review, temporary-artifact cleanup, and empty Podman container/image inventories pass.

External validation pending: no live BACnet Lift endpoint, sanitized real BACnet capture, documented controller API, CiA 417/SocketCAN evidence, or other supplied second-family production input is available. Inventing packets, scanning networks, installing privileged interfaces, or promoting recorded evidence to a live claim remains forbidden. HUMAN accepted that this external live-validation item does not block M5.9; no BACnet-live, production-ready, or multi-protocol-production claim is implied.

### M5.9a — Pure Experimental Read-model Projection

**IMPLEMENTED.**

Implemented behavior and evidence:

- an API-boundary-owned `ExperimentalReadModel` projects existing `ReadOnlyHost`/Engine facts without deriving serde on canonical model, Core, Engine, runtime, or adapter types and without serializing `HostEvent`, `EngineEvent`, ingestion errors, or Rust `Debug` output;
- JSON carries `api_version=experimental/v0`, host-local monotonic revision, lifecycle/readiness, sorted operational cars, source/session/transport/payload/availability state, binding roles, and the already bounded recent host diagnostic identities/context;
- tagged wire representations preserve floor-reference versus continuous location and Known/None/Unknown reported destinations. Motion direction, door state, operating mode, source-session activity, binding role, and observation availability remain explicit rather than inferred or collapsed;
- revision begins at 1 for each new Host process, advances with projected host changes, is independent of an observation sequence fixture of 99, and has no persistence, database, session, or canonical-model meaning;
- the executable `headless-experimental-read-model` scenario emits and inspects one complete JSON projection without opening a socket. No score, confidence, estimate, universal health value, generic message bus, client SDK, or stable/public API claim was added.

Validation: focused projection tests, warning-free headless all-target clippy, `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 113 workspace tests, the pure projection executable scenario, canonical serde/dependency checks, and diff/whitespace review pass.

### M5.9b — Experimental HTTP Snapshot

**IMPLEMENTED.**

Implemented behavior and evidence:

- axum 0.8 and Tokio 1 are dependencies only of `liftassistant-headless`; the workspace Rust 1.85 resolver selected compatible axum 0.8.9/Tokio 1.54.1 without changing MSRV or rewriting the synchronous RMF host;
- `GET /api/experimental/v0/snapshot` returns one complete `ExperimentalReadModel` as JSON with `Cache-Control: no-store`; no canonical/internal structure is serialized directly;
- the router defines only a GET route. POST is rejected with HTTP 405, unknown paths remain absent, and the response contains no wildcard or implicit CORS header;
- the server is disabled unless the explicit developer fixture command is invoked. It accepts an explicit socket address, uses no implicit `0.0.0.0`, has no authentication/TLS/RBAC fiction, and exits cooperatively on SIGINT/SIGTERM;
- a real child server process listened on `127.0.0.1`, an independent `curl` process fetched and parsed the response, verified version/readiness/revision/car state and `no-store`, observed POST 405 and no CORS, then terminated the server cleanly;
- a real-loopback focused regression also exercises the listener and route without handler mocking. Client or HTTP failure cannot mutate Engine truth because the boundary owns only an immutable projected snapshot.

Validation: real-listener focused test, process-level server plus independent `curl` JSON proof, `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 114 workspace tests, explicit read-only route and dependency/MSRV isolation checks, and diff/whitespace review pass.

### M5.9c — SSE Current-state Stream

**IMPLEMENTED.**

Implemented behavior and evidence:

- `GET /api/experimental/v0/events` returns `text/event-stream`; every `snapshot` event contains one complete `ExperimentalReadModel`, beginning promptly with the current value and continuing when host-local read-model revision advances;
- a Tokio watch channel provides one bounded latest value rather than a per-client history queue. Slow consumers may coalesce intermediate revisions and recover from the newest complete state; the stream makes no every-event, durable-cursor, backlog, replay, or exactly-once promise;
- reconnecting starts a new subscription and immediately receives the then-current complete snapshot. `Last-Event-ID`, cursor persistence, and resume-from-revision behavior were deliberately not added;
- transport keepalive exists only to maintain the HTTP connection. Client presence, disconnection, backpressure, and keepalive do not enter source freshness, Engine readiness, diagnostics, Flight Recorder, or Incident Capsule behavior;
- focused real-listener tests prove initial delivery, change push without client polling, a burst of coalesced revisions, latest-value observation by a deliberately slow receiver, and reconnect recovery. A separate child-server plus independent `curl` proof observed an initial snapshot, a pushed newer revision, and the same latest revision after reconnect;
- HTTP/Tokio dependencies remain confined to `liftassistant-headless`, no write route or CORS policy was added, and the developer fixture remains disabled unless invoked explicitly.

Validation: focused SSE and snapshot listener tests, process-level child server plus independent `curl` streaming/reconnect proof, `cargo fmt --all -- --check`, and warning-free headless all-target clippy pass.

### M5.9d — Production Host Integration

**IMPLEMENTED.**

Implemented behavior and evidence:

- the real long-running RMF read-only composition accepts optional `--api-listen <ip:port>`; omission leaves the API fully disabled, and invalid/duplicate addresses fail configuration explicitly;
- an explicit non-loopback bind is allowed but emits a clear `experimental unauthenticated read-only API` warning. No implicit `0.0.0.0`, authentication/TLS/RBAC fiction, wildcard CORS, or write endpoint was added;
- HTTP serving runs in its own headless-boundary thread and consumes only complete projected models. Binding failure fails the explicitly requested startup, while later server/client failure can only emit an API warning and cannot mutate Engine, source health, operational truth, or readiness;
- every real host mutation path publishes the latest projection: subscriber creation, discovery/mapping outcome, canonical ingestion, transport failure, and stale invalidation. Unchanged revisions are ignored and the SSE boundary retains only the newest complete value;
- the server shares cooperative SIGINT/SIGTERM shutdown without converting the existing RMF composition to Tokio. HTTP dependencies remain absent from model, Core, Engine, runtime, and RMF adapter crates;
- a real production-host process with no RMF publisher exposed the explicitly configured loopback API, served `Synchronizing/NotReady` snapshot and SSE state from the actual Host, retained no CORS header, then exited successfully on SIGTERM with its API listener gone. The API-disabled default is also covered by configuration regression.

Validation: production configuration tests, warning-free focused headless all-target clippy, real production Host plus independent `curl` process proof, cooperative shutdown/resource cleanup checks, and diff/whitespace review pass.

### M5.9 — Experimental Read-only API

**IMPLEMENTED — M5.9a through M5.9d complete.**

The bounded API exits are satisfied: snapshot and SSE work across real process boundaries, state changes are pushed without client polling, complete latest-value snapshots permit reconnect recovery without unbounded history, serving is disabled by default, client/server concerns cannot alter Engine truth, and no write/CORS/canonical/protocol-specific/stable-public boundary was introduced.

### M5.10 — Independent External CLI Client

**IMPLEMENTED — MANDATORY HUMAN-CHECK BOUNDARY REACHED.**

Implemented behavior and evidence:

- new `liftassistant-cli` is a separate executable crate with direct dependencies only on a blocking HTTP client and serde/JSON. It has no dependency on LiftAssistant model, Core, Engine, runtime, RMF, simulator, TUI, or headless crates and cannot instantiate or read Host memory;
- `snapshot <http://host:port>` requests and validates one `experimental/v0` JSON snapshot. `watch <http://host:port>` continuously consumes complete SSE `snapshot` events, with an optional positive `--max-snapshots` bound for deterministic automation;
- its deliberately local parser and text renderer display revision, lifecycle/readiness, operational cars, source/session/transport/payload/observation summary, and recent diagnostic identity/context. Unsupported API versions, non-HTTP or path-bearing base URLs, HTTP failures, wrong content types, invalid JSON, and premature stream end fail explicitly;
- no SDK crate, schema generation, OpenAPI client, generic client framework, FRB, WebUI, Flutter assumption, write path, reconnect backlog, or stable/public compatibility claim was introduced;
- process proof 1 ran the real long-running RMF Host on an otherwise idle ROS domain and an independent CLI process fetched its actual `Synchronizing/NotReady` state plus active source session, then the Host shut down cooperatively;
- process proof 2 ran the independent headless API fixture and independent CLI `watch` process; the client received and rendered the initial complete car state plus a pushed newer diagnostic revision without polling. All proof processes, listeners, and temporary artifacts were cleaned.

Validation: three focused CLI parser/renderer/SSE tests, `cargo fmt --all -- --check`, warning-free workspace all-target clippy, all 119 workspace tests, all seven TUI scenarios, all four non-live headless scenarios, process-level production Host plus independent CLI snapshot proof, process-level Host fixture plus independent CLI multi-snapshot SSE proof, dependency-isolation inspection, and cleanup checks pass. Cargo selected reqwest 0.12.28 and its transitive graph at the highest versions compatible with the workspace Rust 1.85 policy; the workspace MSRV was not changed.

### M5.11 — LiftAssistant Client

**IMPLEMENTED — MANDATORY HUMAN-CHECK BOUNDARY REACHED.**

Implemented behavior and evidence:

- `client/` (`liftassistant_client`) is an independent Flutter graphical client targeting Android, Linux, and Web with zero Cargo/FFI/crate dependency on LiftAssistant model, Core, Engine, runtime, RMF, simulator, TUI, or headless internals;
- clean four-layer client architecture (`HostTransport` -> `ExperimentalV0Decoder` -> `ClientController`/`ClientState` -> adaptive Flutter UI) shares API models, strict validation, SSE framing, synchronization/reconnect state, and UI across all three platforms, using conditional imports only where native `dart:io` `HttpClient` streaming differs from browser `dart:js_interop` `fetch` + `ReadableStreamDefaultReader` + `AbortController`;
- synchronization is strictly complete-snapshot centric (`GET /api/experimental/v0/snapshot` followed by `GET /api/experimental/v0/events` SSE `event: snapshot` replacement) with bounded exponential-backoff reconnect across both snapshot and SSE-attach failures, immediate manual reconnect, inactivity watchdog over SSE keepalives, non-following HTTP 3xx redirect enforcement, bounded snapshot body and SSE event payload reads, non-live marking of retained snapshots during disconnection, clearing of prior Host state when switching endpoints, acceptance of smaller revisions across Host restarts, and explicit `UnsupportedApiVersionException` / `MalformedReadModelException` reporting (even alongside retained snapshots) without field guessing;
- UI preserves LiftAssistant semantic boundaries without inventing backend truth: discrete `FloorLocation` versus genuine `ContinuousLocation`, `ReportedDestination` (`Known`/`None`/`Unknown`) as external source evidence rather than desired target or call assignment, `Operational` versus `Auxiliary` binding authority (with explicit non-failover semantics), six distinct health dimensions (client link, Host lifecycle, Host readiness, source session, transport discovery, payload activity, and per-car observation availability), and recent diagnostics as machine-readable Host evidence rather than equipment-fault or repair assertions;
- strictly read-only: exposes zero call, target, park, door, mode, or protocol write controls or endpoints;
- real persistent SSE client integration exposed a latent bug in `liftassistant-headless` (`crates/liftassistant-headless/src/http_api.rs`): `--serve-experimental-snapshot-fixture` dropped its last `watch::Sender` after its 300 ms update (prematurely closing SSE streams), while cooperative shutdown waited indefinitely on active SSE connections until clients closed sockets. Fixed in a standalone commit by keeping a shutdown-bounded relay watch channel inside `http_api::serve`, covered by a focused Rust regression test;
- **CLIENT API PRESSURE / Architecture Pressure recorded (no speculative backend rewrite performed):**
  1. *Browser Same-Origin vs unauthenticated no-wildcard-CORS Host API*: `liftassistant-headless` rightly omits wildcard `Access-Control-Allow-Origin` on unauthenticated plain HTTP. Direct cross-origin browser requests are therefore blocked by browser Same-Origin Policy; Web deployments currently require same-origin hosting/reverse proxying (verified in Chrome) until explicit origin configuration and/or authenticated TLS deployment semantics are reviewed.
  2. *Plain-HTTP cleartext boundary on mobile OS policies*: Android API 28+ blocks cleartext HTTP by default; `AndroidManifest.xml` explicitly enables `usesCleartextTraffic="true"` for the M5.11 local/LAN `experimental/v0` scope without claiming TLS or authentication.
  3. *Projected topology / unresolved reason detail*: when `operational_cars` is empty (for example `Starting`/`Synchronizing`), `experimental/v0` intentionally projects per-car availability (`awaiting`/`incomplete`/`unresolved`/`revoked`) and diagnostic IDs (`observation.unresolved`, `mapping.rejected`) without served-floor topology metadata or human-formatted diagnostic prose; M5.11 needs neither to satisfy read-only operational visibility, so no additive DTO expansion was introduced.

Platform build and runtime validation against real `liftassistant-headless`:

- **Linux desktop (`VALIDATED — BUILD + REAL HOST RUNTIME`)**: `flutter build linux --release` succeeded; native GTK release binary launched before Host startup (survived offline), auto-connected to `--serve-experimental-snapshot-fixture`, received live pushed SSE revision, survived Host `SIGTERM`, and auto-reconnected across Host restart/revision reset to `--run-rmf-read-only --api-listen ...`.
- **Web (`VALIDATED — JS & WASM BUILDS + REAL CHROME + REAL HOST RUNTIME`)**: both `flutter build web --no-web-resources-cdn` and `flutter build web --wasm --no-web-resources-cdn` succeeded; real `/usr/bin/google-chrome-stable` booted both JS and `skwasm`/`main.dart.wasm` bundles via a same-origin static/API reverse proxy, rejected 302 redirects without contacting redirect targets, survived initial 502 while Host was offline, auto-connected and held a steady `fetch` `ReadableStream` SSE connection without polling, survived Host stop, and reconnected across Host restart/revision reset to `--run-rmf-read-only`.
- **Android (`VALIDATED — DEBUG/RELEASE APK BUILD + REAL ANDROID EMULATOR + REAL HOST RUNTIME`)**: `flutter build apk --debug` and `flutter build apk --release` succeeded; booted `Medium_Phone_API_36.1` (Android API 36.1), installed APK via `adb`, verified cleartext HTTP routing (`http://10.0.2.2:<port>` and `adb reverse` loopback) while Host was offline, live SSE snapshot push from `--serve-experimental-snapshot-fixture`, process survival across Host stop, and automatic reconnect across Host restart/revision reset to `--run-rmf-read-only`.

Validation: `cargo fmt --all -- --check`, warning-free workspace all-target `cargo clippy`, all 126 Rust workspace tests, `dart analyze --fatal-infos` (zero issues), all 28 Flutter VM tests plus 21 Chrome-platform tests, and real process-level runtime proofs on Linux, Web (Chrome JS & Wasm), and Android Emulator pass. All test processes, listeners, temporary Chrome profiles, and Android emulator instances were cleaned up.

The M5.11 first-version checkpoint was accepted for backend progression on 2026-11-18. Its three-platform evidence applies to the validated client, Host and test environment.

### M5.12 — HA/BMS Observation Integration

**DEFERRED / CONDITIONAL.** Outside the M5 completion gate.

### M5.13 — Failure / Soak Matrix

**IMPLEMENTED.** Corrections A–F and the failure/soak matrix rerun passed.

- **Rust 1.85.0:** The actual compiler initially rejected let chains in the existing workspace. Equivalent 1.85-compatible conditions restore a passing local `cargo check --workspace --all-targets --locked`. The CI workflow now runs that command with Rust 1.85.0 alongside its existing stable job.
- **Source/session and data plane:** The synthetic matrix passed 32 rounds each at 4 cars / 2 sources, 32 / 8 and 128 / 16. Interleaved cars preserve source-global order across same-session staleness and sequence restart across explicit session changes. Late retired observations leave current evidence unchanged. Existing Host policy records Operational late samples as degradation until a valid current-session update. Conflicting healthy Auxiliary evidence neither fills missing Operational door evidence nor keeps a stale Operational source ready. Transport failure is diagnostic evidence; explicit invalidation revokes operational state while preserving the active session and discovery evidence. The compacted stale capsule replayed at each scale.
- **Retention finding (original matrix).** At 1,024 activations, the already-fixed Flight Recorder detector retained one active watermark and the former retired-identity ledger grew to 1,023 entries. Correction A supersedes that ledger and transfers the uniqueness contract to the ingestion-lifecycle owner.
- **Correction A.** The Host now obtains 128 random bits from the system RNG for each ingestion lifetime. Engine fences on the current token and retains one active slot per source. The 2,048-activation regression verifies active state and detector cardinality and fences delayed samples. The bounded Capsule validation rejects reused begin tokens.
- **Corrections B–D.** RMF supervises arrival deadlines per configured car on payloads and idle ticks, alongside feed-wide silence. A bound car can lose evidence while its sibling and source session stay active. Newer samples rebuild under one source-global watermark. Unconfigured lifts are diagnosed and ignored, while mapping and floor membership errors revoke only the mapped car. Different in-building floor subsets pass. The bounded Capsule records, compacts, replays and sanitizes single-car invalidations without reviving stale evidence or resetting ordering.
- **Correction E.** Optional run-time capsule output consumes the one-shot request on the first attempt. A create/write/serialization error emits a warning and leaves observation recovery or the original transport disposition intact.
- **Correction F.** A new RMF subscriber reports `SubscriberCreated` even after the previous reader saw discovery. Payload can stay stale until data arrives. The adapter incarnation and source-global ordering continue through reader recreation.
- **API shutdown:** A loopback SSE peer that stopped reading with a pending socket write reproduced an indefinite graceful drain. The API first attempts graceful shutdown, then closes remaining connections after a two-second drain deadline. The same stalled-peer regression now finishes while the peer is still open and verifies listener release.
- **API/client churn.** The real RMF Host on an idle domain reported subscriber-created, payload-awaiting and NotReady through five independently started CLI subscribers. SIGTERM closed an active SSE response and the listener. The separate synthetic Host process served all static profiles, kept authoritative state independent of client churn, and delivered the newest complete snapshot to both a fast client and a paused client after a 192-publication burst. The paused client received 36 post-initial snapshots. Both connections closed on shutdown. Restart on the same endpoint reset revision from 1707 to the same fresh-fixture value of 411.
- **Resource soak.** A 45.44-second Linux loopback run used five waves of 20 SSE clients at a target 20 Hz, 900 publications and five Auxiliary stale/failure/session rollovers. Host RSS started at 11,964 KiB and ranged from 17,040 to 17,304 KiB at the post-wave idle samples. At 20 clients the Host held 27 FDs and 21 sockets, returning to seven FDs and one listener every wave. Thread count stayed at 19. The rolling watch channel retained its latest value, Host diagnostics capped at 256, Engine Flight Recorder entries at 128 and incidents at eight. The Host recorder uses a 128-action rolling window with a compacted baseline; stale capsules at all three profiles replayed within the existing format bounds.
- **Performance.** On Linux x86-64 with an unoptimized Rust build, warm snapshots for 4/2, 32/8 and 128/16 measured 47,896, 57,110 and 86,500 bytes. Compact JSON serialization p95 was 2.476, 2.677 and 4.628 ms, respectively, from 15 samples per profile. The 32/8 run crossed 1, 5 and 20 clients with target rates of 1, 10 and 20 Hz and observed 0.99–19.88 Hz. Update through publish p95 was 0.605–1.066 ms, publish to localhost receipt 6.498–32.725 ms and Python client JSON parse 1.205–1.784 ms. At 20 clients and 20 Hz Host process CPU was about 3.13 core-equivalents. Each SSE connection encodes its own complete snapshots. These are local measurements with no production capacity or latency guarantee.

Reproduce the synthetic Linux process proof with `python3 crates/liftassistant-headless/tests/m5_soak.py` from the repository root. After A–F, formatting, locked all-target workspace Clippy, 135 workspace tests, all seven TUI scenarios, four non-live headless scenarios and the actual Rust 1.85.0 workspace check passed. The separate-process rerun exercised all three scale profiles, all nine combinations of clients/rates, a 192-publication slow-peer burst and same-port restart (revision 1707 to 411). The 46.48-second soak returned to seven FDs, 19 threads and one listener after each wave. Post-wave RSS was 15,500–16,504 KiB after an 11,948 KiB starting sample. Three real idle-domain Host starts produced distinct incarnations. Fifteen independent CLI connections preserved Awaiting/NotReady and SIGTERM ended the live HTTP streams. Official Hotel live payload and timing proofs were **NOT RE-RUN IN THIS PASS**. No new second-family live evidence was supplied.

### M5.14 — M5 Completion Audit

**PASS.** The corrections and M5.13 rerun close the read-only correctness and lifecycle gates. No unresolved M5-scope defect was found in this audit.

- **Dependency ownership.** Normal dependency trees and source inspection confirm Core depends on model only, Engine composes model/Core/runtime, RMF owns ROS/DDS, and the Host owns entropy, clock policy, filesystem output and HTTP serving. The CLI and Flutter reach the Host through the read API.
- **Identity and lifecycle.** Logical car, configured source and randomly issued incarnation have distinct roles. Ingestion sequence orders one source incarnation, Host revision versions projected client state, and diagnostic sequence orders a bounded diagnostic stream. RMF controller session, source timestamp and reader recreation do not assign incarnation identity.
- **Freshness.** Discovery, feed payload activity, per-car evidence availability and readiness are separate. Deterministic regressions cover multiplexed expiry, no false stale before first payload, and same-session recovery without resetting the watermark.
- **Topology and capabilities.** Building floors bound the valid evidence universe. Recorded and live RMF mapping carries the per-lift floor list as source context. It creates no execution capability or per-car dispatch eligibility rule.
- **Authority.** A logical car has at most one Operational observation authority. Auxiliary evidence stays isolated. Host and clients expose observations only, without field fill, automatic failover or command submission.
- **Resource retention.** Engine and Host active maps follow configured sources and cars. Source activation clears stale observation stream state. Diagnostics and replay windows are bounded, and SSE stores latest values with active connection tasks that release on shutdown. Completed calls and pending generated-intent correlation belong to the future intent workload.
- **Diagnostics.** Capsule output errors consume a one-shot request and warn. Audit also reproduced a production Host panic on a broken stdout pipe. A small fix makes Host status and API lifecycle logs best effort. A real idle-domain Host with both output pipes closed served snapshot/SSE and exited successfully on SIGTERM. Diagnostic failures carry no equipment-fault implication.
- **External contracts.** HTTP remains optional and read-only at `experimental/v0`. Capsule and sanitized candidate formats, diagnostic IDs, and adapter validation profiles remain internal or experimental. The additive car-invalidation action has replay and sanitization coverage. Prior capsule fixtures still replay on the new reader.
- **Evidence.** The 136 workspace tests, all-target locked Clippy, formatting, actual Rust 1.85.0 check, executable scenarios and process proofs support the M5 result. Official Hotel evidence belongs to the earlier live runs. The current RMF timing/fault matrix uses deterministic input. BACnet evidence is recorded. The first Flutter runtime result remains scoped to its previously validated builds/environments.
- **Scope and documentation.** No generic lifecycle, health, adapter or messaging framework was introduced. The audit reconciled current gates and durable architecture in their owning documents. M5.12 stays conditional and deferred.

**M6 entry gates from the M5 audit.** The virtual call retention, identity, receipt, expiry/cancellation, write-readiness, authority, recovery and execution-floor checks are closed in M6A. External lower-controller guarantees and any controlled supersession design require separate evidence and review.

**M8 hardening debt.** External RMF string/array bounds, CLI HTTP/SSE payload bounds, Flutter reconnect jitter, HTTP connection/rate limits, remote deployment security (TLS/auth and explicit CORS policy), and stable API compatibility remain deferred. Second-family live production validation stays `EXTERNAL_VALIDATION_PENDING`.
