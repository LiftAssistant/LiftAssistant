# KONE MiniSpace service and diagnostics research

**Scope** — 2020 KONE 3000 MiniSpace, China, machine room, LCECPU561.
The question is how a maintainer identifies the supported interface, tool
and procedure for a given diagnostic task on the installed equipment.
A maintainer should be able to use the findings without running LiftAssistant.

**Open question** — Which service path, if any, supports reading the installed
controller's software identity and fault history with the available tools?
The [menu visibility review](#cpu561-menu-visibility-and-4-8) records why the
version fields have yet to be observed. PC terminal access remains unverified.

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

## CPU561 menu visibility and 4-8

**2026-12-19 second review · cause unresolved.** Which CPU561 software and
access state, if any, exposes only menus `4` and `5` and only item `4-8`
within group 4? The review now separates the installed CPU561 from later
generic LCE / CPU40 menu tables. A matching revision of CPU561 document
933104 has not been recovered.

**S — maintainer report, available lift.** MENU cycled through `4`, `5`
and the floor display. One SELECT/ACCEPT at `4` left a steady `4` in the
menu field and `8` in the submenu field. The value field stayed blank.
Neither menu arrow changed the display. The maintainer confirmed the key
selection and ruled out floor 8. The photo shows menu `5`. The sequence
and steady `4-8` are reported observations. No counter value, CPU release,
UI revision or access state was read. The other lift's `F1 0126` report
belongs to a separate investigation. No causal link is established.

| Grade | Source and locator | New finding and limit |
| --- | --- | --- |
| C | [KONE SO-10.60.005, K.1, LCE interface references](https://www.scribd.com/document/1077680547/SO-10-60-005-en-K-1-1-electrificacionMINISPACE) | Assigns **933104** to LCECPU561 and **813131** to LCECPU40. A 2022 KONE commissioning instruction still lists 933104 for CPU561, but does not publish the menu table. |
| C | [KONE LCE pocket book TC05115W3-EN, B, 2011-11-15](https://pdfcoffee.com/carte-tehnician-parametrii-erori-setari-si-componente-lce-pdf-free.html) | Identifies the CPU561 reference as **933104 issue L**. Its group 4 table goes from `4-4` to `4-9`; it has no `4-7` or `4-8`. It lists `4-10`, `4-11`, `4-12`, and UI version 8.35. This proves that `4-8` is not stable across CPU561-era menu revisions, but does not describe the 2020 software. |
| C | [KONE parameter manual 950438, menu 5-3](https://www.scribd.com/document/698226278/1-LCE-Parameter-Manual-EnG-08-2007) | Defines historical `Prot` values after 10,000 starts: 1 for LCEVOI, 2 for LCEADJ and 3 for LCEKNX access. Thus `Prot=3` is an interface/access requirement, not merely a generic “permission level.” This manual is for the older LCE menu lineage and does not by itself define CPU561 UI 9.30 behavior. The exact `MT-prot` semantics remain unlocated. |
| D | [Chinese workbook, display group 4, rows 7–12](https://www.renrendoc.com/paper/466804223.html) | Lists `4-8` as a persistent six-digit brake-test counter and `4-12` as UI 9.30. It is a 2025 personal upload with no document number or revision. It uses `813140 6.0.4` as the CPU software example; a [KONE LCE compatibility table](https://gf-ascenseurs-documentations-29.webself.net/file/si598832/download/lce%20pocket-fi9017543.pdf#page=4) maps 813140 to LCECPU40. This does not prove the workbook excludes CPU561, but prevents treating it as 933104 without another source. |
| C | [KONE AS-10.22.028 C, 2015-07-22, §§6.3–6.7](https://www.scribd.com/document/977669458/AS-10-22-028-en-C-2-main) | Separates normal elevator software from the CPU561 SD-card programmer. With an SD card and programmer application, the display enters named states such as `INFO`, `SAVE`, `LOAD`, `UPDA` and `SHAF`, with a documented LED pattern. The site's numeric `4 → 5` cycle is not this programmer UI. The same instruction names `LCE_ROW.mem` for MiniSpace Europe/Asia but gives no installed release. |
| C | [KONE LCE CPU fault 250/251 recovery instruction, 2020, §4](https://www.kone.co.nz/Images/OM-Fault%20250%20251%20Recovery%20Instructions_tcm47-118266.pdf#page=2) | Before an NVRAM reset, the technician is told to record parameter groups `1`, `3`, `5`, `7` and `8`, and the procedure explicitly refers to LCECPU561. This is not an exhaustive main-menu inventory—it omits display group 4 and the fault log—but it proves that the intended unrestricted maintenance session is not intrinsically limited to groups 4 and 5. It does not document the precondition or visual signature of an unlocked UI. |
| C | [KONE KDM installation instruction AM-11.65.042 K, 2016-08-12, §12.6.3](https://file.globalso.com/file_manage/4720/20251021/kdm-drive-system-for-kone-monospace-installation-instruction_kone-cm-am-11-65-042_20160812-2025-0021_en.pdf#page=133) and [KDM parameter-list extract](https://www.scribd.com/document/731520209/Monospace-500-Eznav-Am-01-01-439-Usk-1) | Establishes a real automatic brake-test mechanism: DCBG 2.32 or later can run it every 3–10 minutes for the test, diagnostic 126 subcode 6023 is a pass and 2071/2072 are failures; KDM real-time signal 75 is an automatic-brake-test counter. This makes a brake-test count technically plausible on a late LCE/KDM installation, but neither source maps it to CPU561 menu `4-8`. |
| D | [Chinese CPU561 SD-card guide](https://www.scribd.com/document/777716390/SD%E5%8D%A1%E4%BD%BF%E7%94%A8%E8%AF%B4%E6%98%8E%E4%B9%A6-2024-09-13-02-06-12) | Gives `933102 ROW 8.2.4` as one software-file example and distinguishes ROW, NA and NC images. It is a later third-party upload, not a controlled release list. It is useful only to prevent conflating the **933104 menu document** with an example **933102 application-software drawing**; it does not identify the 2020 site's release. |
| B | [LKDS KONE interface firmware archive, version 6.2.2, 2015-12-02](https://lkds.ru/firmware/archive/334/) | A third-party controller/interface implementer's changelog explicitly lists KONE unlock-key calculation, full CPU561 communication over a closed channel, session-integrity checking with a checksum and an SVT debug-menu command over that channel. This is implementation evidence that CPU561 access can involve a session-level protocol state beyond printed `Prot / MT-prot` columns. It does not identify the cabinet UI's locked-menu signature and does not establish compatibility with the site's software. |
| C | [KONE AS-10.22.030, §1, p. 3](https://www.scribd.com/document/906148973/AS-10-22-030-main-en-1) and [LCEUIO manual](https://www.manualslib.com/manual/4330040/Kone-Lceuio-Dongle.html?page=3) | Confirm UI locking after 10,000 starts for covered LCE 6.x.x and later software and include LCECPU561 in the interface-opening tool scope. Neither source states which menus remain visible when locked. |
| B | [VatorTrader technician report, 2024-03-06](https://www.vatortrader.com/forums/ubbthreads.php?Board=1&main=6501&type=thread&ubb=printthread) | Reports that a KONE CPU showing only menus `5` and `7` is locked and asks for CPU version before choosing UIO or KNX. It is a firsthand technician statement, but the CPU and software were not identified and the menu signature differs from this site. |
| C | [OTIS technical circular CT-063, 2010-03](https://pdfcoffee.com/desbloqueo-kone-2-pdf-free.html) | Describes a MiniSpace after 10,000 trips as unable to interact with the programming/status menus. It is a third-party technical circular and shows another lock presentation, not the observed `4 → 5` cycle. |
| D | [Bilibili “LCE主板解锁” clip](https://www.bilibili.com/video/BV1eW4y1a7wi/) | The 15-second clip is a static unlocking advertisement/instruction image. It contains no before/after menu recording and cannot support a `4-8` lock signature. |

**What this review excludes.**

- **Simple protection-level filtering is insufficient.** In the UI 9.30
  workbook, `4-7`, `4-8`, `4-9`, `4-10` and `4-12` all have
  `Prot / MT-prot = 3 / 5`. A rule using only those two columns would not
  retain `4-8` while hiding the others.
- **An arrow-key fault is insufficient.** It could explain an unchanged
  submenu but not why MENU itself exposes only groups `4` and `5`.
- **The 10,000-start lock is not yet a matched signature.** It is real, and
  the short menu range makes a restricted state plausible, but the recovered
  cases show no interaction or `5 / 7`, not `4 / 5` plus `4-8`.
- **The blank value field is not a brake result.** It does not establish a
  zero count, an active brake test, a brake fault or even that this CPU561
  revision assigns the brake counter to `4-8`.
- **The SD-card programmer state is excluded by display form.** The documented
  CPU561 programmer uses named states such as `INFO`, `SAVE`, `LOAD` and
  `UPDA`, not the normal numeric `4 → 5` cycle.
- **“CPU561 normally has only 4 and 5” is contradicted.** KONE's 2020
  CPU561 recovery instruction requires access to parameter groups `1`, `3`,
  `5`, `7` and `8` before reset. That source does not say how the UI was
  opened, so it supports restriction but does not identify the restricting
  mechanism.
- **The existence of automatic brake testing does not prove the `4-8`
  mapping.** The KDM instruction and parameter list establish the mechanism,
  diagnostic and drive-side counter; the only recovered source assigning that
  count to LCE `4-8` remains the unversioned UI 9.30 workbook.

**Working interpretation.** The evidence now favors a **restricted normal
UI session**, not an SD-card/bootloader screen and not a normal CPU561 menu
design. The remaining mechanisms are access lock, authorization/session state,
project-specific build or an additional eligibility/visibility rule not
printed in the generic table. A real third-party CPU561 implementation
confirms unlock-key and session handling on the closed communication channel,
but does not map that state to cabinet-menu visibility. The 10,000-start lock
is the strongest documented mechanism in that family, but its exact
presentation still does not match the recovered cases. No member of the family is proved. The
displayed `4-8` is useful as a version/access fingerprint. Its brake-counter
meaning is technically plausible because KDM has automatic brake testing and
a counter, but remains provisional until a matching 933104 revision or
same-release CPU561 case is found.

**Next discriminating evidence.**

1. Recover 933104 later than issue L, especially the revision matched to the
   installed CPU release, and record its header, UI version and group 4 rows.
2. Find a CPU561 **before/after LCEUIO access** record that captures the whole
   main-menu cycle and the first group-4 item. A match of locked
   `4 → 5 / 4-8 blank` and unlocked `E, 1, 3, 4, 5, 6, 7, 8` would directly
   settle the access-lock hypothesis.
3. Identify the source document behind the UI 9.30 workbook. A document
   number of 933104 would support CPU561 applicability; 813131 or a CPU40
   software header would make it only a cross-model comparison.
4. Obtain the complete CPU software string and UI revision from a previous
   service report, backup label or already-supported read-only record. Keep
   three identifiers separate: CPU561 board assembly, 933104 menu-document
   revision and application-software drawing/release.
5. If another untouched CPU561 at the same project exists, record only the
   non-invasive menu cycle and display pattern for comparison; do not assume
   that the two cars have identical software or access state.

Until those items are available, record the site state as **restricted menu,
cause unknown**. Do not use it as authorization for a connection, unlock,
reset, parameter edit or running test.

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
