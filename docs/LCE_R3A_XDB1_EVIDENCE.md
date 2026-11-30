# LCE-R3A.0.2 — XDB1 serial-path evidence freeze

Status: `COMPLETE — EVIDENCE_FROZEN; NO_REAL_HARDWARE_AUTHORIZATION`

Reviewed: 2026-11-30

## Scope

This record freezes the evidence that may be used when reasoning about the
LCECPU561/XDB1 serial path before a physical acquisition design is accepted.
It does not define a field cable, authorize a connection, establish that an
interface is unlocked, or show that an idle controller emits useful data.

Evidence states in this record have exact meanings:

- **DIRECTLY CONFIRMED** — the identified KONE-origin or hardware-manufacturer
  source states the scoped fact. It is not automatically transferable to
  another board, connector, adapter, or software generation.
- **OEM-REFERENCED** — an OEM-origin document explicitly names or cites another
  OEM document or tool identifier, establishing its referenced existence
  without exposing its contents, program, or protocol.
- **STRONGLY SUPPORTED / HIGH-CONFIDENCE INFERENCE** — multiple scoped facts and
  conventional RS-232 interpretation support the conclusion, but the reviewed
  material does not state the CPU561/XDB1-specific claim directly.
- **UNKNOWN / NOT DEMONSTRATED** — the current sources do not distinguish the
  relevant possibilities. Silence and absence of evidence cannot choose one.
- **OUT OF SCOPE** — the behavior is deliberately excluded from this passive
  research track even if a source describes it.

## Source register

The source documents remain external. No KONE manual, training PDF, screenshot
or substantial quotation is copied into this repository.

| Source identity | Version/date and relevant location | Retrieval/provenance boundary | Use in this record |
| --- | --- | --- | --- |
| KONE *LCEUIO Dongle User Manual* | EDMS `884634en.A.2`, Global R & D / GSC, `© 2006 KONE Corporation`, cover date 2006-03-20 / pages 2–4 first issue 2006-02-28; sections 1–3, pages 1–4 | KONE-origin document rechecked through a public mirror; the mirror is not the author | LCE `6.X.X`+ 10,000-start UI lock; LCEUIO unlocks LCE UI and CPU serial port (`6.7.18`+); Port A D9 connects to LCECPU40/LCECPU561/LOPCB RS232 port via supplied cable or directly into the connector; Port B D9 for troubleshooting tools (`LCETERM`); distinguishable LED states (UI open failure, communication failure, UI open OK, message reception from LCECPU); 200-use lockout requiring re-initialization tool. Unlock algorithm is not disclosed |
| KONE AM-11.65.040-USK, *KCM831 with KDM drive* | 2022-09-27; CPU561 commissioning / MoGUI procedure | KONE-origin 2022 commissioning instruction identity and publicly indexed MoGUI procedure text; document bytes are not retained in Git | Explicitly instructs disconnecting any cable plugged into `XDB1` on CPU561 while using MoGUI and reconnecting the `Serial Port` when finished. Confirms `XDB1` remained a real serial-service resource on relatively modern CPU561/KCM831 systems; makes no pinout or protocol claim |
| Later KONE LCEUIO instructions (`AS-10.22.030` and public mirror `JX15138`) | Later than EDMS `884634en.A.2`; LOPCB RS232-enable note and re-initialization reference | HUMAN-reviewed copy states that the LOPCB switch step is not needed for LCECPU40/LCECPU561. Publicly retrievable `JX15138` section 3 independently scopes the conditional switch action to the LOPCB board. Publicly indexed KONE-origin instruction `AS-10.22.030` explicitly references `884633 — LCEUIO Reinitialisation Tool`. Document bytes of `AS-10.22.030` and `884633` are not in Git | Prevents the LOPCB switch procedure from becoming a CPU561 prerequisite; establishes `884633` existence as **OEM-REFERENCED** only while `884633` content/protocol remains **NOT FOUND / UNKNOWN** |
| KONE CHN internal training material | 2011; UIO/HyperTerminal cable section | HUMAN-reviewed KONE training evidence; source bytes and diagrams are not copied into Git | LCE CPU/UIO service cable uses conductors 2, 3 and 5; UIO-to-CPU segment is straight-through; PC-side segment crosses 2 and 3 (with 5 straight) |
| KONE `51217204E01` machine/control-space wiring (`51217204-WD`) | drawing issue C, 2016 base with 2020-11-19 page 2.3 and 2021-05-11 page 13/13 updates; E00 position table | KONE-origin drawing set rechecked through a public mirror; mirror is not the author | E00 names position 375 as `Main LCE CPU Board`; page 13/13 shows `CPU (375)` `XDB1` logical `Tx / Rx / GND` into the Controller Connectivity Box; page 2.3 (`ENA KONE CONNECTION 210 2.0`) independently shows `LCECPU XDB1` using conductor family `2 / 3 / 5` toward Connection 210 `XRS1`. Does not explicitly freeze a CPU561 directional DE-9 pin table (`pin 2 = CPU RX`, `pin 3 = CPU TX`) |
| KONE-branded *LCE Terminal Using Instructions* | Historical; `Connecting a PC to the LCE controller` section; publication revision/date not identified in the accessible copy | Community-hosted KONE-origin document; source origin and retrieval host remain distinct | Classic terminal 9600/8N1 profile, 2/3 crossing and D-type PC-convention context; not universal CPU561 configuration |
| CableCreation PL2303 adapter user guide | current reviewed female-DE-9 pin-assignment table | Manufacturer documentation for the adapter family; exact cable identity still requires VID/PID/device evidence already frozen separately | Female connector assignment `2=TXD, 3=RXD, 5=GND`; also exposes modem-control conductors on the remaining pins |
| Prolific PL2303GT Product Data Sheet | `DS-23181001`, Rev. 0.4, 2018-10-19; overview, Table 7-2, sections 8.17 and 8.20 | Manufacturer data sheet for the PL2303GT USB-to-RS232 bridge IC | Built-in EIA/TIA-232F / CCITT V.28 transceiver with embedded charge pump; three RS232 drivers (`TXD`, `RTS`, `DTR`); five RS232 receivers (`RXD`, `CTS`, `DSR`, `DCD`, `RI`) described as always active; full UART RS232 interface pins; hardware and software flow control. Explains why `SOFTWARE_RX_ONLY` does not imply `PHYSICALLY_PASSIVE`; does not specify unstated startup/lifecycle transient waveforms |
| `usb-serial-for-android` `ProlificSerialDriver` | current upstream `ProlificSerialDriver.java` (`openInt`, `closeInt`, `setParameters`, `setDTR`/`setRTS`, `setFlowControl`, `purgeHwBuffers`, `setBreak`) | Public open-source Android serial library; architectural comparison prior only, not KONE authority and not portrayed as defective | General-purpose full-duplex serial driver whose normal open/configuration/close lifecycle performs force-claim, hardware buffer reset/purge, `SET_CONTROL_LINE_STATE`, flow-control writes, `SET_LINE_CODING`, and exposes DTR/RTS, `SEND_BREAK`, and bulk OUT. Explains why LiftAssistant's custom Linux `usbfs` backend intentionally exposes a much narrower surface for passive acquisition |
| VatorTrader field reports | 2024 LCE HyperTerminal report; 2026 CPU561 thread | Community anecdote only, not KONE authority | 9600/8-bit/null-modem can work on some LCE systems; a separate CPU561 user reported the same 9600/8N1/null setup worked on CPU40 but not CPU561 |

The public retrieval references used for provenance review are:

- LCEUIO EDMS `884634en.A.2`:
  <https://file.globalso.com/file_manage/1579/20240913/kone-service-tool.pdf>
- later JX15138 LCEUIO instruction:
  <https://www.donati.it/sites/default/files/commerce_product/product/attachment/JX15138_Kone%20advanced%20Tool%28LCEUIO%29%20Instruction.pdf>
- historical LCE Terminal instructions:
  <https://www.scribd.com/document/379489546/LCE-Terminal-using-instructions-with-logo-KONE-pdf>
- KONE 51217204 wiring drawing:
  <https://www.scribd.com/document/628846924/KDM>
- CableCreation PL2303 adapter guide:
  <https://m.media-amazon.com/images/I/71HzpYJo4aL.pdf>
- Prolific PL2303GT product data sheet (`DS-23181001`):
  <https://prolificusa.com/wp-content/uploads/2019/06/DS-23181001_PL2303GT.pdf>
- `usb-serial-for-android` `ProlificSerialDriver`:
  <https://github.com/mik3y/usb-serial-for-android/blob/master/usbSerialForAndroid/src/main/java/com/hoho/android/usbserial/driver/ProlificSerialDriver.java>
- 2024 LCE HyperTerminal field report:
  <https://www.vatortrader.com/forums/ubbthreads.php?Board=1&main=6770&type=thread&ubb=printthread>
- 2026 CPU561 serial field report:
  <https://www.vatortrader.com/forums/ubbthreads.php?Number=41124&an=&ubb=showflat>

Retrieval availability does not upgrade a community mirror into normative
authority. The document origin, revision and interface scope control each
claim.

## Frozen evidence matrix

| Claim | State | Evidence | Consequence |
| --- | --- | --- | --- |
| LCECPU561 has a KONE-documented RS-232 port | **DIRECTLY CONFIRMED** | EDMS `884634en.A.2`, sections 2–3, connects Port A (D9) to the RS232 port of LCECPU40, LCECPU561 or LOPCB using the supplied cable or directly into the corresponding connector | A CPU561 serial-service path exists; this says nothing about current availability, passive data, pin direction or permission to connect |
| CPU561 XDB1 is the serial-port connector | **DIRECTLY CONFIRMED** | AM-11.65.040-USK identifies CPU561 XDB1 as `Serial Port` in its commissioning context | `XDB1` may be used as the connector identity for this board family; no pinout or field procedure follows from the name |
| Newer KCM831/CPU561 systems still treat XDB1 as a real Serial Port resource | **DIRECTLY CONFIRMED** | 2022 KONE commissioning instruction AM-11.65.040-USK explicitly instructs disconnecting any cable plugged into `XDB1` on CPU561 while using MoGUI and reconnecting the `Serial Port` when finished | Strengthens continuity that XDB1 remained an active serial-service resource on relatively modern CPU561/KCM831 systems; establishes no pinout, baud rate, unlock state or protocol |
| The logical signal family is one RS-232 transmit conductor, one receive conductor and signal ground | **DIRECTLY CONFIRMED** at the signal-family level | KONE drawing `51217204E01` issue C page 13/13 explicitly labels `CPU (375)` `XDB1` as `Tx / Rx / GND`, corroborated by page 2.3 | Signal names are direct evidence, but the reviewed drawing still does not freeze a CPU561 directional DE-9 pin table |
| The documented LCE CPU serial connection uses the DE-9 conductor family 2, 3 and 5 | **DIRECTLY CONFIRMED** | 2011 KONE CHN UIO/HyperTerminal training evidence identifies conductors 2, 3 and 5; KONE drawing `51217204E01` issue C page 2.3 independently shows `LCECPU XDB1` using conductors 2, 3 and 5 toward Connection 210 `XRS1` | Independently corroborates the 2/3/5 conductor family on `XDB1` while keeping each source's provenance distinct; still not a field wiring diagram |
| The UIO-to-CPU service cable segment connects conductors 2, 3 and 5 straight-through | **DIRECTLY CONFIRMED** within the reviewed 2011 KONE CHN training source | HUMAN-reviewed 2011 KONE CHN UIO/HyperTerminal cable section (retained separately from `51217204E01`) | Supports straight-through UIO-to-CPU conductor continuity within that source's scope without upgrading provenance silently |
| The PC-to-UIO service cable segment crosses conductors 2 and 3 with conductor 5 straight | **DIRECTLY CONFIRMED** within the reviewed 2011 KONE CHN training source | HUMAN-reviewed 2011 KONE CHN UIO/HyperTerminal cable section, consistent with the historical LCE Terminal crossing context | Explains PC-side 2/3 crossing without establishing a CPU561-specific OEM pin table |
| XDB1 pin 2 is CPU receive, pin 3 CPU transmit and pin 5 signal ground | **STRONGLY SUPPORTED / HIGH-CONFIDENCE INFERENCE** | Conventional PC/DTE interpretation plus the documented 2/3 crossing behavior supports this assignment, while neither `51217204E01` issue C nor AM-11.65.040-USK explicitly labels `XDB1 pin 2 = CPU RX` and `XDB1 pin 3 = CPU TX` | Remains an inference below `DIRECTLY CONFIRMED`; R3A.0.3 must treat direction as unverified and no ad-hoc cable may treat this as a proven OEM pinout |
| The CableCreation female DE-9 presents pin 2 as adapter TX, pin 3 as adapter RX and pin 5 as GND | **DIRECTLY CONFIRMED** for the reviewed adapter-family documentation | CableCreation user guide female-port pin table; current real adapter identity is separately frozen as `067b:23c3 / bcdDevice 0305` | If the CPU561 pin-direction inference above is correct, a direct male/female mate already provides the required data crossing on 2/3; this remains conditional on CPU-side pin-direction confirmation |
| The PL2303GT IC contains an active EIA/TIA-232 transceiver with 3 RS-232 drivers, 5 always-active RS-232 receivers, full UART RS-232 pins, and HW/SW flow control | **DIRECTLY CONFIRMED** for the PL2303GT IC | Prolific `DS-23181001` Rev. 0.4 (overview, Table 7-2, sections 8.17 and 8.20) | Concretely explains why `SOFTWARE_RX_ONLY` does not imply `PHYSICALLY_PASSIVE`: TXD/RTS/DTR transmitter hardware and charge pump remain physically present even when LiftAssistant requests no TX, modem control, BREAK, or reset |
| A full nine-pin direct mate is equivalent to the documented KONE three-conductor service path | **UNKNOWN / NOT DEMONSTRATED** | KONE evidence consistently justifies 2/3/5 for the reviewed serial path, while the CableCreation female connector and PL2303GT IC expose full DCD/DSR/DTR/CTS/RTS/RI conductors | Do not treat arbitrary fully wired nine-pin mating as equivalent to the KONE three-conductor path; higher-assurance first contact should electrically exclude unreviewed conductors |
| LCEUIO unlocks LCE UI (`6.X.X`+ after 10,000 starts) and CPU serial port (`6.7.18`+), communicates actively with LCECPU with distinguishable LED states, and locks after 200 uses | **DIRECTLY CONFIRMED** | EDMS `884634en.A.2`, sections 1–3 and LED diagnostic table (page 4) | LCEUIO is active equipment, not a passive tap. Emulation, unlock and counter handling are excluded |
| KONE document/tool `884633 — LCEUIO Reinitialisation Tool` exists as an OEM reference | **OEM-REFERENCED** | Later KONE-origin LCEUIO instruction (`AS-10.22.030`) explicitly cites `884633 — LCEUIO Reinitialisation Tool`, matching the 200-use re-initialization requirement in `884634en.A.2` | Confirms existence of the referenced re-initialization tool/document only; supplies no technical content |
| `884633` protocol/content and the LCEUIO unlock algorithm | **UNKNOWN / NOT DEMONSTRATED** (**OUT OF SCOPE**) | Actual `884633` document/program/protocol was not found; `884634en.A.2` does not disclose the unlock algorithm | No unlock or re-initialization protocol is inferred, speculated, or implemented |
| Current field controller unlock state | **UNKNOWN / NOT DEMONSTRATED** | Manuals establish that LCE `6.X.X`+ locks after 10,000 starts, but cannot establish whether any specific target controller is currently unlocked or locked | Cannot be assumed before field observation and cannot be diagnosed from passive silence alone |
| An LOPCB RS232-enable switch is not a CPU561 prerequisite | **DIRECTLY CONFIRMED** | The later HUMAN-reviewed KONE instruction says the switch operation is not needed for LCECPU40/LCECPU561; `JX15138` independently makes the switch step conditional and names the LOPCB board | Do not copy an LOPCB-specific mode-switch procedure into CPU561/XDB1 preconditions |
| Classic LCE Terminal uses 9600 baud, 8 data bits, no parity and 1 stop bit | **DIRECTLY CONFIRMED** within that terminal document's scope | Historical KONE-branded LCE Terminal instructions | The existing `historical_9600_8n1` profile is evidence-based for that context only; it is not a universal CPU561/XDB1 baud contract |
| Every CPU561/XDB1 service context uses 9600/8N1 | **UNKNOWN / NOT DEMONSTRATED** | Other KONE servicing contexts use distinct profiles; the classic terminal source does not claim universality. Community evidence is mixed: 2024 reports corroborate 9600/8-bit/null-modem on LCE, while a 2026 CPU561 report says a 9600/8N1/null setup that worked on CPU40 did not enter CPU561 | No active baud scan, fallback, or inference from unrelated bootloader/gateway material; passive silence at 9600 remains inconclusive |
| An idle CPU561 XDB1 emits useful unsolicited telemetry | **UNKNOWN / NOT DEMONSTRATED** | The reviewed LCE terminal evidence is interactive and does not establish idle periodic output | A full-duration zero-byte capture is scientifically valid and inconclusive |
| Passive silence proves wrong baud, wrong pin, a broken capture, a locked port, or request/response-only behavior | **UNKNOWN / NOT DEMONSTRATED** | The same observation is compatible with all of those and other hypotheses | `PASSIVE_SILENT` must not be promoted to a hardware or protocol fault |
| CPU561 XDB1, LOPCB/XL17-style paths, older CPU serial interfaces, TTL/adapter paths, CAN and LON are interchangeable | **OUT OF SCOPE** | They are distinct physical and protocol contexts | Evidence from one path cannot fill another path's connector, electrical or lifecycle gaps |

## Explicit non-claims

This evidence freeze does **not** claim that:

- passive monitoring will produce bytes;
- the CPU serial port is currently unlocked or available;
- 9600/8N1 is universal across CPU561 firmware or service modes;
- AM-11.65.040-USK establishes a pinout, baud rate, or protocol;
- `51217204E01` explicitly labels `XDB1 pin 2 = CPU RX` or `XDB1 pin 3 = CPU TX`;
- the inferred CPU561 pin direction is directly documented;
- the CableCreation female pin table proves the CPU561-side pin direction;
- a full nine-pin direct mate is equivalent to the documented three-conductor KONE service path;
- pins 2/3/5 alone form an approved or field-ready cable;
- LCEUIO is passive or may be emulated;
- the LCEUIO unlock algorithm or `884633` re-initialization protocol is known or inferred;
- the PL2303GT data sheet specifies unstated power-up/enumeration transient voltages or proves electrical passivity;
- `SOFTWARE_RX_ONLY` (whether over Linux tty or raw-USB `usbfs`) implies `PHYSICALLY_PASSIVE`;
- `usb-serial-for-android`'s `ProlificSerialDriver` is defective (it is a general-purpose full-duplex serial driver whose extra write/reset/control-line operations LiftAssistant deliberately avoids in passive acquisition);
- a zero-byte result diagnoses hardware, wiring, baud, lock or protocol state;
- XDB1 evidence applies to LOPCB, older LCE CPUs, adapter boards, CAN or LON;
- any real controller, elevator or passenger equipment may now be connected.

The frozen artifact term `PASSIVE_SILENT` means only:

```text
requested capture interval completed
+ no nonempty userspace RX read result (tty read(2) or usbfs bulk-IN read)
+ LiftAssistant requested no active protocol transaction
= inconclusive passive-silence evidence
```

It does not prove that the controller emitted nothing on the wire, because a
host tty or raw-USB adapter path is not independent waveform evidence.

## Gate result

`LCE-R3A.0.2 COMPLETE — EVIDENCE FROZEN; NO REAL-HARDWARE AUTHORIZATION.`

Completion permits further design/review of either the software-RX-only field
assurance path or the higher-assurance R3A.0.3 physical RX-only path. It does
not itself permit R3A.0.4 bench work, opening a real `/dev/tty*` or
`/dev/bus/usb/*/*` field device, attaching to CPU561/XDB1, using LCEUIO,
unlocking an interface, transmitting terminal bytes, or starting R3A.1. Any
real field capture remains a separate HUMAN decision.
