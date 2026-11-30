# LCE R3A PL2303GT raw-USB (`usbfs`) acquisition paths

Status: **OFF-ELEVATOR ADAPTER/PLATFORM VALIDATION PASS; FIELD RUNNER SOFTWARE-READY; REAL FIELD CAPTURE HUMAN_PENDING / NOT AUTHORIZED**

Updated: 2026-11-30

This backend exists because the current Android/DroidSpaces host exposes the
CableCreation Prolific adapter through `/dev/bus/usb`, while its kernel does not
provide a PL2303 tty driver (`CONFIG_USB_SERIAL_PL2303`). It provides a narrow
Linux `usbfs` acquisition path alongside—not replacing—the existing Linux tty
R3A contract.

Two deliberately separate runners and policies exist on top of shared read-only
`usbfs` verification helpers:

1. **Off-elevator adapter/platform validation** (`lce_pl2303_usb_rx_capture`) —
   already executed and passed on 2026-11-25 against the loose adapter with no
   controller connected; conditionally permits `SET_LINE_CODING` to `9600/8N1`
   only when initial readback differs.
2. **Dedicated Android/DroidSpaces software-RX-only field runner**
   (`lce_pl2303_usb_software_rx_field_capture`) — strictly narrower field
   policy with **zero** configuration-repair capability, prepared for a
   separately HUMAN-approved R3A.1 observational session.
3. **Portable offline artifact inspector** (`lce_pl2303_usb_artifact_inspect`)
   — opens no hardware, validates bounds/structure/invariants, recomputes
   SHA-256, and reports both field and off-elevator artifacts offline.

## Distinct assurance statements

Keep these statements strictly separate:

1. Off-elevator Android/DroidSpaces PL2303GT adapter/platform execution already
   passed on 2026-11-25 (`raw_bytes=0`, expected with loose DB9, SHA-256
   verified).
2. This software completes preparation for a separately HUMAN-approved R3A.1
   software-RX-only observational session.
3. This software does **not** itself perform or authorize a real elevator or
   controller session.
4. It does **not** prove physical passivity (`PHYSICALLY_PASSIVE=false/unproven`).
5. It does **not** prove CPU561 compatibility (`REAL_LCE_COMPATIBLE=unproven`).
6. It does **not** prove the target CPU561 is unlocked (lock state is unknown).
7. It does **not** implement LCEUIO emulation or unlock logic.
8. It does **not** implement active terminal queries, navigation, or controller
   writes.

## Exact supported adapter

Both `usbfs` runners are intentionally pinned to the single reviewed adapter:

- USB VID:PID `067b:23c3`
- observed `bcdDevice=0305`
- Prolific PL2303GT / HXN-family behavior
- non-symlink numeric character device node `/dev/bus/usb/<bus>/<dev>`
  (`O_NOFOLLOW | O_NOCTTY | O_CLOEXEC`, `fstat` `S_IFCHR`, and Linux
  `USB_DEVICE_MAJOR=189` verified before descriptor reads or ioctls)
- single USB configuration (`bNumConfigurations=1`), interface `0`, alternate
  setting `0`, vendor-specific class `0xff/0/0`
- observed endpoint topology: `0x81` interrupt IN (10 bytes, interval 1),
  `0x02` bulk OUT (64 bytes, presence verified as identity evidence only and
  never submitted to), `0x83` bulk IN (64 bytes)
- historical runtime profile `9600/8N1` (`[0x80, 0x25, 0x00, 0x00, 0x00, 0x00, 0x08]`)

Neither runner performs VID/PID discovery, serial-port discovery, baud
scanning, automatic reconnect, fallback probing, terminal navigation, unlock,
or controller commands.

## PL2303GT hardware boundary and driver comparison

### Why `SOFTWARE_RX_ONLY` does not imply `PHYSICALLY_PASSIVE`

According to the Prolific PL2303GT Product Data Sheet (`DS-23181001`, Rev. 0.4,
Oct. 19, 2018):

- the IC integrates an EIA/TIA-232F / CCITT V.28 RS-232 transceiver with an
  embedded charge pump;
- it provides **three RS-232 drivers** (`TXD`, `RTS`, `DTR`);
- it provides **five RS-232 receivers** (`RXD`, `CTS`, `DSR`, `DCD`, `RI`),
  described as **always active**;
- it exposes a full UART RS-232 interface (`TXD`, `RXD`, `RTS`, `CTS`, `DTR`,
  `DSR`, `DCD`, `RI`) with hardware (`RTS/CTS`, `DTR/DSR`) and software flow
  control.

Because the physical RS-232 transmitter drivers and charge pump remain present
on the adapter, software discipline alone cannot establish `PHYSICALLY_PASSIVE`
or `WIRE_PASSIVE`. This record makes no claim about unstated power-up,
enumeration, or lifecycle transient voltages that the data sheet does not
explicitly specify.

### Why a custom `usbfs` backend instead of a general-purpose Android driver

The current upstream `usb-serial-for-android` `ProlificSerialDriver` is a
general-purpose full-duplex serial driver. Its normal open/configuration/close
lifecycle includes:

- force-claiming interface 0 (`claimInterface(usbInterface, true)`);
- hardware FIFO buffer reset/purge on open, parameter change, and close
  (`purgeHwBuffers` / HXN vendor OUT `0x80` request `0x07`);
- control-line writes (`setControlLines` / `SET_CONTROL_LINE_STATE` `0x22`);
- flow-control writes (`setFlowControl` / HXN vendor OUT `0x80` register `0x0a`);
- line-parameter writes (`setParameters` / `SET_LINE_CODING` `0x20`);
- explicit public DTR/RTS, `SEND_BREAK` (`0x23`), and bulk-OUT (`0x02`)
  capabilities.

That behavior is normal and appropriate for a general-purpose serial driver;
this project does not portray `usb-serial-for-android` as unsafe or defective.
LiftAssistant's custom Linux `usbfs` backend simply exposes a much narrower
surface for passive acquisition so unnecessary control-OUT, reset, purge,
modem-control, BREAK, and bulk-OUT operations are structurally absent from the
field path.

### Why `usbfs` does not mechanically copy `KERNEL_DRIVER_TX_FREE`

On the Linux tty path (`lce_passive_serial_capture`), a kernel USB-serial
driver and the `N_TTY` line discipline sit between userspace and the adapter,
so that path reports `KERNEL_DRIVER_TX_FREE=false/unproven`.

On the Android/DroidSpaces raw-USB `usbfs` path, **no kernel PL2303 tty driver
or `N_TTY` line discipline is bound to interface 0**. Copying
`KERNEL_DRIVER_TX_FREE` mechanically into the raw-USB schema would misstate the
host stack. Instead, the raw-USB field runner and artifact truthfully report:

~~~text
USBFS_FD_ACCESS=READ_WRITE_REQUIRED_BY_USBFS
SOFTWARE_RX_ONLY=true
APPLICATION_PROTOCOL_TX_REQUESTED=false
SERIAL_PAYLOAD_TX_REQUESTED=false
USB_CONTROL_OUT_REQUESTED=false
LINE_CODING_WRITE_ALLOWED=false
FLOW_CONTROL_WRITE_ALLOWED=false
USB_BULK_OUT_ENDPOINT_USED=false
MODEM_CONTROL_REQUESTED=false
BREAK_REQUESTED=false
DEVICE_RESET_REQUESTED=false
ENDPOINT_RESET_REQUESTED=false
KERNEL_USB_STACK_SIDE_EFFECT_FREE=false/unproven
PHYSICALLY_PASSIVE=false/unproven
REAL_LCE_COMPATIBLE=unproven
~~~

`KERNEL_USB_STACK_SIDE_EFFECT_FREE=false/unproven` states accurately that Linux
`usbcore`, the USB host controller driver (xHCI/EHCI), bus enumeration,
power/suspend/resume, and other OS processes remain outside application proof.

## Why usbfs

Linux documents `/dev/bus/usb/BBB/DDD` as the userspace-driver interface:
userspace opens the character device node read/write (required by `usbfs` for
`USBDEVFS_*` ioctls), validates descriptors, claims an interface with
`USBDEVFS_CLAIMINTERFACE`, and uses `USBDEVFS_CONTROL` and `USBDEVFS_BULK` for
synchronous transfers.

The shared implementation mirrors the UAPI structures from
`include/uapi/linux/usbdevice_fs.h` and asserts the 64-bit Linux ioctl numbers
used by both x86_64 CI and the current aarch64 Android/DroidSpaces target.

Primary references:

- Linux USB userspace API:
  https://www.kernel.org/doc/html/latest/driver-api/usb/usb.html
- Linux UAPI `usbdevice_fs.h`:
  https://github.com/torvalds/linux/blob/master/include/uapi/linux/usbdevice_fs.h
- Linux PL2303 driver:
  https://github.com/torvalds/linux/blob/master/drivers/usb/serial/pl2303.c
- Prolific PL2303GT data sheet (`DS-23181001` Rev. 0.4):
  https://prolificusa.com/wp-content/uploads/2019/06/DS-23181001_PL2303GT.pdf
- `usb-serial-for-android` `ProlificSerialDriver`:
  https://github.com/mik3y/usb-serial-for-android/blob/master/usbSerialForAndroid/src/main/java/com/hoho/android/usbserial/driver/ProlificSerialDriver.java

## Dedicated field runner (`lce_pl2303_usb_software_rx_field_capture`)

### Strict read-only field policy

Unlike the off-elevator adapter-validation runner, the field runner performs
**no configuration repair** and compiles **zero** control-OUT or bulk-OUT paths.
For an executed field capture, it strictly performs:

1. validate explicit numeric `/dev/bus/usb/<bus>/<dev>` path (two ASCII-digit
   segments; no traversal, extra depth, or control characters) and reserve a
   create-new output file before opening hardware;
2. open the node `O_RDWR | O_NOFOLLOW | O_NOCTTY | O_CLOEXEC` and verify via
   `fstat` that it is a character device with Linux `USB_DEVICE_MAJOR` (`189`);
3. read the 18-byte USB device descriptor and require exact
   `067b:23c3 / bcdDevice=0305`;
4. read the sole configuration descriptor and require exact single interface 0
   alt 0 (`0xff/0/0`, no extra interfaces/alt settings/stray endpoints) and
   exact endpoint topology (`0x81` interrupt IN, `0x02` bulk OUT
   present-but-unused, `0x83` bulk IN);
5. claim interface 0 with `USBDEVFS_CLAIMINTERFACE` without detaching a kernel
   driver or resetting another owner (releasing via lifetime-bound
   `USBDEVFS_RELEASEINTERFACE` before closing the descriptor);
6. READ current line coding via control IN (`0xa1 / 0x21`) and require it to
   **already equal** historical `9600/8N1` (`[0x80, 0x25, 0, 0, 0, 0, 8]`); if
   not, **fail closed** with no `SET_LINE_CODING`;
7. READ HXN flow-control register `0x0a` via vendor control IN (`0xc0 / 0x81`)
   and require it to **already be `NONE`** (`(val & 0x1c) == 0x1c`); if not,
   **fail closed** with no flow-control write;
8. only after preflight succeeds, start the bounded duration clock, report
   `CAPTURE_STARTED`, and perform only bounded `USBDEVFS_BULK` IN reads on
   endpoint `0x83` (max 250 ms slice, up to 4096 entries, 64 bytes per entry,
   1 MiB aggregate raw bytes, 5 MiB serialized artifact, 1–300 seconds);
9. serialize a canonical sorted-key field evidence artifact with SHA-256,
   `write_all`, `sync_all`, and commit (ordinary pre-commit errors remove the
   reserved output file).

### Explicitly unavailable operations in the field runner

The field runner provides **no execution path** for:

- serial payload TX or USB bulk OUT (`0x02` is never submitted to);
- `SET_LINE_CODING` or any other USB control-OUT request;
- DTR, RTS, or other modem-control output (`SET_CONTROL_LINE_STATE`);
- BREAK (`SEND_BREAK`);
- device reset, endpoint reset, or kernel-driver detach;
- flow-control write;
- baud scanning, generic baud/parity/profile overrides, or hardware discovery;
- automatic reconnect or active fallback after silence;
- terminal navigation, keepalive, observation query (`STA`/`CMD`/`MDE`),
  LCEUIO behavior, unlock, or controller setting changes.

### Field evidence semantics

Field artifacts never use `OFF_ELEVATOR_ADAPTER_PLATFORM_VALIDATION`. They
record:

- `origin = "FIELD_EVIDENCE_CANDIDATE"`
- `purpose = "ANDROID_USBFS_SOFTWARE_RX_ONLY_FIELD_CAPTURE"`
- `acquisition_layer = "LINUX_USBFS_PL2303GT_BULK_IN_RX"`
- `software_rx_only = true`, `usb_control_out_requested = false`,
  `line_coding_write_requested = false`, `flow_control_write_requested = false`,
  `serial_payload_tx_requested = false`, `application_protocol_tx_requested = false`,
  `usb_bulk_out_endpoint_used = false`, `modem_control_requested = false`,
  `break_requested = false`, `device_reset_requested = false`,
  `endpoint_reset_requested = false`
- `kernel_usb_stack_side_effect_free = "false/unproven"`,
  `physical_passivity = "false/unproven"`,
  `real_lce_compatibility = "unproven"`
- exact descriptor, validated topology, explicit USB node, observed line coding,
  observed HXN flow-control register `0x0a`, bounded elapsed duration, exact
  raw received chunks/byte count, end reason, explicit `outcome`, and SHA-256.

A completed zero-byte field capture (`end_reason=DURATION_ELAPSED`,
`raw_bytes=0`) records explicit inconclusive `outcome=PASSIVE_SILENT`. It is
neither an error nor a hardware/protocol diagnosis, and it never authorizes an
automatic probe. An early disconnect or transfer error with zero bytes instead
records `outcome=ENDED_WITHOUT_PAYLOAD`.

### Exact field `--plan` command (zero hardware I/O)

`--plan` opens no hardware, claims no interface, enumerates no devices, issues
no USB transfers, generates no live session ID, creates no artifact, and
modifies no host state:

~~~bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_software_rx_field_capture --locked -- \
  --plan \
  --assurance software-rx-only \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-r3a1-field-capture.json \
  --duration-seconds 30
~~~

### Exact bounded field-capture command (EXTERNAL HUMAN R3A.1 GATE REQUIRED)

Run **only after** a separate explicit HUMAN R3A.1 approval is recorded and
`lsusb` has confirmed the current `/dev/bus/usb/BBB/DDD` node (the USB address
can change after unplug/replug):

~~~bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_software_rx_field_capture --locked -- \
  --assurance software-rx-only \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-r3a1-field-capture.json \
  --duration-seconds 30
~~~

### Exact offline artifact validation command (zero hardware I/O)

Refuses non-regular files (character devices, FIFOs, sockets, directories) via
`stat(2)` before `open(2)`, verifies recomputed SHA-256 first, and validates
structure, bounds, safety-flag consistency, and outcome consistency offline for
both field artifacts and off-elevator validation artifacts without decoding
unsupported LCE protocol semantics:

~~~bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_artifact_inspect --locked -- \
  --input /tmp/lce-r3a1-field-capture.json
~~~

## Off-elevator adapter/platform validation (`lce_pl2303_usb_rx_capture`)

The original off-elevator validation runner remains separate and behaviorally
compatible. Its required acknowledgement is:

~~~text
--assurance pl2303-serial-payload-rx-only
--context off-elevator-adapter-validation
--profile historical-9600-8n1
~~~

Plan-only validation (no hardware open):

~~~bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_rx_capture --locked -- \
  --plan \
  --assurance pl2303-serial-payload-rx-only \
  --context off-elevator-adapter-validation \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-pl2303-usb.json \
  --duration-seconds 10
~~~

Off-elevator execution (loose adapter only, **no CPU561 or elevator connected**):

~~~bash
cargo run -p liftassistant-lce \
  --example lce_pl2303_usb_rx_capture --locked -- \
  --assurance pl2303-serial-payload-rx-only \
  --context off-elevator-adapter-validation \
  --profile historical-9600-8n1 \
  --usb-node /dev/bus/usb/001/002 \
  --output /tmp/lce-pl2303-usb.json \
  --duration-seconds 10
~~~

Unlike the strict field runner, this off-elevator tool may issue one class
control-OUT `SET_LINE_CODING` (`9600/8N1`) request if readback shows another
setting, and produces `purpose=OFF_ELEVATOR_ADAPTER_PLATFORM_VALIDATION`.

### Executed off-elevator evidence — 2026-11-25

A real execution was completed on the current Android/DroidSpaces host with the
loose CableCreation adapter and no CPU561/elevator connection. The program ran
for a requested 3 seconds and completed normally:

~~~text
CAPTURE_STARTED duration=3s bulk_in=0x83 serial_payload_tx=false
CAPTURE_COMPLETE end_reason=DURATION_ELAPSED raw_bytes=0
~~~

The generated artifact independently verified as:

~~~text
purpose = OFF_ELEVATOR_ADAPTER_PLATFORM_VALIDATION
end_reason = DURATION_ELAPSED
raw_bytes = 0
vid:pid = 067b:23c3
bcdDevice = 0305
topology_verified = True
line_before = [128, 37, 0, 0, 0, 0, 8]
line_after  = [128, 37, 0, 0, 0, 0, 8]
flow_none = True
bulk_out_used = False
serial_payload_tx = False
modem_control = False
break = False
device_reset = False
SHA_MATCH = True
~~~

Because `line_before == line_after == 9600/8N1`, the conditional
`SET_LINE_CODING` control-OUT path was not used in this run. `raw_bytes=0` is
expected with the loose DB9 connector and is not evidence that the physical
RS-232 RX path works or that CPU561/XDB1 is silent.

Result: `OFF-ELEVATOR_PL2303GT_ADAPTER_PLATFORM_VALIDATION=PASS`.

## Field boundary

Neither runner authorizes connecting to a passenger elevator or real
controller. `LCE-R3A.1 — FIRST REAL SOFTWARE-RX-ONLY FIELD CAPTURE` remains
`HUMAN_PENDING`. No controller wiring instructions are provided here. The
existing Linux tty R3A path remains unchanged.
