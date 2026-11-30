# LCE-R3A software RX-only field assurance contract

Status: `DESIGN_CONTRACT_ESTABLISHED — REAL_FIELD_CAPTURE_NOT_AUTHORIZED`

Reviewed: 2026-11-30

## Purpose

This contract defines the lower-assurance path for a first real observational
CPU561/XDB1 session after the R3A.0.2 evidence freeze.

It does **not** claim physical passivity. A normal reviewed RS-232 adapter—such
as the reviewed Prolific PL2303GT bridge (`067b:23c3 / bcdDevice=0305`), whose
integrated EIA/TIA-232F transceiver contains three RS-232 drivers (`TXD`,
`RTS`, `DTR`), five always-active RS-232 receivers, and an internal charge
pump—retains an electrically capable transmit path, idle line-driver state,
modem-control conductors, and host/USB lifecycle side effects.

Two acquisition backends implement this lower-assurance software-RX-only
boundary with truthful stack-specific assurance statements:

- **Linux tty backend** (`lce_passive_serial_capture`, where a kernel serial
  driver and `N_TTY` line discipline sit below userspace):

```text
SOFTWARE_RX_ONLY=true
APPLICATION_PROTOCOL_TX_REQUESTED=false
KERNEL_DRIVER_TX_FREE=false/unproven
PHYSICALLY_PASSIVE=false/unproven
REAL_LCE_COMPATIBLE=unproven
```

- **Android/DroidSpaces PL2303GT raw-USB (`usbfs`) field backend**
  (`lce_pl2303_usb_software_rx_field_capture`, where the Android kernel binds no
  PL2303 tty driver and userspace opens `/dev/bus/usb/<bus>/<dev>` directly):

```text
USBFS_FD_ACCESS=READ_WRITE_REQUIRED_BY_USBFS
SOFTWARE_RX_ONLY=true
APPLICATION_PROTOCOL_TX_REQUESTED=false
SERIAL_PAYLOAD_TX_REQUESTED=false
USB_CONTROL_OUT_REQUESTED=false
USB_BULK_OUT_ENDPOINT_USED=false
KERNEL_USB_STACK_SIDE_EFFECT_FREE=false/unproven
PHYSICALLY_PASSIVE=false/unproven
REAL_LCE_COMPATIBLE=unproven
```

The raw-USB path intentionally reports
`KERNEL_USB_STACK_SIDE_EFFECT_FREE=false/unproven` rather than copying the
tty-specific `KERNEL_DRIVER_TX_FREE` label mechanically, because no kernel
PL2303 tty driver or `N_TTY` line discipline is bound in `usbfs` mode while
Linux `usbcore`/HCD enumeration, power/suspend/resume, and OS host side effects
remain unproven.

The purpose of both paths is narrow: observe what the existing controller
interface makes available without LiftAssistant intentionally transmitting
protocol data, changing controller settings, unlocking an interface, or
navigating an interactive terminal.

The higher-assurance
[R3A.0.3 physical RX-only contract](LCE_R3A_PHYSICAL_RX_ONLY_DESIGN.md) remains
valid and unchanged in strength. R3A.0.4 isolated bench validation is required
before any future `PHYSICALLY_PASSIVE` claim, but it is not a prerequisite for
a separately HUMAN-approved session under this software-only contract.

## Application invariant

The acquisition application must retain the reviewed R3A.0/R3A.0.1 boundary on
Linux tty and its strict read-only equivalent on Android/DroidSpaces `usbfs`:

- **Linux tty runner** (`lce_passive_serial_capture`):
  - one HUMAN-supplied absolute tty path;
  - `O_RDONLY | O_NOCTTY | O_NONBLOCK | O_CLOEXEC`;
  - requested exclusive mode and recorded evidence when observable;
  - no serial `write(2)`, break-generation, or DTR/RTS/modem-output surface.
- **Android/DroidSpaces PL2303GT `usbfs` field runner**
  (`lce_pl2303_usb_software_rx_field_capture`, separate from the off-elevator
  `lce_pl2303_usb_rx_capture` validator):
  - one HUMAN-supplied explicit `/dev/bus/usb/<bus>/<dev>` character-device
    path;
  - exact reviewed identity (`067b:23c3 / bcdDevice=0305`) and exact topology
    (`interface 0`, `0x81` interrupt IN, `0x02` bulk OUT present-but-unused,
    `0x83` bulk IN);
  - interface claim without detaching a kernel driver or resetting another
    owner;
  - read-only verification that line coding is **already** `9600/8N1` and HXN
    flow-control register `0x0a` is **already** `NONE` — failing closed on any
    mismatch with **no** `SET_LINE_CODING` and **no** configuration repair;
  - bounded `USBDEVFS_BULK` IN reads on endpoint `0x83` only, with no bulk-OUT,
    control-OUT, DTR/RTS/modem-control, BREAK, device/endpoint reset, or
    flow-control write path.
- **Common to both paths**:
  - no device enumeration, reconnect or automatic port discovery;
  - no active baud scan or probe;
  - no LCEUIO emulation, unlock or counter handling;
  - no terminal navigation, keepalive or observation query;
  - no active fallback after silence, malformed bytes, disconnect or error;
  - offline-only interpretation after bounded raw capture.

The parser, R1/R2.3 logic, Core, Engine, Host, API, CLI, Flutter client and
plugins receive no LCE transport authority from this contract.

## Residual risk accepted by this assurance level

This path explicitly does not hide the difference between application intent
and electrical behavior.

A HUMAN approving an actual field session must accept that:

1. a conventional RS-232 adapter (including the reviewed PL2303GT's integrated
   3-driver / 5-receiver RS-232 transceiver) remains physically full-duplex
   even when LiftAssistant requests zero serial TX;
2. its TX line can hold a normal RS-232 idle state;
3. USB/UART host controllers, kernel stacks, or drivers may manipulate adapter
   state while enumerating, opening, closing, suspending, rebooting or
   faulting;
4. RTS/DTR or other control outputs remain physically wired on full nine-pin
   connectors even though LiftAssistant never exposes controls for them;
5. on the Linux tty path, inherited tty/line-discipline state can exist during
   the open-to-policy configuration window; on the `usbfs` path, the device
   node must be opened read/write for `USBDEVFS_*` ioctls even though the field
   runner submits only read-only transfers;
6. another process can violate the no-active-traffic assumption if it opens or
   probes the same adapter;
7. therefore this path cannot establish `WIRE_PASSIVE`,
   `KERNEL_TX_FREE`, `KERNEL_USB_STACK_SIDE_EFFECT_FREE`, `ZERO_INFLUENCE` or
   `PHYSICALLY_PASSIVE`.

These are residual assurance limits, not evidence that a normal RS-232
connection will modify controller settings. The project simply does not claim
that software discipline proves electrical one-way behavior.

## Hardware and system preconditions

This contract does not provide a pin recipe or approve an improvised cable.

Before an actual R3A.1 session, a HUMAN must review and record:

1. **Connector/cable identity.** The controller-facing connection is supported
   by CPU561/XDB1-specific documentation, a known vendor-compatible cable, or
   qualified inspection. The current high-confidence per-pin inference alone
   is not enough to invent an ad-hoc field cable.
2. **Electrical class.** The host adapter is a real RS-232 interface appropriate
   to the documented port, not a TTL-UART-level adapter.
3. **Adapter identity.** The exact adapter and host tty or `/dev/bus/usb` node
   identity are known before capture; LiftAssistant does not discover or select
   a device automatically.
4. **Service isolation.** ModemManager, serial-getty, gpsd, brltty, Android USB
   claimants, and other relevant processes are not already owning or probing
   the target interface. Unknown inspection results remain Unknown.
5. **Reviewed capture policy.** The reviewed Linux tty policy or strict
   read-only PL2303GT `usbfs` field policy remains intact.
6. **Residual-risk acceptance.** The approving HUMAN explicitly accepts
   `PHYSICALLY_PASSIVE=false/unproven` for this session.
7. **No active recovery.** Silence or failure never causes an automatic query,
   baud scan, unlock, keepalive, reconnect or terminal command.

The project must not automatically stop services, kill processes, change udev
rules, reconfigure the host, or alter controller configuration to satisfy these
preconditions.

## Hardened runner acknowledgement and planning

Both field runners require the exact command-line acknowledgements
`--assurance software-rx-only` and `--profile historical-9600-8n1` for both
planning and execution, and reject duplicate singleton arguments. No
physical-passivity value, generic serial profile, baud scan, fallback, or
hardware discovery is available. `--plan` validates the normal arguments and
prints the proposed target, output, duration, profile, and assurance boundary
without opening hardware, creating an artifact, generating a live session ID,
issuing an ioctl, or inspecting services.

Before real acquisition each runner prints its honest non-physically-passive
boundary, reserves the output path without overwrite (`create_new`), and then
enters its reviewed backend. Ordinary errors before complete artifact write and
`sync_all` remove the reservation. This is evidence hygiene, not crash-atomic
persistence: SIGKILL, abort, kernel crash, or power loss may leave an empty or
partial file, which must fail or pass the normal artifact parser/integrity
checks on its own merits.

For the Android/DroidSpaces PL2303GT `usbfs` field path (see full details in
[`docs/LCE_R3A_PL2303_USBFS.md`](LCE_R3A_PL2303_USBFS.md)):

- Field plan (zero hardware I/O):

```bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_software_rx_field_capture --locked -- \
  --plan \
  --assurance software-rx-only \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-r3a1-field-capture.json \
  --duration-seconds 30
```

- Bounded field acquisition (only after separate external HUMAN R3A.1 approval
  and fresh `lsusb` node confirmation):

```bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_software_rx_field_capture --locked -- \
  --assurance software-rx-only \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-r3a1-field-capture.json \
  --duration-seconds 30
```

- Offline artifact validation (zero hardware I/O):

```bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_artifact_inspect --locked -- \
  --input /tmp/lce-r3a1-field-capture.json
```

These guardrails and off-elevator Android/DroidSpaces adapter validation
complete software preparation for a separately HUMAN-approved R3A.1 session;
they do not authorize an R3A.1 session, approve any cable, prove CPU561
compatibility or unlock state, or upgrade the physical assurance level.

## First-session evidence semantics

A future R3A.1 session under this contract is observation only.

Allowed outcomes include:

- bounded received bytes (`BYTES_CAPTURED`);
- banner or prompt text preserved as raw bytes;
- unknown or uninterpretable bytes preserved as raw bytes;
- `PASSIVE_SILENT` / `PassiveSilent` (duration completed with zero received
  bytes);
- early disconnect/HUP/transfer error (`ENDED_WITHOUT_PAYLOAD` when zero bytes
  were received);
- setup refusal because a precondition is not satisfied (including mismatched
  line coding or non-NONE flow control on the strict `usbfs` field runner).

No outcome authorizes a follow-up transmit action.

In particular:

```text
PASSIVE_SILENT
!= permission to send one test byte
!= permission to scan baud rates actively
!= proof of wrong wiring
!= proof of a locked port
!= proof of request/response-only behavior
```

Any protocol interpretation happens from the finalized artifact offline.

## Relationship to the hardened path

The two assurance levels answer different questions:

| Path | What it can establish | What it cannot establish |
| --- | --- | --- |
| Software RX-only | LiftAssistant intentionally requested no protocol TX and exposes no application write/modem-output surface (and zero USB control-OUT/bulk-OUT on the `usbfs` field runner) | Electrical one-way behavior, zero adapter/host-stack influence, physical passivity |
| Physical RX-only hardened path | After R3A.0.4 evidence, a reviewed candidate may support a physical one-way claim within its tested envelope | Protocol compatibility or useful unsolicited data by itself |

Failure or silence on the software path does not automatically escalate to the
physical path or to active diagnostics. The hardened path may be pursued
independently for stronger assurance.

## HUMAN gate

This document changes the architecture decision about **what may be considered**
for first field observation; it does not authorize the actual observation.

`LCE-R3A.1 — FIRST REAL SOFTWARE-RX-ONLY FIELD CAPTURE` remains
`HUMAN_PENDING`.

A future approval must identify the actual adapter/cable, host tty or
`/dev/bus/usb` node, field conditions and accepted assurance level. Without
that explicit approval:

- no real `/dev/tty*` or `/dev/bus/usb/*/*` field open;
- no CPU561/XDB1 attachment;
- no LCEUIO;
- no active terminal interaction;
- no controller query or write.

Gate result:

`SOFTWARE_RX_ONLY FIELD CONTRACT ESTABLISHED — REAL FIELD CAPTURE NOT AUTHORIZED.`
