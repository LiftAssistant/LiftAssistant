# Prior art and research policy

## M6A controlled intent semantics

CiA's [417 application profile](https://can-cia.org/can-knowledge/cia-417-series-profile-for-lift-control-systems) and the implementer's [CANoopEn demonstration](https://xyntos.ch/en/canopen/configuration/) distinguish a landing call from its acknowledgement. [ASHRAE BACnet Lift](https://bacnet.org/wp-content/uploads/sites/4/2022/08/Add-135-2012aq.pdf) separates call registration, assignment, car position and door-side properties. [Open-RMF LiftRequest](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftRequest.msg) carries a requested floor and requester session and [LiftState](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg) reports a lift's available floors and observed progress. These support separate call and operation identities, typed receipts, explicit execution coverage, and observation-based satisfaction.

| Reviewed interface | Request and holder | Arrival, cancellation, failure and recovery implications |
| --- | --- | --- |
| [CiA 417 / CANoopEnDemo](https://github.com/xyntos-ch/CANoopEnDemo) | Panel call and separate call-controller acknowledgement | The demonstration confirms acknowledgement independently from arrival. The example provides no generic holder, retry or restart contract to import. |
| [Open-RMF](https://osrf.github.io/ros2multirobotbook/integration_lifts.html) | Supervisor mediates shared requests. LiftRequest carries session, destination and release | LiftState is separate observed evidence. Mode and door semantics remain adapter context. The message contract supplies no generic per-operation deduplication or restart proof. |
| [Octa LCI](https://github.com/octarobotics/lci-rmf-adapter) | RMF shared session and adapter-local origin/destination representation | Arrival uses floor and door evidence. Front/rear suffixes and backend ride encoding vary. Portable retry/recovery guarantees were not established. |
| [QuikSync](https://github.com/quikbot/open-rmf-adapters-quiksync/tree/main/packages/lift_adapter_quiksync) | Per-lift session occupant lock, request execution identifier and conflicting-session rejection | Server report reconciles the adapter's holder view. Release and lock TTL belong to the controller integration. No blanket safe-resend claim follows from owning a session. |
| [Plynth](https://github.com/plynthbuild/plynth-robot-kit/tree/main/plynth-ros2/src/plynth_rmf_adapter) | Passage ID and robot-specific decisions | Same-ID retries, observed arrival, and distinct cancel-before-boarding versus exited handling. Heartbeat period and passage wire fields stay local. |
| [KONE RMF OPC integration](https://github.com/chart-sg/lift_kone_opccontroller) | Controller holder session, per-lift floor and door-side configuration | Configured I/O timeouts and separate status publication support treating failed delivery separately from physical outcome. No controller restart guarantee was established. |

[Kafka protocol fencing](https://kafka.apache.org/35/design/protocol/) is supporting evidence for stable retry identity and a bounded active generation. [AWS Device Shadow](https://docs.aws.amazon.com/iot/latest/developerguide/iot-device-shadows.html) provides a separate desired/reported pattern. The virtual lab adopts typed correlation, authority fencing and observation reconciliation. Vendor topic names, physical safety actions, door encoding/holding, service registration, timeouts, offline/emergency policy, transport response codes and production restart guarantees stay outside the canonical vocabulary.

[Kafka's message format](https://kafka.apache.org/21/implementation/message-format/) retains producer sequence information for partition duplicate checking. The analogous local scope is the controlled car. Its execution watermark can fence retired operation IDs without coupling admission across independent cars.

## M6C dispatch-ownership finding

The accepted M6B.3 KONE Sandbox evidence demonstrated a group-owned
source/destination request with no car selector and later
`allocated_lift_deck` evidence, but no proven mapping from that value to a
LiftAssistant `CarId`. In contrast, official Open-RMF
[`LiftRequest`](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftRequest.msg)
names a lift before execution and reports progress separately through
[`LiftState`](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg).
The [KABAM/CHART KONE RMF adapter](https://github.com/KABAM-Robotics/lift_kone_adapter)
is implementation evidence that a multi-lift KONE group can be translated into
that named-lift interface; it does not make its adapter-local translation a
vendor-neutral rule. The separate
[KONE OPC integration](https://github.com/chart-sg/lift_kone_opccontroller)
is car-specific evidence, so capability follows the configured backend rather
than the vendor name.

[Octa LCI](https://github.com/octarobotics/lci-rmf-adapter) retains explicit
lift/requester context and adapter-local origin/destination translation while
separating requests from observed results. [QuikSync](https://github.com/quikbot/open-rmf-adapters-quiksync)
uses explicit session/execution correlation and performs vendor translation
behind its connector. These reinforce correlation and boundary separation, but
their transport, retry, locking, platform and lifecycle policies are not Core
semantics.

Together the evidence supports dispatch ownership as a real independent axis:
LiftAssistant-owned selection produces the existing car-specific `Intent`,
whereas an external owner receives a car-free service request and may provide a
mapped assignment later. LiftAssistant therefore reuses its `Pending ->
Assigned(CarId)` call lifecycle, requires explicit native-to-logical mapping and
uses a separate dispatch-scope authority grant. Vendor identity, credentials,
transport acknowledgement, assignment and physical completion remain distinct.
This M6C decision is internal and reversible.

## M5 read-only lifecycle corrections

- [Kubernetes object UIDs](https://kubernetes.io/docs/concepts/overview/working-with-objects/names/#uids) and [systemd invocation IDs](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html) distinguish stable names from individual lifetimes. [Kafka producer fencing](https://kafka.apache.org/35/design/protocol/) rejects superseded producers using current identity/epoch. LiftAssistant takes the fresh opaque incarnation and current-token fence. Its token carries no numeric epoch or event order. Bounded replay artifacts can check uniqueness separately.
- [DDS 1.4 deadline and liveliness QoS](https://www.omg.org/spec/DDS/1.4/PDF) distinguish an instance update contract from writer liveliness. [ROS 2 QoS](https://raw.githubusercontent.com/ros2/ros2_documentation/kilted/source/Concepts/Intermediate/About-Quality-of-Service-Settings.rst) also separates deadline, liveliness and connection matching. In the observed Hotel feed, one subscription carries multiple lifts. An application arrival timer keyed by explicit lift binding can revoke one car while the feed still receives data. Discovery evidence belongs to the current subscriber. Recreating that subscriber leaves the adapter incarnation and existing ordering intact.
- [Kubernetes controllers](https://kubernetes.io/docs/concepts/architecture/controller/) scope reconciliation to linked entities. [Open-RMF LiftState](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg) identifies a lift and supplies its own floor list. LiftAssistant scopes mapping faults to the configured entity and treats unbound names as diagnostic evidence. Feed transport and impossible adapter failures retain their wider scope.
- [Open-RMF LiftState](https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg) supplies available floors per lift. [ASHRAE BACnet Lift object](https://bacnet.org/wp-content/uploads/sites/4/2022/08/Add-135-2012aq.pdf) describes individual lift and door/landing characteristics. An observed RMF floor set can therefore fit inside the configured building floor universe without defining execution capability.
- [OpenTelemetry error handling](https://opentelemetry.io/docs/specs/otel/error-handling/) isolates observability failures from application work. An optional Capsule write is a one-shot diagnostic side effect after semantic invalidation. The Host reports a write error and continues according to source/transport disposition.

This file is a compact research index for semantic and interface design. It is not a specification and must not become a substitute for implementation.

Verified/reviewed: 2026-11-16

## When prior-art research is required

Do targeted research before introducing or materially changing:

- core elevator-domain semantics;
- call lifecycle/state vocabulary;
- capability models;
- normalized diagnostics/fault semantics;
- protocol/standard mappings;
- external/public API or schema concepts;
- adapter/runtime boundary semantics;
- configuration concepts that may later become public;
- terminology that existing standards may already define.

Research is recommended, but not mandatory, for:

- internal Rust API organization;
- TUI/UX details;
- test organization;
- performance implementation choices.

Research is normally unnecessary for:

- clear bug fixes;
- formatting/renames;
- local refactors that preserve semantics;
- straightforward implementation of already-approved semantics.

## Source priority

Prefer sources in this order:

1. official standards / standards-body documentation;
2. official project repositories and documentation;
3. documented vendor/public APIs;
4. mature community implementations and issue/discussion history;
5. blogs/posts only when stronger sources are unavailable.

Do not treat a single external project as authoritative for LiftAssistant.

## Research output discipline

Research should answer only what is needed for the next working vertical slice.

For each meaningful semantic design question, capture briefly:

- what existing terminology/concepts exist;
- what is directly reusable;
- what does not fit LiftAssistant and why;
- any important divergence LiftAssistant intentionally makes;
- whether the decision is still internal/reversible or is approaching a HUMAN-REVIEW boundary.

Do not create long research reports unless the topic genuinely requires one.

A useful rule:

~~~text
research enough to avoid reinvention
-> implement
-> validate
-> only then deepen research if the implementation exposes ambiguity
~~~

## M6B.2 isolated CANopen/CiA 417 validation findings

The M6B.2 prior-art pass deliberately separates normative profile material, executable peers, Linux transport behavior, and test-evidence practice.

- **Normative baseline.** CiA states that CANopen Lift CiA 417 version 2.0.0 was published in 2011 and can be downloaded free of charge. The revised 2026 draft proposal series (including 2.4.0 parts and the 2.3.0 pre-defined-PDO part currently listed by CiA) is member-only. M6B.2 therefore freezes 2.0.0 as the default normative baseline and requires exact part/version/checksum provenance before profile-specific implementation. A future legally available edition requires a separate HUMAN decision rather than silent drift.
  - https://www.can-cia.org/can-knowledge/cia-417-series-profile-for-lift-control-systems
  - https://www.can-cia.org/news/pr-english?tx_news_pi1%5Baction%5D=detail&tx_news_pi1%5Bcontroller%5D=News&tx_news_pi1%5Bnews%5D=295
- **Virtual transport.** Linux documents `vcan` as a virtual local CAN interface that transmits and receives CAN frames without CAN controller hardware. CANopenNode/CANopenLinux explicitly supports SocketCAN and documents testing without a real CAN interface through Linux virtual CAN. This supports an isolated protocol experiment, not any conclusion about electrical timing or controller/transceiver behavior.
  - https://docs.kernel.org/networking/can.html
  - https://github.com/CANopenNode/CANopenLinux
- **Independent CiA 417 peer.** Xyntos CANoopEn/CANoopEnDemo provides Apache-2.0 Linux/SocketCAN CiA 417 examples, including a lift hall-call panel and lift call-controller sample. This makes it useful as an independently running executable peer. Its constants, mappings and behavior remain implementation evidence, not the normative definition of CiA 417.
  - https://github.com/xyntos-ch/CANoopEn
  - https://github.com/xyntos-ch/CANoopEnDemo
  - https://xyntos.ch/en/canopen/samples/
  - https://xyntos.ch/en/canopen/configuration/
- **Evidence practice.** PX4 bench testing treats simulation and hardware as different evidence layers, requires bounded timeouts and explicit PASS/FAIL outcomes, and retains timestamped raw evidence. Zephyr Twister separates terminal test status from structured recordings and can preserve nested JSON records alongside ordinary logs. M6B.2 borrows only these test-evidence disciplines: bounded waits, provenance, structured verdicts and raw-artifact separation. It does not import either project's runtime architecture.
  - https://docs.px4.io/main/en/test_and_ci/bench_testing
  - https://docs.zephyrproject.org/latest/develop/twister/twister_statuses.html
  - https://docs.zephyrproject.org/latest/develop/twister/harness/console.html

LiftAssistant deliberately does **not** infer that a CAN socket write is application acknowledgement, that a CiA 417 acknowledgement is physical completion, or that a source-native CAN identifier is a LiftAssistant identity/authority token. It also does not add a general CANopen framework merely because the isolated validation needs an external peer.

## Current elevator-domain references

### CiA 417 — CANopen application profile for lift control systems

Official overview:
https://www.can-cia.org/can-knowledge/cia-417-series-profile-for-lift-control-systems

Use it to understand existing lift-control functional boundaries and terminology such as call controller, car drive controller, car door controller, car position, load measuring, and related virtual-device concepts.

Do not copy CANopen transport/object-dictionary details into LiftAssistant Core semantics.

### BACnet elevator objects / landing calls

Official ASHRAE addendum introducing elevator-related object concepts:
https://www.ashrae.org/File%20Library/Technical%20Resources/Standards%20and%20Guidelines/Standards%20Addenda/135_2012_aq_20160302.pdf

Use it as prior art for elevator-group representation, landing-call status/control, group membership, and building-facing semantics.

Do not assume BACnet's object model should become LiftAssistant's internal architecture.

### ETSI SAREF4LIFT

Official ETSI technical specification:
https://www.etsi.org/deliver/etsi_ts/103400_103499/10341011/02.01.01_60/ts_10341011v020101p.pdf

Ontology portal:
https://saref.etsi.org/saref4lift/v2.1.1/

Use it to compare domain vocabulary, lift entities, states, operating concepts, faults, doors, stops, and semantic interoperability terminology.

Do not treat ontology structure as a mandatory runtime data model.

### Open-RMF lift integration

Official lift request message:
https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftRequest.msg

Use it as prior art for how an upper-layer system requests lift service, identifies sessions/requesters, specifies destination floors, and separates requester semantics from lift implementation.

Open-RMF is robotics/building-infrastructure middleware, not the target architecture for LiftAssistant. Reuse concepts only where they fit.

The official Hotel lift plugin provides reliable `lift_requests` input and separate reliable `lift_states` output. Its granted requester session remains in reported state, and releasing that holder is a distinct `REQUEST_END_SESSION` request. The plugin rejects an unavailable floor with a simulator warning rather than a typed per-request rejection message. M6B.1 therefore keeps the holder as adapter-local correlation, uses independent observed state for physical reconciliation, performs an explicit session release before a second same-floor lifecycle, and treats a request with neither acceptance nor completion evidence as indeterminate at a host-owned deadline. It does not manufacture a rejection receipt or reinterpret the holder as a LiftAssistant Principal, grant, Intent, or source session.

Official plugin source: https://github.com/open-rmf/rmf_simulation/blob/main/rmf_building_sim_gz_plugins/src/lift.cpp

### Redfish — architectural prior art, not lift-domain semantics

Developer hub:
https://redfish.dmtf.org/

Use Redfish only as architectural inspiration for separating stable semantic models, implementation backends, schemas/examples, registries, and interoperability profiles.

Do not import Redfish resource models into LiftAssistant.

## Current M2 research targets

Before finalizing M2 call-lifecycle semantics, compare at least:

- CiA 417 call/controller concepts;
- BACnet landing-call/group concepts;
- SAREF4LIFT terminology for lift state/operation;
- Open-RMF request/session concepts.

The purpose is not to force one standard's lifecycle onto LiftAssistant. The purpose is to avoid inventing conflicting terms unnecessarily and to document deliberate differences.

M2 remains internal/reversible unless a public normative schema is being frozen. Freezing or materially changing a normative public schema remains HUMAN-REVIEW.

## M2 call-semantics finding

Targeted review for M2.1 found that BACnet represents landing calls as currently active group-level calls and separately exposes calls assigned to a lift; CiA 417 treats call control as a distinct functional element; SAREF4LIFT primarily supplies lift/device/state/command vocabulary rather than a request lifecycle; and Open-RMF uses requester-provided session identity for a robot's lift session rather than identity for each landing call.

LiftAssistant therefore uses deterministic per-call identity and the internal lifecycle `Pending -> Assigned(car) -> Serving(car) -> Completed`. This deliberately models persistent orchestration state above a runtime, rather than copying a transport object, ontology shape, or requester session. The terminology remains an internal, reversible implementation decision; it is not a frozen public schema.

## M2 dispatch-explanation finding

CiA 417 diagnostic objects, BACnet lift fault/status/mode properties, and SAREF4LIFT fault/state concepts describe device or protocol observations. Open-RMF likewise keeps lift requests separate from reported lift state. A car being busy, outside Normal mode, missing a capability, or losing a deterministic distance tie-break is an orchestration decision explanation, not necessarily a lift fault or alarm.

LiftAssistant therefore keeps M2 dispatch explanations separate from normalized equipment diagnostics: candidate mode, busy status, capability availability, distance, rejection reasons, and `OnlyEligible`/`Nearest`/`CarIdTieBreak` selection basis. This remains an internal, reversible Core result rather than a standards mapping or policy DSL.

## M2 served-floor configuration finding

BACnet defines a universal floor number as a bottom-up contiguous building index and uses it for floor text, positions, stops, and landing calls. SAREF4LIFT separately models car-stop spaces, building spaces, door connection points, and car services, which can express topology beyond a flat floor range. CiA 417 keeps call/input/position functions behind implementation-independent virtual-device interfaces.

LiftAssistant M2 needs only the demonstrated common denominator: a canonical ordered nonempty set of served `Floor` values. Core validates membership and terminal hall-call direction from that set. It intentionally does not yet model public floor names, doors, car-specific service maps, spatial graphs, or BACnet array indexes; those require real adapter/integration evidence.

## M3 simulator rejection-injection finding

BACnet elevator `Fault_Signals` and SAREF4LIFT `FaultSignal`/fault-state concepts represent observed lift or equipment fault conditions, while SAREF4LIFT models commands separately. Open-RMF likewise separates lift requests from reported lift state. A deliberately rejected simulator intent is therefore not evidence of a controller, drive, door, safety-chain, or other equipment fault.

LiftAssistant keeps the M3 control as an explicit one-shot simulator-only intent rejection. It surfaces through the existing runtime submission error path, leaves Core call state pending for deterministic retry, and never produces a normalized equipment fault/alarm. The control and its developer trace event remain internal and reversible; they are not a public diagnostic schema or protocol mapping.

## M4 recorded Open-RMF state-mapping finding

The official Open-RMF `LiftState` message reports a lift name, string floor labels, current/destination floor, discrete door and motion states, available/current modes, and the session granted control. `DOOR_MOVING` does not distinguish opening from closing. `MOTION_UP`/`MOTION_DOWN` do not carry continuous position. `MODE_HUMAN`/`MODE_AGV` describe RMF interaction modes, while the same field also reports fire, offline, and emergency states.

LiftAssistant therefore requires an explicit string-label-to-`Floor` configuration and first maps recorded fields into canonical partial evidence. A floor label remains a floor reference; moving directions remain known without inventing continuous position; `DOOR_MOVING` remains movement with unknown direction; Human/AGV/Emergency values remain source-specific context rather than LiftAssistant operating modes. Declared source unknowns remain explicit evidence, while unrecognized enum values and unadvertised or unconfigured labels remain structured mapping errors. The resolver preserves a floor reference as floor-level `CarLocation::Floor` and promotes state only when every required operational field is established; it does not manufacture a continuous at-floor coordinate. The input remains an in-memory recording with no ROS dependency, live transport, request publication, or normative protocol schema.

Official message source: https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg

## M4 live Open-RMF destination/busy finding

The official `LiftState` message reports `current_floor`, `destination_floor`, and motion independently, while the separate `LiftRequest` message uses `destination_floor` as a requested floor. Neither message defines the mere presence of a reported destination as proof that a lift is currently occupied or moving. Official Hotel simulation evidence additionally showed unchanged idle snapshots with current floor and destination both equal to `L1`, stopped motion, and a closed door.

LiftAssistant therefore keeps reported destination separate from Engine call ownership and uses the smallest conservative dispatch rule supported by both sources: motion, Engine Assigned/Serving state, unknown destination, or a known different destination are Busy evidence; a stopped car reporting its current floor is not Busy from that field alone. This remains internal and reversible rather than a generalized activity model.

Official sources:
- https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg
- https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftRequest.msg

## M4 recorded BACnet Lift-object mapping finding

The official ASHRAE Addendum 135-2012aq defines a Lift object whose externally
visible properties include required `Car_Position`, `Car_Moving_Direction`,
`Car_Door_Status`, and `Out_Of_Service`, plus optional `Car_Mode` and
`Next_Stopping_Floor`. `Car_Position` is a universal floor number rather than a
continuous position. `Car_Door_Status` is an array because a car may have multiple
doors. Most importantly, object `Out_Of_Service=true` means the BACnet object is
decoupled from the represented lift and no longer tracks or controls it; this is not
the same assertion as a lift car operating in LiftAssistant `OutOfService` mode.

LiftAssistant therefore uses an explicit universal-floor-number configuration,
keeps position as a floor reference, aggregates door status only when all mapped
doors agree, and retains the exact per-door/status/mode/object values as source
context. A decoupled object produces unknown position, motion, door, and mode
evidence regardless of the values still present in its other properties. Only
clearly equivalent car modes map into current internal operating modes; other
standard BACnet modes remain source-specific. The implementation is an internal
typed projection of decoded property values, not a BACnet object/packet model,
transport, write client, or conformance profile.

Official source: https://www.ashrae.org/File%20Library/Technical%20Resources/Standards%20and%20Guidelines/Standards%20Addenda/135_2012_aq_20160302.pdf

## Cross-domain production architecture references

These are architectural prior art, not LiftAssistant domain standards.

### OPC UA DataValue

Official reference:
https://reference.opcfoundation.org/specs/OPC-10000-4/7.11

Useful idea: a value is accompanied by status/quality and source/server timestamps rather than treated as an unqualified scalar. Use this as prior art for observation provenance/quality; do not copy OPC UA types wholesale.

### ROS 2 QoS: Deadline, Liveliness, Lifespan

Official design:
https://design.ros2.org/articles/qos_deadline_liveliness_lifespan.html

Useful idea: freshness expectations, publisher liveliness and sample lifespan are distinct concepts. This is relevant to deciding when elevator observations are still usable.

M5.2 applies that distinction without copying a DDS policy into Core. The official ROS 2 design defines Deadline as an allowed interval between messages, Liveliness as entity-aliveness reporting, and Lifespan as sample validity. LiftAssistant's first RMF supervision therefore uses an explicitly configured adapter/host payload-silence interval only after payload has actually flowed. Subscriber creation or discovery alone remains separate evidence, source timestamps are not the host clock, and a missed interval revokes live operational truth rather than asserting an elevator fault. This remains internal and source-specific rather than a universal deadline or stable health schema.

### ROS 2 DDS domain bounds

Official ROS 2 documentation derives DDS domain IDs from 16-bit UDP port allocation: the possible DDS-backed range is 0 through 232, while narrower ranges are recommended on each platform to avoid ephemeral-port conflicts. M5.4 runtime validation exposed that the current RustDDS version performs its default-port arithmetic in `u16` and panics above that possible maximum. LiftAssistant now rejects values above 232 both at its headless CLI and RMF transport boundary. This is transport input validation, not a new LiftAssistant domain semantic or a claim that every value through 232 is operationally conflict-free on every host.

Official source: https://github.com/ros2/ros2_documentation/blob/rolling/source/ROS-Framework/nodes/About-Domain-ID.rst

### Kubernetes controllers/reconciliation

Official documentation:
https://kubernetes.io/docs/concepts/architecture/controller/

Useful idea: controllers repeatedly reconcile desired state against observed current state rather than assuming one command permanently establishes reality. Use only the control-loop principle; LiftAssistant is not a Kubernetes-style distributed control plane.

### OpenTelemetry semantic stability

Official semantic-convention documentation:
https://opentelemetry.io/docs/specs/semconv/general/semantic-convention-groups/

Useful idea: semantic groups progress through explicit maturity/stability levels and stable groups are not casually broken. This is prior art for future LiftAssistant semantic maturity/versioning.

Additional production patterns such as diagnostic registries, integration quality profiles, process sandboxing, update rollback and sanitized diagnostic bundles should be researched only when their implementation milestone becomes READY.

## M7 RMF gateway implementation review

M7.0 reviewed the 2026-11-20 current source of five concrete elevator integrations before freezing the first process boundary. These projects are implementation prior art, not normative authorities:

- Open-RMF `lift_adapter_template` (`ca5445ad14a7b38fa6f7333bcee0bb586406baba`) owns one lift API, accepts only requests for its configured lift, rejects unsupported floors, polls state independently, and reports the granted RMF session through `LiftState`. Its template deliberately leaves controller connectivity and command semantics to the integrator; it has no durable operation record and its synchronous API calls can share the ROS executor path.
- KABAM/CHART `lift_kone_adapter` (`9bc3a87a01eea66c606e0a256e1cd8a8c60bc596`) owns KONE token renewal, topology discovery, WebSocket state monitoring and request IDs. It demonstrates that one adapter can own shared building/group transport for several cars. It also logs credential material and uses wall-clock/reconnect loops without a durable command identity, so its credential handling, retry constants and outcome claims are explicit anti-patterns for LiftAssistant.
- Octa `lci-rmf-adapter` (`a91b2ada76e98d763809621e5b5ca2638369edf7`) separates MQTT receive activity, availability and command contexts, uses locks/conditions and monotonic elapsed time, and keeps state publication alive through a dedicated receiving path. Its device-specific availability/session behavior is not evidence for LiftAssistant authority, receipt or retry semantics.
- QuikSync `open-rmf-adapters-quiksync` (`e4d797c500664526ae51858156ce757f124c3680`) has one process manage multiple lifts, separates background WebSocket state pumps from request routing, reads secrets from a file, refreshes tokens, bounds reconnect/backoff, and supplies an explicit execution ID to a server that documents idempotent deduplication. LiftAssistant reuses the separation and explicit-correlation lessons, but does not copy its HTTP API, Auth0/session-manager authorization or retries because plain RMF topic publication provides no equivalent deduplication proof.
- CHART `lift_kone_opccontroller` (`158b5925544e1d9f7270c1fceb552aad1d65e1f8`) keeps configured per-lift floors and uses OPC acknowledgement/state reads after writes, with command work moved to per-request threads while periodic state polling continues. Its blocking tag sequences, process-local busy/session flags and lack of crash recovery are not sufficient production operation ownership.

The compatible common denominator is narrow: the gateway owns backend transport, credentials, reconnect, native correlation and backend readiness; observation ingestion continues independently of command-channel work; unsupported mappings fail explicitly; and retries are allowed only when that backend proves idempotency or non-submission. Transport identity and credentials do not grant LiftAssistant authority. M7 therefore keeps Principal/grant, `IntentId`, receipt, canonical observations and physical reconciliation in Engine, records unresolved work durably before an RMF publish, and never automatically resends it after restart. A ROS publish remains local delivery evidence, not a controller receipt or physical completion.

Source repositories:

- https://github.com/open-rmf/lift_adapter_template
- https://github.com/KABAM-Robotics/lift_kone_adapter
- https://github.com/octarobotics/lci-rmf-adapter
- https://github.com/quikbot/open-rmf-adapters-quiksync
- https://github.com/chart-sg/lift_kone_opccontroller

## KONE MiniSpace service and diagnostics

For local UI, tool selection, controller diagnostics and door operator
questions, use the [MiniSpace service research record](KONE_MINISPACE_SERVICE_RESEARCH.md).
The LCE sections below evaluate evidence for LiftAssistant integration.

### Evidence for MiniSpace service questions

Start with the existing service record, prior findings and available field
records. State one unresolved question and what evidence could change the
answer. Reopen a settled point only for new evidence, conflicting reports or
a different hardware or software revision.

Search by document number and revision, PCB marking, assembly number,
software release and OEM feature code. Follow references into applicable
service and training manuals, project handover drawings, specialist repair
forums, field videos and archived technical sites. Try the terminology used
by local technicians in Chinese and other relevant languages. Trace reposts
to their origin and count copies of one account once.

Grade **each claim** by what the source can establish. Public availability
alone says nothing about the quality of the evidence.

| Grade | Evidence | What it supports |
| --- | --- | --- |
| S | Direct observation on the target lift, original photo, log or measured result | Only what was visible or measured on that lift under the recorded conditions |
| A | Applicable OEM instruction or drawing matched to equipment, region and revision | Documented design or supported procedure within that scope |
| B | Firsthand technician report or recording with identifiable equipment, actions and outcome | What happened in that case, including failures |
| C | Related model, different revision or comparable project | Comparison and hypotheses to check locally |
| D | Unsourced claim, incomplete anecdote, repost or search snippet | Leads or secondary corroboration only |

A drawing can establish a design. A field case requires an observed outcome.
For safety-critical work, verify the applicable OEM instructions and site
safety procedures independently of any reported success.

For each update, record briefly:

- **New finding** — what changed since the previous review and the grade of each claim.
- **Source and case** — cite the original reference, revision and page or timestamp.
  Include the equipment, software, tool, initial state, action and observed result
  where available. Mark unknowns and distinguish proposals from completed work.
- **Applicability** — compare with the target lift and include failures,
  contradictory evidence and any remaining differences.
- **Open question** — if unresolved, say so and name the smallest piece of
  evidence that would settle it. More copies of the same claim add no progress.

## Vendor and controller openness comparison (2026-12-20)

This comparison separates two meanings that must not be collapsed:

1. **Building-integration openness** — a documented BMS, robot or cloud interface
   can expose calls and high-level status.
2. **Controller/service openness** — a maintainer can obtain applicable manuals,
   inspect local diagnostics and use a documented or standardized local interface
   without depending on the original manufacturer's cloud account.

A vendor can score well on the first and poorly on the second. A visible
Ethernet, serial or CAN connector is not evidence of usable access; the required
protocol, credentials, subscription, tool and controller/software applicability
must also be established.

| Platform family | Building-integration evidence | Controller/service evidence | Current research assessment |
| --- | --- | --- | --- |
| NEW LIFT FST-2XT / FST-2XTs | Ethernet, serial/modem and monitoring interfaces are documented | Public installation/commissioning manual documents USB, RS-232 pinout, CANopen Lift (CiA 417), Ethernet, microSD logging and controller menus | **Strong research candidate.** Public hardware and commissioning detail is unusually complete. Confirm the installed option set and tool/password boundary before assuming write access. |
| Schmersal Böhnke + Partner bp408 | Ethernet and WinMOS monitoring/remote menu support | Two CiA 417 CANopen Lift buses, USB, Ethernet, RS-485 DCP and RS-232 gateways are documented; commissioning material describes CAN device inspection and optional USB-CAN/CANwizard use | **Strongest verified open-maintenance candidate in this review.** Standardized buses and public commissioning material reduce vendor lock-in, but safety-critical writes still require the applicable procedure and authority. |
| Inovance/Monarch NICE3000new | Modbus and IoT are advertised for monitoring/building use | Official public product material lists downloadable user, function, installation and commissioning guides plus PC host software, operator panel and mobile-app commissioning | **Best realistic China-market candidate found so far.** The next gate is to verify the exact model's public Modbus object/register coverage and whether the required host software is obtainable without a vendor account. |
| Shanghai STEP AS380 / AS380S | No general public building API was established in this pass | Official product pages publish full operating manuals and identify full-CAN serial architecture | **Good practical candidate for manual/menu research.** CAN wiring alone is not an open application protocol; passive decoding and third-party tooling remain unverified. |
| Shenyang Bluelight BL2000 ecosystem | Cloud and group-control products exist | The manufacturer maintains a large public download library with group-controller, board and interface manuals; board documents expose CAN wiring and settings | **Good practical candidate for component-level research.** Public documentation is materially better than the large OEM service layer, but no standardized controller-wide protocol was established. |
| Arkel ARCODE | CAN-connected remote/hand terminal and IoT products are offered | Official material documents CANbus commissioning, system-wide handheld access, test menu and parameter backup/update | **Promising independent-controller candidate.** The current public evidence does not establish an open object dictionary or unrestricted tool access. |
| Schindler CoLab | Public developer portal advertises cloud and on-site APIs, including Transit Management and on-site BACnet packages | No public controller commissioning/service interface was established | **High integration openness, low proven service openness.** Suitable when an owner purchases the integration package, not as evidence that the controller is open. |
| Otis Integrated Dispatch / Otis ONE | Official cloud or on-premise robot API; stated compatibility with most Otis elevators since 2000 | Production use is a contracted product and controller compatibility varies; no public service protocol was established | **Useful productized integration, not open maintenance.** The on-premise option is a real advantage over cloud-only paths. |
| KONE APIs / E-Link / Connection gateways | Public API documentation exists; E-Link exposes OPC DA/BACnet | Equipment data requires an eligible KONE maintenance customer and API agreement; E-Link is configured by KONE; no public CPU561 service protocol or third-party credential path is established | **Application layer partly open, local service layer closed.** A connected gateway such as Connection 210 does not help a replacement maintainer without network service and authorization. |
| TK Elevator MAX Customer API | Public developer portal documents equipment/service data, API keys and tokens | Access is tied to a subscription/contract; no equivalent public controller-service interface was established | **Good cloud developer surface, weak evidence for independent local maintenance.** |
| Mitsubishi READY CONNECT | Official Ethernet gateway integrates calls/status with external building systems | The gateway is a product interpreter for selected Mitsubishi controller families; no public raw controller protocol was established | **Gateway openness only.** Better than hardwired relays for a purchased project, but not a general third-party service path. |
| Hitachi connected services | Robot/building integration and remote services are publicly described | No general public developer or local commissioning protocol was established in this pass | **Lowest verified public openness in this comparison.** Revisit only with a specific controller and applicable project documents. |

The strongest standards-level evidence is CiA 417. The CiA states that it
specifies controller/unit interfaces, process data, configuration and diagnostic
objects, enables devices from different suppliers, and supports open maintenance.
Version 2.0.0 remains available from CiA; the 2026 version 2.4.0 draft is
member-only. Consequently, "uses CAN" is not enough: a prospective target should
prefer **explicit CiA 417/CANopen Lift support** over a proprietary CAN bus.

### Target-selection rule for future field research

Select by **controller platform and evidence package**, not the logo on the car:

1. Prefer an owner-authorized training, decommissioned or bench controller.
2. In China, first inspect NICE3000new, AS380/AS380S and BL2000-family cabinets;
   record the exact controller, software and peripheral revisions before choosing.
3. Prefer public installation/commissioning manuals, a documented local read
   interface, obtainable tools, standard CiA 417 or documented Modbus, and a spare
   or offline setup.
4. Treat Ethernet, RS-232, RS-485 and CAN connectors as unproven until protocol,
   pinout, electrical layer, access state and tool availability are all matched.
5. Reject a target whose only path is an OEM cloud gateway tied to the previous
   maintenance contract. That repeats the Connection 210 failure mode.
6. Keep passive observation separate from parameter changes and control. Real
   passenger-elevator writes remain HUMAN-REVIEW work.

Official primary sources reviewed:

- https://www.can-cia.org/can-knowledge/cia-417-series-profile-for-lift-control-systems
- https://www.can-cia.org/news/pr-english?tx_news_pi1%5Bnews%5D=295
- https://www.newlift.de/controllers-details/fst-2xt-en.html
- https://www.boehnkepartner.de/fileadmin/content/boehnke-partner/downloads/bp408_broschuere_en.pdf
- https://www.inovance.com/global/content/details_815_403274.html
- https://www.stepelectric.com/product/12.html
- https://www.sylg.cn/index.php/Download/download?classid=15
- https://www.arkel.com.tr/en/urunler/arcode-integrated-lift-control-unit/arcode-en
- https://developer.schindler.com/
- https://www.otis.com/products-services/products/otis-integrated-dispatch
- https://www.kone.com/en-us/advanced-people-flow-solutions/kone-apis.html
- https://www.kone.com/en-us/advanced-people-flow-solutions/kone-e-link.html
- https://developer.ea.tkelevator.com/
- https://mitsubishielevator.com/products/solutions-services/readyconnect

## Cross-brand Monarch modernization evidence

Reviewed 2026-12-21 after the CPU561 field investigation exposed the practical
risk of an intact elevator becoming difficult to maintain when OEM tooling,
authorization, or replacement electronics are unavailable.

This is not just a generic claim that a universal controller could be adapted.
Inovance's official *Monarch Modernization Solution* lists the elevator models
it says have already been modernized:

- Mitsubishi SP-VV/SP-VF/GPS-CR/GPS-I/II/III/HOPE-I/II/KPM/SG-VF;
- Hitachi GVF/GVF-II/GVF-III/YPVF/HGP/NPX/UAX/NPM;
- Toshiba CV55/CV60/CV100/CV150/CV160/CV180/CV190/CV320/CV330;
- Otis TOEC30/TOEC40/TOEC60/SPEC90/SKY/STAR/GEN2/5000/3100/3200;
- KONE MonoSpace and MiniSpace;
- Schindler MB-DS/300P/300C-MMR; and
- ThyssenKrupp TE-E/TE-HP/TE-GL1.

Evidence grade: **A for the existence and technical scope of Inovance's
published solution; B for the claim that every listed model has a completed
field installation**, because the model matrix is still a supplier publication
and does not name every site or acceptance record.

The same primary document contains several concrete engineering configurations:

1. **KONE MX10 disc machine:** retain the 1.75 m/s, 800 kg, 10.1 kW MX10
   traction machine; use a NICE-CW1 cabinet, dedicated PG-D1 software,
   HT-BMQ-MX modernization encoder and a dedicated optical Z-signal assembly.
   The COP, hall calls, car-top inspection box and pit box are replaced.
2. **Otis GEN2 high-voltage steel-belt machine:** retain the 513 V DAA20220AJ
   machine and use a customized NICE9000 cabinet with controllable rectification
   to raise the DC bus from the 380 V supply. The operating and call equipment is
   replaced.
3. **Toshiba CV60 low-voltage machine:** retain the 170 V TM40 machine and size
   the integrated controller above the motor power. The document says the same
   method applies to early Mitsubishi and Hitachi low-voltage machines.
4. **Schindler 3300AP steel-belt machine:** a complete NICE-CW1/COP/HOP/car-top/
   pit package is specified around the retained FMB130-4B512 machine.
5. **Drive-only route:** the ME320 is documented as a replacement drive while
   the original controller remains. Listed compatibility includes ThyssenKrupp
   MC1/MC2 and an explicit Xizi Otis SIEI-drive case.

An independent owner-side procurement record provides a useful cross-check.
Harbin Pharmaceutical Group's 2023 tender specifies two Shanghai Mitsubishi
freight elevators whose traction machines and doors are repaired and retained,
while the VVVF control cabinets, COPs, hall calls, car-top/pit boxes, encoder,
shaft wiring, travelling cables, sensors, door motors/inverters and light
curtains are replaced. The controller/COP/HOP/car-top/pit equipment is expressly
specified as Monarch. This is **A-grade evidence of a real, named modernization
procurement scope**, but not proof of final acceptance: the published page says
the tender ended and requires payment after successful operation acceptance; it
does not publish the acceptance certificate.

Therefore keep four routes distinct:

| Route | Retained | Replaced | Meaning for LiftAssistant |
|---|---|---|---|
| Full electrical transplant | shaft, car, rails, counterweight, often machine and doors | controller, COP/HOP, car-top/pit I/O, cables and sensors | the usual meaning of “old big-brand elevator converted to Monarch” |
| Drive replacement | OEM controller and machine | obsolete inverter/drive | preserves more OEM logic and interfaces |
| Broad modernization | viable mechanical structure only | electrical system and selected machine/door components | approaches a new electrical elevator inside the old shaft |
| OEM-custom Monarch platform | brand-new elevator platform | not a retrofit | proves supplier acceptance, not an old-elevator conversion |

These sources support treating an open, replaceable controller ecosystem as a
credible late-life fallback for KONE LCE equipment. They do **not** justify
prematurely converting the 2020 MiniSpace under investigation: its present
F1/0126 and restricted local menu still require diagnosis. Conversion becomes
rational only after comparing restoration cost, access/tooling availability,
remaining mechanical life, regulatory scope, and the engineering burden of
recreating all safety and landing interfaces.

Primary sources:

- Inovance, *Monarch Modernization Solution*, document
  19120024-CY_A01:
  https://portal-file.inovance.com/owfile/ProdDoc/CY/19120024-CY/A01/19120024-CY_A01%E3%80%8AMonarch%20Modernization%20Solution%E3%80%8B-EN-20210713.pdf
- Harbin Pharmaceutical Group, “中药二厂货梯改造维修采购公开招议标公告”,
  2023-12-27:
  https://www.hayao.com/hezuo/info/3154

## Independent modernization-controller landscape

Reviewed 2026-12-21 to test whether LiftAssistant's practical entry point may be
independent controller specialists rather than direct integration with every
major OEM controller.

The result supports that direction, but “independent” is more accurate than
“small”. Several suppliers began as specialist controller makers and were later
acquired by larger industrial groups. Their commercial incentive is different
from a vertically integrated elevator OEM: they must interoperate with machines,
drives, doors, position systems and fixtures supplied by other companies, and
must be maintainable by independent contractors.

| Supplier/platform | Verified modernization capability | Maintenance/integration exposure | Preliminary LA relevance |
|---|---|---|---|
| MCE (US, now Nidec) iControl/Motion | Says its controls have modernized almost every equipment type; supports AC, PMAC and DC machines | Formal “non-proprietary” owner rights; built-in diagnostics; manuals, drawings, parts and training available without an exclusive maintainer; BMS-Link exposes BACnet/IP monitoring and limited control | **Very high** for an owner-access and BMS integration reference model |
| Böhnke+Partner (Germany, Schmersal) bp408 | Universal traction/hydraulic controller; replacement kits and controller migration products | Two CiA 417 CANopen-Lift networks, Ethernet, USB, RS-485 DCP and RS-232 gateways for Modbus/BACnet; remote menu and USB backup | **Very high** as the clearest standards-based adapter target |
| NEW LIFT (Germany) FST-2XT MOD/FST-3 | MOD package is designed to retain or connect existing drives, door controllers and shaft equipment | CANopen for drive/door, Ethernet, serial interfaces, extensive logging; Elevision offers an API to operator solutions, but internal field bus and cloud interfaces remain vendor-controlled | **High**, subject to obtaining local protocol/API access |
| Smartrise (US) C-series | Documented MRL modernization projects and broad legacy retrofit positioning | Local Ethernet monitoring, XML export, RS-485 DAD, BACnet/LiftNet/custom integrations and mobile parameter tools; no annual DAD software subscription claimed | **High**, with protocol disclosure/partner access still to verify |
| Hydroware (Sweden) H2/TractionElite/HydroElite | Reuses lift structure and supports hydraulic and traction modernization; documented completed owner projects | CANopen-Lift, local Wi-Fi, diagnostic history and a monitoring interface described as adaptable to other systems; also promotes HydroCloud | **Medium-high**, especially for hydraulic/European projects |
| GAL (US) GALaxy IV | Non-proprietary controller for geared, PMAC gearless, DC gearless and MRL traction, up to 60 floors/8 cars | Built-in diagnostics and training, but no equally clear public machine-readable API found in this pass | **Medium-high** as modernization hardware; API work required |
| Arkel (Türkiye, now Innovalift) ARCODE | Complete integrated controller/drive for geared, gearless, MRL and machine-room systems; global modernization business | CAN-based distributed equipment and broad encoder support, but the public CAN description is not proof of CiA 417 or an open application protocol | **Medium** until controller/monitoring protocol access is verified |
| Lester Controls (UK) ALMEGA II | Multiple real modernization references, including integration with retained equipment and reuse of DC geared/gearless machines | PC diagnostics and configurable controllers; public API/standard field-bus evidence is weaker | **Medium** and potentially useful through a supplier partnership |
| STEP (China) C7000/MOD200 | Dedicated retrofit cabinets, automated retrofit-plan tooling and named modernization cases | Mobile commissioning and networked control, but public local API and protocol guarantees remain unclear | **Medium-high in China** if a direct engineering partnership is possible |

Important primary-source findings:

- MCE explicitly defines non-proprietary equipment as universally maintainable:
  no mandatory external proprietary service tool, parts available for inventory,
  training/support/manuals/drawings available to all, and direct support to the
  owner's chosen maintainer. BMS-Link exports controller data to third-party BMS
  over BACnet/IP and provides car position, calls, doors, direction and service
  modes; some control functions are available.
- bp408 exposes two CiA 417 networks for car and shaft/group devices. This is
  materially stronger than a product merely saying “CAN bus”: it provides a
  standardized object model that matches LiftAssistant's existing CiA 417 work.
- NEW LIFT's FST-MOD explicitly targets existing drives, door controllers and
  shaft installations. FST-2XT has CANopen drive/door interfaces, Ethernet,
  serial service and removable logging; Elevision advertises an API, although
  it is not established as a completely open local API.
- Smartrise exposes useful operational data and third-party integration, but its
  DAD and monitoring products should not be called open source or protocol-open
  without additional documentation.
- Hydroware combines component reuse with CANopen-Lift and explicitly states that
  its monitoring can be adapted to other systems, but its cloud dependency and
  licensing must be checked.
- Arkel's scale is no longer “workshop small”: its 2023 pro-forma revenue was
  about EUR 62 million with roughly 410 employees before Innovalift completed
  its acquisition in 2025. This illustrates how technically strong specialist
  suppliers can be obscure to passengers while substantial inside the trade.

Architectural conclusion:

1. Do not select by brand size. Select by **owner access, documented local
   interfaces, interchangeable field devices, parts availability, training and
   protocol stability**.
2. An independent controller is a credible LiftAssistant hardware abstraction
   layer, but only if it does not reproduce OEM lock-in.
3. The first outreach/bench candidates should be:
   **bp408/CiA 417**, **MCE/BACnet**, **NEW LIFT**, **Smartrise**, followed by a
   China-market **Monarch or STEP** controller obtained with documented
   engineering access.
4. LiftAssistant should issue audited supervisory commands while certified
   controller hardware retains motion, brake, door-lock and safety-chain
   authority.
5. Require an “LA-ready” evidence checklist before calling a controller open:
   offline operation, owner-held credentials, local read API, documented command
   scope, exportable parameters and logs, firmware/parts continuity, and no
   mandatory exclusive maintenance contract.

Primary sources:

- MCE non-proprietary commitment:
  https://moen.nidec.com/elevators/motion-control-engineering/about-mce
- MCE BMS-Link BACnet integration:
  https://moen.nidec.com/elevators/Motion-Control-Engineering/Products/Monitoring-Solutions/BMS-Link
- Böhnke+Partner bp408:
  https://www.boehnkepartner.com/en/products/control-systems/bp408
- NEW LIFT FST-MOD:
  https://www.newlift.de/controllers-details/fst-mod-3ba05038.html
- NEW LIFT Elevision 4.0:
  https://www.newlift.de/elevision-4-0-291.html
- Smartrise DAD:
  https://smartrise.us/product-details/35/data-acquisition-device-%28dad%29
- Hydroware TractionElite MRL:
  https://hydroware.global/products/tractionelite-mrl/
- GALaxy IV:
  https://www.gal.com/wp-content/uploads/2022/10/GALaxy-IV-Traction-Controller-Flyer.pdf
- Arkel/Innovalift acquisition:
  https://www.innovalift.com/17/7/innovalift-completes-acquisition-of-arkel/
- STEP modernization case:
  https://en.stepelectric.com/Solution_detail/86.html
- CiA 417 overview:
  https://www.can-cia.org/can-knowledge/cia-417-series-profile-for-lift-control-systems

## LCE legacy recorded/read-only compatibility

Reviewed 2026-11-20 for the independent LCE-R0 research slice. The KONE-origin
*LCEUIO Dongle User Manual* (EDMS 884634en.A.2, first issue 2006) establishes
the LCECPU/LOPCB diagnostic-interface and lock boundary and places LCETERM
behind that boundary; it does not establish terminal table grammar. Current
ELFIN eleon S1 installation material and EDNL Sense documentation independently
show commercial monitoring over KONE LCE diagnostic/RS232 paths. ELFIN's MQTT
Consumer API 4.0.0 exposes normalized floor, movement, door, status and error
information, but that normalization is interoperability evidence rather than a
description of the LCE wire format.

The weaker-provenance historical *LCE Terminal Using Instructions* documents
read families `STA`, `CMD`, `CAL`, `GRP`, `MDE`, and `N`. It also documents
active call, memory and parameter operations, so availability of read tables
does not imply write authority. The durable mapping lessons are narrow:

- level, advance-position and destination fields have distinct meanings;
- speed and direction must agree before motion is known;
- controller calls and fault identifiers are context, not LiftAssistant calls,
  equipment diagnosis or operating mode;
- group lift and node identifiers require explicit logical-car binding;
- commercial normalized output cannot fill gaps in historical table semantics.

The focused evidence matrix, source URLs and exact implementation limits are in
[`LCE_RECORDED_READONLY_COMPATIBILITY.md`](LCE_RECORDED_READONLY_COMPATIBILITY.md).
The result is `RECORDED_READONLY_PARTIAL`: an original-synthetic recorded parser
is justified, while serial transport, raw capture compatibility, hardware and
production claims are not.

### LCE-R1 community-corpus finding

A bounded 2026-11-21 search covered public web/code indexes, elevator forums and
file/document indexes. The strongest field evidence remains the
[2013 KCM831 report](https://www.vatortrader.com/forums/ubbthreads.php?Board=1&main=913&type=thread&ubb=printthread):
its author says HyperTerminal text capture saved real LCE parameter and LON
output. [Later discussion](https://www.vatortrader.com/forums/ubbthreads.php?Number=37544&ubb=showflat)
corroborates field use and private circulation of instructions. Neither page
publishes the captured `.txt` bytes, and no independently verifiable public raw
capture file was located.

The durable distinction is `capture existence evidence != capture content
evidence`. Historical manual samples can justify family vocabulary,
line-oriented/paginated expectations and preservation of prompt/banner/echo
context, but not a universal byte grammar, exact newline/echo behavior or
variable-row termination. LCE-R1 therefore keeps its accepted three-row input
as a LiftAssistant-authored normalized fallback, preserves raw/native/canonical
levels separately, and leaves real-capture compatibility unclaimed. The full
classification and projection/Core-gap matrices are in
[`LCE_RAW_TERMINAL_COMPATIBILITY.md`](LCE_RAW_TERMINAL_COMPATIBILITY.md).

### LCE-R2 interface/profile/session finding

The KONE-origin [LCEUIO manual, EDMS 884634en.A.2](https://v6-file.globalso.com/file_manage/1579/20240913/kone-service-tool.pdf)
establishes an LCE interface/lock boundary, an RS232 CPU561 connection and
LCETERM pass-through, but not target availability or terminal grammar. KONE
AM-11.65.040-USK independently calls CPU561 XDB1 the Serial Port. The
historical [LCE terminal instructions](https://www.scribd.com/document/379489546/LCE-Terminal-using-instructions-with-logo-KONE-pdf)
and the independent [2024 field report](https://www.vatortrader.com/forums/ubbthreads.php?Board=1&main=6770&type=thread&ubb=printthread)
support a 9600/8N1/null-modem runtime profile and `STA`/`CMD`/`MDE` vocabulary.
The manual also exposes calls, parameters, memory, roll call and interactive
pagination, so the terminal as a whole is not a read-only protocol.

The durable design lesson is `interface identity != availability`, `runtime
profile != servicing profile`, and `typed observation query != arbitrary
terminal access`. CPU561 service/SD documentation associates 115200 with the
bootloader/information path; it is not a fallback for runtime acquisition.
LiftAssistant therefore models interface state explicitly, exposes only the
three typed observation queries, requires a known boundary, records evidence
before interpretation and fails closed on unknown interaction. PTY behavior is
`LIFTASSISTANT_SYNTHETIC`; absent real raw bytes, exact prompt, echo, line
ending, timing, pagination, firmware and LCEUIO behavior remain unknown.


### LCE-R2.2 generic transport-evidence comparison

R2.2 compared the connector's TX evidence semantics with established
byte-stream and request/response interfaces rather than treating a successful
application call as proof of physical transmission:

- Rust `std::io::Write::write` explicitly permits short writes:
  https://doc.rust-lang.org/stable/std/io/trait.Write.html
- pySerial separates `write()` from `flush()`, where the latter waits for
  output completion:
  https://pyserial.readthedocs.io/en/latest/pyserial_api.html
- POSIX/Linux `tcdrain()` is a stronger "wait until transmitted" operation
  than simply handing bytes to a write call:
  https://man7.org/linux/man-pages/man3/tcdrain.3p.html
- Linux SocketCAN exposes `MSG_CONFIRM` only where the driver can provide a
  stronger local transmission-confirmation signal:
  https://docs.kernel.org/networking/can.html
- Modbus serial guidance models a single pending request and moves to response
  waiting after the request is sent:
  https://www.modbus.org/file/secure/modbusoverserial.pdf

The durable design lesson is `prepared != transport accepted != drained !=
independently observed on wire`. LiftAssistant records only the level it can
actually support. R2.2 therefore labels accepted write bytes
`TRANSPORT_ACCEPTED_TX`, starts response timeout after complete acceptance,
preserves short-write prefixes before failing closed, and leaves any future
drain/wire evidence as a separate real-transport concern. SHA-256 protects
capture integrity only; provenance authentication would require a distinct
trust/signature design and is not claimed.


### LCE-R2.3 terminal-context finding

The same historical [LCE Terminal Using Instructions](https://www.scribd.com/document/379489546/LCE-Terminal-using-instructions-with-logo-KONE-pdf)
also provides an important context distinction that is separate from serial
framing. Its main level presents a `?` prompt and test-program selectors. The
documented V-test flow then reaches `VTEST1`, where `STA`, `CMD`, `MDE`
and related V-test functions are used. Because that broader terminal also
contains active functions, `interface responded` cannot be equated with
`observation query is valid in the current terminal context`.

R2.3 therefore treats `?` only as a main-level/interface-availability
boundary and requires observed `VTEST1` context before the existing typed
observation queries can be prepared. It does not implement the historical
navigation keystrokes needed to enter V-test. The durable lesson is
`interface available != terminal context authorized for a query`; navigation
itself must remain separately evidenced and HUMAN-gated.

The reviewed LCE material specifies 9600 baud, eight data bits, no parity, one
stop bit and null-modem wiring, but the current dossier does not independently
state a runtime flow-control setting. Other KONE serial products cannot fill
that LCE-specific gap. A future real serial transport must therefore make flow
control an explicit evidence/configuration decision rather than silently
inherit a platform default.

### LCE-R3A.0 generic Linux tty acquisition finding

R3A.0 compared the required software-RX-only property with the actual Linux
interfaces instead of assuming that a general serial library or application
intent establishes physical passivity:

- current `serialport-rs` POSIX `TTYPort::open` uses `O_RDWR` and exposes
  modem-line/break operations, so it is deliberately not the R3A backend:
  https://github.com/serialport/serialport-rs/blob/main/src/posix/tty.rs
- Linux `open(2)` distinguishes `O_RDONLY`, `O_NOCTTY`, `O_NONBLOCK`, and
  `O_CLOEXEC`; `write(2)` returns `EBADF` for a descriptor not open for writing:
  https://man7.org/linux/man-pages/man2/open.2.html and
  https://man7.org/linux/man-pages/man2/write.2.html
- Linux `TIOCEXCL` prevents later ordinary opens (subject to the documented
  privileged exception) and `TIOCGEXCL` observes current exclusive mode. It
  does not prove that no process opened the tty earlier:
  https://man7.org/linux/man-pages/man2/TIOCEXCL.2const.html
- POSIX/Linux termios configuration is valid on a terminal descriptor without
  granting normal file-write access; the local line discipline, flow-control,
  framing and `VMIN`/`VTIME` policy must be explicit:
  https://man7.org/linux/man-pages/man3/tcsetattr.3.html
- Linux tty-port open/close helpers and driver operations may manipulate
  DTR/RTS and device state independently of application `write(2)` calls:
  https://docs.kernel.org/driver-api/tty/tty_port.html
- ModemManager documents eligible tty detection/probing and examples that open
  a serial port and send `AT` probes. A separate daemon can therefore violate a
  capture-only assumption unless the field precheck establishes isolation:
  https://mobile-broadband.pages.freedesktop.org/docs/modemmanager/port-and-device-detection/

These are `GENERIC_TRANSPORT_PRIOR`, not KONE protocol or CPU561 evidence. The
durable design lesson is `application has no TX API != physical path is
passive`. LiftAssistant records only `LINUX_TTY_DELIVERED_RX`, keeps flow
control/CLOCAL/HUPCL/raw choices as local capture policy, forbids flush and
modem-output operations, and leaves connector/pin/signal-direction proof to a
separate HUMAN hardware gate.

### LCE-R3A.0.1 tty evidence-fidelity finding

The pre-field fidelity review used Linux kernel and man-pages interfaces rather
than treating userspace `read(2)` as raw UART evidence:

- Linux [`cfmakeraw(3)`](https://man7.org/linux/man-pages/man3/cfmakeraw.3.html)
  clears a defined subset of input flags; it does not itself clear every
  inherited error/flow/transformation flag used by the R3A policy, including
  `IGNPAR`, `INPCK`, `IXOFF`, `IXANY`, and `IUCLC`. Those fields therefore need
  explicit removal and read-back validation.
- The kernel [TTY overview](https://docs.kernel.org/driver-api/tty/index.html)
  places a selected line discipline between device input and userspace; default
  `N_TTY` performs transformations, echo, signals, and special-character
  processing. The kernel
  [`N_TTY` documentation](https://docs.kernel.org/driver-api/tty/n_tty.html)
  also shows that received input can produce line-discipline echo through
  driver output without an application `write(2)` call.
- Linux [`TIOCGETD`](https://man7.org/linux/man-pages/man2/TIOCGETD.2const.html)
  observes the active line discipline without changing it. R3A records it
  before and after policy application, accepts only `N_TTY`, and never calls
  `TIOCSETD`.
- Linux [`TIOCINQ`/`FIONREAD`](https://man7.org/linux/man-pages/man2/TIOCINQ.2const.html)
  reports bytes currently available in the input buffer. It is queue evidence,
  not physical-arrival chronology or proof that earlier bytes were untouched.
- [`fstat(2)`](https://man7.org/linux/man-pages/man2/stat.2.html) observes the
  object behind the already-open descriptor, while
  [`major(3)`/`minor(3)`](https://man7.org/linux/man-pages/man3/makedev.3.html)
  split its device number. This distinguishes an operator-supplied path from
  the opened kernel character-device object, but does not establish permanent
  adapter, cable, CPU561, or controller identity.
- Linux [`termios(3)`](https://man7.org/linux/man-pages/man3/termios.3.html)
  documents how break, parity/error, stripping, newline, case conversion and
  software flow-control flags can discard, expand, transform, consume, signal,
  flush, or echo input before userspace reads it.

These remain `GENERIC_TRANSPORT_PRIOR`, not `KONE_PROTOCOL_EVIDENCE`,
`CPU561_EVIDENCE`, or `LCEUIO_EVIDENCE`. The durable boundary is that
`SOFTWARE_RX_ONLY` means the LiftAssistant acquisition application exposes no
explicit tty data-TX or modem-output operation. It does not mean
kernel-stack-TX-free, driver-side-effect-free, raw-UART-equivalent, or
physically passive.

### LCE-R3A.0.2 XDB1 evidence-scope finding

The pre-physical-design review used document identity and interface scope
rather than filling gaps with generic RS-232 convention:

- KONE *LCEUIO Dongle User Manual*, EDMS `884634en.A.2`, first issue
  2006-02-28, sections 1–3, directly identifies an RS-232 connection to
  LCECPU561 and makes LCEUIO an active interface-opening/communication tool:
  <https://file.globalso.com/file_manage/1579/20240913/kone-service-tool.pdf>
- KONE AM-11.65.040-USK (2022-09-27) independently names CPU561 XDB1 as the
  serial port. This establishes connector identity, not a pinout.
- later KONE LCEUIO material scopes the RS232-enable switch operation to
  LOPCB rather than making it a CPU561 prerequisite. The publicly retrievable
  JX15138 instruction provides corroborating conditional LOPCB steps:
  <https://www.donati.it/sites/default/files/commerce_product/product/attachment/JX15138_Kone%20advanced%20Tool%28LCEUIO%29%20Instruction.pdf>
- HUMAN-reviewed 2011 KONE CHN UIO/HyperTerminal training evidence identifies
  conductors 2, 3 and 5 and the straight-through/crossed cable segments. The
  source is recorded but not copied into Git.
- the historical KONE-branded terminal instructions scope 9600/8N1, 2/3
  crossing and PC-convention D-type signals to classic LCE Terminal use:
  <https://www.scribd.com/document/379489546/LCE-Terminal-using-instructions-with-logo-KONE-pdf>

The durable distinction is `documented connector/cable context != a
CPU561-specific directional pin table`. The conventional reading of pin 2 as
CPU receive, pin 3 as CPU transmit and pin 5 as signal ground remains a
high-confidence inference until a CPU561/XDB1-specific source or qualified
isolated measurement confirms it. The sources also do not demonstrate useful
unsolicited idle output or a universal baud rate. Therefore a complete
zero-byte passive capture is valid, inconclusive evidence rather than a reason
to probe, unlock or diagnose a fault. The full claim/source matrix is in
[`LCE_R3A_XDB1_EVIDENCE.md`](LCE_R3A_XDB1_EVIDENCE.md).


### LCE-R3A monitoring evidence review (2026-12-16)

The [XDB1 evidence matrix](LCE_R3A_XDB1_EVIDENCE.md) already covers drawing
`51217204E01` issue C (Connection 210, sheet 2.3) and the MoGUI restriction.
The [terminal corpus review](LCE_RAW_TERMINAL_COMPATIBILITY.md) covers the
2013 KCM831 capture report. None identifies the actual peer on a particular
XDB1 or supplies raw bytes from that installation.

- **Third-party implementation.** [LKDS 6.1 Pro CM3](https://lkds.ru/firmware/archive/334/)
  release 6.2.2 (2015-12-02) names LCECPU561 closed-channel communication
  and separately lists session checksum validation. [LKDS 6](https://www.lkds.ru/firmware/archive/331/)
  release 2.4.6 (2016-01-13) names CPU561 support. Its 2.5.2 release
  (2018-09-13) describes polling and missing replies without naming the CPU
  variant. These are gateway release notes. They establish neither encryption
  nor a required handshake, polling policy or unsolicited stream on XDB1.
- **Shared monitoring resource.** [EDNL Sense, PDF page 27](https://www.ednl.nl/wp-content/uploads/2025/07/Handleiding-EDNL-Sense-monitoringsmodule-v1.15.pdf#page=27)
  documents loss of monitoring data during local display use on its LCE setup.
  The [mirrored RS232 Dipper presentation](https://www.scribd.com/presentation/836500165/RS-232-DIPPER-PROCESS-INSTRUCTION-1)
  (2025-03-07, slides 2 and 6) concerns KC210 communication on machine-room-less
  installations with a MAP panel. It gives no switch procedure for a
  MiniSpace with a machine room. A gateway in a cabinet does not establish its
  wiring or whether monitoring is online.

For a future review, distinguish the installed peer and existing monitoring
status from the host adapter test. Keep unknowns explicit. The
[field assurance contract](LCE_R3A_SOFTWARE_RX_ONLY_FIELD_PATH.md) still
governs R3A.1. A completed silent interval remains inconclusive and never
triggers an active fallback.

## M4 semantic-boundary audit findings — reported/current/desired state

### Reported state and desired intent must remain distinct

Open-RMF exposes reported lift state and lift requests as separate message types. `LiftState` reports `destination_floor`, current floor, motion, door state, modes, and the granted session; `LiftRequest` separately carries a requester/session, request type, requested `destination_floor`, and requested door state.

The official `LiftState` message declares `destination_floor` as a string but does not define an empty-string sentinel. LiftAssistant therefore cannot treat an empty recorded value as proof of "no destination"; it remains unknown unless a source contract supplies stronger semantics.

AWS IoT Device Shadow similarly separates `desired` and `reported` state and versions updates so stale writers can be forced to resynchronize. Eclipse Ditto explicitly distinguishes reported, desired, and current twin state.

LiftAssistant should therefore not use one optional `target` field to simultaneously mean Engine desired target, controller-reported next stop, and "no target". External destination evidence belongs on the reported/observation side; Engine intent/call state belongs on the desired/orchestration side.

Official/reference sources:
- https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftState.msg
- https://github.com/open-rmf/rmf_internal_msgs/blob/main/rmf_lift_msgs/msg/LiftRequest.msg
- https://docs.aws.amazon.com/iot/latest/developerguide/device-shadow-document.html
- https://eclipse.dev/ditto/

### Omitted update is different from explicit unknown

OPC UA `DataValue` associates an individual value with status and source/server timestamps rather than requiring every device property in one monolithic snapshot. AWS Device Shadow updates affect only fields supplied in an update; omitted fields are not automatically rewritten as "unknown".

This matters for live BACnet COV, CAN/CiA 417 PDOs, and other incremental streams. LiftAssistant needs a deterministic distinction between "this update did not carry/change this field" and "the source explicitly says the field is unknown/unavailable". The current whole-`CarObservation` proof is therefore insufficient as the final live-ingestion contract.

### Floor identity and measured continuous position are different evidence

Open-RMF `LiftState.current_floor` is a floor label. BACnet Lift `Car_Position` is a universal floor number. CiA 417 defines a separate car-position unit whose role is measuring car position and which may optionally provide speed/acceleration/jerk.

A floor reference plus stopped/open evidence may establish that the car is at a landing for operational purposes, but it does not establish an exact continuous encoder coordinate. LiftAssistant should preserve this precision distinction instead of manufacturing `Position::at_floor` from floor-level sources.

### Lifecycle/readiness and diagnostics comparison

ROS 2 managed nodes distinguish lifecycle states and allow an external supervisor to configure/activate/deactivate/recover components. Kubernetes separately distinguishes startup, liveness, and readiness. These support LiftAssistant's current direction that "process alive" is not equivalent to "read-only state is synchronized and ready".

Redfish messages use stable machine-readable `MessageId` plus severity and resolution metadata. Home Assistant separates downloadable diagnostics from actionable Repairs and maintains an explicit integration quality scale. These support keeping LiftAssistant anomalies machine-readable and evidence-backed while delaying a public diagnostic registry, repair taxonomy, or adapter quality tier until real M5 deployment pressure exists.

THOR's event fingerprint/logbook and KONE E-Link traffic-history playback independently validate the value of bounded pre-event evidence and historical playback for elevator field debugging, but LiftAssistant should keep its implementation open, deterministic, and source-neutral rather than copy either product's data model.
