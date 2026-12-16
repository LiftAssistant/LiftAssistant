# KONE MiniSpace service and diagnostics research

**Scope** — 2020 KONE 3000 MiniSpace, China, machine room, LCECPU561.
The question is how a maintainer identifies the supported interface, tool
and procedure for a given diagnostic task on the installed equipment.
A maintainer should be able to use the findings without running LiftAssistant.

**Open question** — Which service path, if any, supports reading the installed
controller's software identity and fault history with the available tools?
A historical menu table identifies two relevant display fields. Whether
a PC terminal can read this installation's data remains unverified.

## What is known about the installation

The [cabinet photo review](LCE_CPU561_DUPLEX_RETROFIT_RESEARCH.md#field-evidence-currently-available)
identifies a 375 LCECPU561 and a Connection 210-family gateway in the
photographed equipment. It leaves the gateway's actual connection to XDB1
unresolved. Observations of XG1/XG3 group ports do not answer that question.
Keep the two lifts' records separate, including board suffixes and software
releases. The [duplex investigation](LCE_CPU561_DUPLEX_RETROFIT_RESEARCH.md)
remains archived.

## Identify the task before choosing a tool

| Task | Evidence and limits | What would settle applicability |
| --- | --- | --- |
| Identify the controller and menu | The [Chinese CPU561 menu table, PDF p. 8](https://file.globalso.com/file_manage/4720/20251021/lce-cpu561-parameter-sheet_kone-cm-201501-2025-0050_cn.pdf#page=8) distinguishes the CPU software drawing number and release (`4-10`) from the UI table version (`4-12`). The example values belong to the document. | Match each lift's board assembly and revision, complete software identifier and UI version to the applicable menu table. The meaning of `4-48` remains unresolved. |
| Review a fault | The controller, drive and door operator may expose different records. A numeric code alone can be ambiguous. | Identify the reporting unit, its software version, the original fault entry and the corresponding fault table. Preserve event order and any subcode. |
| Determine PC service compatibility | The [service references](LCE_R3A_XDB1_EVIDENCE.md#source-register) distinguish the XDB1 port, LCEUIO interface tool, LCETERM terminal and MoGUI workflow. The older PC instructions refer to LCEKNX. | Find a service instruction covering this CPU revision, software, tool and cable, including expected indications, session exit and restoration checks. A generic USB–RS232 adapter alone does not establish compatibility. |
| Account for existing monitoring | Drawing `51217204E01` sheet 2.3 shows one Connection 210 configuration. The [monitoring references](PRIOR_ART.md#lce-r3a-monitoring-evidence-review-2026-12-16) cover other configurations too. | Match the installation drawing or documented cable endpoints to the actual monitoring path. Record monitoring availability separately from lift service. |
| Investigate abrupt door acceleration or stopping | A controller door timer does not identify the operator's motion profile. The reported change after prior maintenance gives a timeline, not a confirmed cause. | Identify the door operator board, its firmware revision, applicable service instructions and previous maintenance changes independently of the CPU release. |

## Evidence review for cabinet out-of-service control

Use the [service evidence grades and reporting checklist](PRIOR_ART.md#evidence-for-minispace-service-questions)
when resuming this investigation.

**Question** — Can an existing cabinet control on the photographed lift
produce the same out-of-service (OSS) behavior as the landing key?

- **S — field observations (2026-12-16 review).** The maintainer reports that the landing key
  suspended passenger service. A cabinet photo shows an LCE OPT board
  marked `713154 H05`. These observations establish neither the active OSS
  configuration nor the presence of a dedicated cabinet switch.
- **C — comparison.** The [LCE parameter manual](https://pt.scribd.com/document/698226278/1-LCE-Parameter-Manual-EnG-08-2007)
  (950438, 2007-08-31, pp. 53–55) distinguishes landing and option-board
  requests. Return floor and door behavior can differ. Applicability to the
  installed software remains unverified.

**Unresolved.** No matched field report shows a cabinet control producing
the same result on this installation. Look for the lift's as-built option
schedule or commissioning record identifying the installed control, with
a documented result covering passenger service, return floor and door
behavior. Keep the two lifts separate. Passenger service status alone
cannot establish safe isolation.

## Next evidence to review

Start with existing commissioning records, menu photographs and maintenance
reports for each lift. Keep serial numbers, raw logs, site photographs and
customer identifiers out of this public repository. For each proposed
procedure, record the source identifier and revision, applicable hardware,
required tool, prerequisites, expected result, stop conditions and return
to service criteria. Label missing evidence explicitly. A historical shortcut,
menu example or third-party polling strategy cannot fill those gaps.

This research does not authorize a connection, mode change, reset or parameter
edit. The current evidence does not establish a first terminal keystroke or
a recovery sequence for this installation.

## Relationship to the LiftAssistant API bridge

The [integration track](ROADMAP.md#independent-lce-passive-evidence-track)
asks how LiftAssistant can acquire, replay and map observations. Its PL2303GT
checks, PTY transcripts and R3A.1 decision belong to software integration.
They are independent of selecting a supported service procedure. A documented
service session can inform later bridge research only within its original
hardware, software and tool context. It cannot establish compatibility of
the bridge itself.
