# LCECPU561 duplex retrofit research archive

**Status:** ARCHIVED_RESEARCH — NO_FIELD_AUTHORIZATION

**Reviewed:** 2026-12-15

## Purpose

This document archives the bounded investigation into whether two existing KONE
LCECPU561-controlled lifts that currently operate independently can be converted
to shared landing calls and dynamic duplex dispatch while reusing as much
installed hardware and cabling as possible.

The investigation was driven by a real field configuration, but this file is a
research record, not a site work instruction, wiring diagram, commissioning
procedure, or authorization to modify passenger equipment.

The main question was narrowed from:

> Can two independent CPU561 lifts be made into a group without replacing the
> controllers?

to:

> Which already-installed resources are sufficient for an ordinary KONE
> CPU561 embedded duplex, and under what conditions could the retrofit require
> no newly purchased hardware or cable?

The archived result separates vendor-documented architecture, field-photo
evidence, real maintenance/community cases, and unresolved site-specific facts.

---

## Terminal conclusion

The strongest supported normal KONE architecture for the later
CPU561/LCEGTWO2 generation is an **embedded duplex/group with two distinct
communication planes**:

~~~text
       group landing-call network
Lift A LCEGTWO2 ================= LCEGTWO2 Lift B
                    XG1

       group communication between controllers
Lift A LCECPU561 ================= LCECPU561 Lift B
                    XG3
~~~

For this generation:

- LCEGTWO2/XG1 is the group landing-call network;
- CPU561/XG3 is the controller-to-controller group communication network;
- CPU561 already integrates the group-CAN function; a separate legacy LCECAN
  board is not inherently required for an ordinary CPU561 duplex;
- KGC/E-Link belongs to a separate monitoring/large-group/special-function
  path and is not a prerequisite for an ordinary two-car embedded duplex.

Older LCE material documents a **standard duplex** that used only the
LON/LCEGTW layer while special/advanced duplex added CAN. That architecture is
real, but the evidence chain from 2011 onward and later CPU561/KDM commissioning
material consistently describes the two-network XG1+XG3 group architecture.
The historic single-network standard duplex must therefore not be assumed to
remain the correct retrofit target for a 2020-era CPU561 installation without
exact software/project evidence.

The practical zero-purchase interpretation is:

~~~text
existing CPU561 controllers
+ existing group-capable LCEGTWO2 assemblies
+ an already-installed, completely spare and electrically suitable
  inter-cabinet physical cable
+ correct project-specific embedded-group commissioning
= potentially zero newly purchased hardware/cable
~~~

If no suitable existing inter-cabinet medium exists, the physical communication
link must be added. No parameter setting can create dynamic dispatch between
two controllers that exchange no information.

---

## Field evidence currently available

HUMAN-supplied field photographs were reviewed during the investigation. The
photos are not copied into this repository.

The photographs directly establish or strongly support the following:

- at least one photographed controller is a KONE 375 LCECPU561;
- an LCEGTWO2 board is present in the photographed cabinet;
- the photographed CPU561 group-port area shows no normal XG3 group cable
  attached at the visible XG3A/XG3B positions;
- the photographed LCEGTWO2 shows visible XG1A/XG1B connectors without a normal
  group interconnection attached;
- a KONE Connection 210-family remote-monitoring gateway is present;
- additional Ethernet equipment/cabling is visible in the cabinet;
- at least one Ethernet cable disappears into concealed conduit, so its remote
  endpoint cannot be determined visually from the available photographs.

The photographs do **not** establish:

- that both cabinets have identical LCEGTWO2 assembly suffixes;
- that both LCEGTWO2 assemblies are the group-control-panel G03 variant;
- that no other hidden cable exists between the cabinets;
- that the visible Ethernet cable connects the two lift cabinets;
- that both controllers are on the same local Ethernet;
- that Ethernet is used for native LCE embedded-group communication;
- that Connection 210 can replace XG1/XG3 for ordinary CPU561 duplex control.

Accordingly the correct current field statement is:

> No standard XG1/XG3 inter-cabinet group link has been demonstrated by the
> available photographs, and no alternative inter-cabinet communication path
> has yet been proven.

This is intentionally narrower than claiming that the cabinets are physically
isolated.

---

## Why the visible Ethernet does not solve the native duplex question

The investigation repeatedly considered whether already-installed Ethernet
equipment, buried network cable, or Connection 210 could eliminate the need for
a native group link.

The durable result is:

- ordinary CPU561 embedded group communication is documented on CPU561 XG3;
- group landing-call networking is documented through LCEGTWO/LON/XG1;
- the existence of an Ethernet switch or a shared IP network does not cause
  stock CPU561 embedded-group software to use Ethernet for group dispatch;
- Connection 210 is a real KONE remote-monitoring/networking device, but
  monitoring connectivity is not equivalent to a supported landing-call/group
  execution interface;
- KONE digital-service material distinguishes ordinary LCE connectivity from
  active Elevator Call/API paths that may require additional API-specific
  equipment/software.

Therefore:

~~~text
two cabinets share Ethernet
!=
CPU561 embedded duplex exists
~~~

Ethernet becomes relevant only if a separately validated upper-layer dispatcher
or supported API path exists. No such production-ready path has been
demonstrated for this site.

---

## Vendor-document evidence chain

### Older standard-duplex evidence

Historical KONE LCE/MiniSpace material describes an older standard duplex in
which ordinary duplex operation is handled through the LCEGTW/LON layer, while
special/advanced duplex and larger groups additionally use CAN.

This proves that a one-network KONE duplex architecture existed historically.
It does not prove that the target 2020-era software still supports that exact
operating mode.

Representative reviewed material:

- KONE MiniSpace/LCE technical material:
  https://www.scribd.com/document/725546012/1-6-with-KDH-drive
- China/MonoSpace installation material:
  https://www.scribd.com/document/1016191814/AM-01-01-072-CHN-main-en-A-1

### CPU561 two-network group evidence

Later KONE documentation separates the group functions:

- LCEGTWO2 G03: control-panel assembly used to interconnect the landing-call
  networks of lifts in duplex/group operation;
- CPU561 XG3: group communication network between control panels;
- CPU561 XG4: monitoring / E-Link / KGC-related communication.

Representative reviewed material:

- KONE LCE product description:
  https://www.scribd.com/document/1077680547/SO-10-60-005-en-K-1-1-electrificacionMINISPACE
- KCM831 with KDM drive final commissioning:
  https://www.scribd.com/document/628847337/Perform-Final-Commissioning-Kcm-831-Control-With-Kdm-Drive-Monospace-500-and-700-Ecosystem-Mr-And-Transys
- 2017-era CPU561/LCEGTWO2/KDM wiring-drawing evidence:
  https://www.scribd.com/document/894897519/SAP0350219319-LCE-A1-A2-F-2-1

### Group software evidence

CPU561 parameter material documents group identity and embedded-group
functionality, including elevator identity inside a group, group size, group
type, embedded-group modes, later CPU561 immediate landing-call allocation, and
landing-call transfer/reallocation behavior.

This establishes that the dynamic dispatch logic is a CPU561 software
capability rather than a function that inherently requires a separate KGC for
a normal two-car group.

Representative reviewed material:

- CPU561 parameter sheet:
  https://file.globalso.com/file_manage/4720/20251021/lce-cpu561-parameter-sheet_kone-cm-201501-2025-0050_cn.pdf
- LCE installation/commissioning manual:
  https://file.globalso.com/file_manage/4720/20251021/lce-system-installation-and-commissioning-manual_kone-cm-200807-2025-0047_cn.pdf
- LCE group commissioning training:
  https://www.renrendoc.com/paper/217437679.html

This research archive intentionally does not reproduce field parameter values as
an operational recipe. Project-specific commissioning remains a field procedure
with separate authorization.

---

## Real field/community evidence

The research did not rely only on manuals.

### CPU561 + LCEGTWO2 real duplex field case

A Russian LiftForum maintenance thread describes an actual paired KONE
installation using 375 LCECPU561 + LCEGTWO2. The two cars shared landing-call
service while the technician investigated abnormal top/bottom landing-call
behavior. The eventual issue was traced to landing-call wiring/assignment
rather than the absence of a separate group computer.

Source:

https://lift-forum.ru/board/index.php/topic,933.msg85771.html

Follow-up:

https://lift-forum.ru/board/index.php/topic,933.480.html

Evidence use:

- directly corroborates CPU561 + LCEGTWO2 paired operation;
- corroborates shared landing-call behavior;
- demonstrates that landing-call mapping/wiring remains an independent
  commissioning concern.

It does **not** document a zero-purchase simplex-to-duplex retrofit.

### KCM831 group communication/configuration maintenance cases

VatorTrader maintenance discussions describe real KCM831 group failures where
XG3 connectivity and group configuration materially changed the behavior of
other cars in the group. Other reports describe an existing duplex returning to
normal after group identity/configuration was re-established.

Representative sources:

https://www.vatortrader.com/forums/ubbthreads.php?Number=16698&ubb=showflat

https://www.vatortrader.com/forums/ubbthreads.php?Number=34872&ubb=showflat

Evidence use:

- confirms XG3 is operational group communication, not merely monitoring;
- confirms software/group identity can break or restore an existing group;
- confirms configuration alone can repair a group when the physical group
  infrastructure already exists.

It does **not** prove that two physically unconnected simplex controllers become
a group through parameters alone.

### Single-control to paired-control retrofit evidence

Public Chinese project/contract material describes a large-scale retrofit from
independent control to two-by-two paired control across 56 lifts. This is useful
evidence that post-installation single-control-to-duplex conversion is a real
engineering activity.

Source:

https://max.book118.com/html/2019/0616/5102133241002044.shtm

The public material does not establish CPU561, KONE controller generation, exact
BOM, or whether existing spare conductors were reused. It must not be promoted
to a CPU561 zero-material case.

---

## Zero-purchase retrofit: exact decision boundary

A **zero-purchase** retrofit remains possible only if all of the following are
independently established:

1. both installed controllers are compatible CPU561 software/hardware revisions
   for one embedded group;
2. both installed landing-network assemblies are the correct group-capable
   LCEGTWO2 variants for the project;
3. a complete inter-cabinet physical medium already exists and is genuinely
   spare;
4. that medium meets the electrical, topology, termination, isolation and EMC
   requirements of the required group networks;
5. project-specific landing-call/floor/service mappings can be commissioned
   consistently;
6. the work is carried out and validated under the required maintenance/safety
   controls.

The current research has **not** established items 1–4 for both cabinets.

Therefore the current result is:

**ZERO_PURCHASE_DUPLEX = POSSIBLE_BUT_UNPROVEN**

not READY and not IMPOSSIBLE.

---

## Known physical-cable references

KONE parts data corroborates that normal group communication uses dedicated
cable assemblies rather than an Ethernet patch lead:

- KM713256 family: LCECAN-LCECAN;
- KM756706G01: LCECAN-to-LCECAN cable associated with XG3;
- KM806500 family: LCEGTWO-to-LCEGTWO;
- KM837061G01: LON network cable between LCEGTWO boards;
- older KM713255G01: duplex/LCEGTW interconnection evidence.

These part numbers are useful for architecture comparison and procurement
research. They do not by themselves define the electrical suitability of an
arbitrary spare cable, and this document intentionally contains no pin-to-pin
substitution recipe.

KONE Parts:

https://parts.kone.com/

---

## What has been ruled out

### Pure-parameter dynamic duplex with no information exchange

No credible complete field case was found where two CPU561 controllers with no
inter-controller or shared group communication path gained true shared landing
calls and dynamic car allocation solely by changing parameters.

The reason is structural rather than merely evidentiary: dynamic dispatch needs
current information about group state. Group parameters identify/configure a
group; they do not manufacture a communication medium.

Classification:

**NO_SUPPORTING_CASE_FOUND; NOT_A_VIABLE_PRIMARY_PLAN**

### Ethernet switch alone

A switch or IP path does not provide KONE native embedded-group semantics.

Classification:

**NOT_A_NATIVE_DUPLEX_SUBSTITUTE**

### Connection 210 alone

Connection 210 demonstrates that the controller can participate in remote
monitoring/networked services. The current evidence does not establish
Connection 210 as a drop-in replacement for native XG1/XG3 duplex links.

Classification:

**MONITORING/NETWORK_PATH_PRESENT; GROUP_SUBSTITUTION_UNPROVEN**

### Hard-wiring two landing buttons together

This does not create dynamic allocation and may make both cars respond.

Classification:

**NOT_GROUP_DISPATCH**

---

## Why the public retrofit evidence is sparse

The shortage of detailed public simplex-to-duplex tutorials should not be
interpreted as evidence that duplex installations are rare.

The evidence suggests several structural reasons:

1. many duplex groups are specified at initial project design and commissioned
   as ordinary installation work rather than documented as retrofits;
2. KONE project-specific electrical drawings are delivered with the control
   equipment and contain details not present in generic manuals;
3. field knowledge is frequently exchanged through technicians, vendor support,
   private messaging groups and site documentation rather than public issue
   trackers;
4. reusing spare conductors is inherently site-specific and therefore unlikely
   to become a universal vendor procedure;
5. public forum history is biased toward failures, so group topology is often
   inferred from troubleshooting reports rather than clean installation
   write-ups.

This explains why the research can strongly establish the normal architecture
while still lacking a published example of the exact zero-purchase retrofit
being investigated.

---

## Relationship to LiftAssistant

This investigation does not change LiftAssistant Core semantics and does not
create an LCE write path.

It reinforces several existing project decisions:

- observation authority and execution authority are separate;
- OEM group dispatch and LiftAssistant-owned car selection are separate dispatch
  ownership models;
- vendor-native group/lift identifiers do not create CarId;
- a reported landing-call/group state does not create command authority;
- a future supervisory-group implementation must fail safely when its
  communication path is unavailable.

The native KONE embedded duplex remains a useful real-world reference for group
semantics, but LiftAssistant does not need to reproduce the KONE XG1/XG3
protocols in Core.

The independent LCE read-only track remains separate.

---

## Research stop condition

This topic is now **archived**, not indefinitely open.

Do not restart broad searches for hidden group parameters, Ethernet-only
duplex, Connection-210-only dispatch, or generic third-party group products
unless new evidence changes the decision boundary.

Reopen this research only if at least one of these appears:

1. the exact assembly suffix of **both** installed LCEGTWO2 boards;
2. the exact software release/revision of **both** CPU561 controllers;
3. positive identification of a complete spare inter-cabinet cable and its
   electrical construction;
4. a project-specific KONE wiring drawing for the two subject lifts;
5. a credible field report documenting a CPU561 simplex-to-duplex retrofit with
   an explicit material/cable list;
6. supported local/API evidence that an already-installed device can perform
   the required group dispatch without native XG1/XG3.

Until then the engineering decision remains:

~~~text
certain normal solution:
    project-compatible CPU561 embedded duplex
    using XG1 landing-call networking + XG3 group communication

possible zero-purchase variant:
    reuse already-installed suitable inter-cabinet medium

unproven:
    whether such a suitable medium and compatible board/software combination
    already exist at the subject installation
~~~

---

## Non-claims

This archive does **not** claim that:

- both photographed cabinets were fully inspected;
- both LCEGTWO2 boards are G03;
- the visible buried Ethernet cable connects the two cabinets;
- Cat5e/Cat6 is automatically an approved substitute for any KONE group cable;
- one physical cable may safely carry both networks without project-specific
  electrical review;
- the historic LON-only standard duplex is supported by the target 2020
  software;
- group parameters alone create communication;
- Connection 210 exposes a supported local group-control API;
- any passenger lift may be rewired or commissioned from this document;
- the research establishes regulatory acceptance, certification or field
  safety.

---

## Terminal status

**ARCHIVED_RESEARCH — NORMAL CPU561 DUPLEX ARCHITECTURE ESTABLISHED; ZERO-PURCHASE SITE FIT UNPROVEN; NO FIELD AUTHORIZATION.**
