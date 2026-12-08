# Change Plan — CR-02 Add Mode Manager (sharp replication)

| Field | Value |
|---|---|
| Change ID | CR-02-add-mode-manager |
| Status | Approved |
| Approved by / date | Developer (user), 2026-11-19 — explicit “approve” instruction; RD-1 through RD-5 resolved |
| Target project | `sharp/` in `INSPECTA-Open-Platform` |
| Baseline | `0e464b1190db52dfbdd722c009ce8b6847d809a8` (2026-11-19); surveyed 2026-11-19 |
| Sketch | `add-mode-manager-sketch.md`, archived unchanged |
| Requirements | `../../requirements/hlrs.md`, byte-identical at intake to `Open_Platform_HLRs_26_09_23_02.md` |
| Profile / invocation | audited; `ChangePlan(cr=CR-02-add-mode-manager)` |
| Historical plan | `source-history/change-plan.md`; prior project only |

## 1. Change Summary

Replicate CR-02's cyber-resilience behavior on sharp's current SysML/MCS Microkit
system, retaining its ZCU102 GEM and QEMU VirtIO backends. Add a periodic
ModeManager, sampled Normal/Recovery control, a saturating lifetime MAVLink rejection
counter, and a HAMR-generated R2U2 monitor of Recovery propagation. Receive forwarding
is suppressed in Recovery; transmit behavior remains independent of mode.

This includes the source request's bounded-carrier, strict UDP, checksum/dialect,
SECURE_COMMAND blacklist, logging, test, proof and deployment obligations. It is
not a blind copy of the previously executed implementation or its approvals.
Legacy custom.mk, VMM locations and domain timing are adapted to this architecture
per the developer's 2026-11-19 instruction. All other requirement semantics remain
in scope; any infeasible requirement must return for review, not be silently weakened.

## 2. Sketch Provenance and Clarifications

- The existing CR folder was supplied untracked. Preserve the sketch and every
  supplied requirements revision byte-for-byte. The latest archived revision is
  `Open_Platform_HLRs_26_09_23_02.md`; earlier revisions are historical, not coequal
  authorities. See `replication-provenance.json` for hashes.
- `source-history/change-plan.md` preserves the copied plan, whose target is
  `agentic-hamr-experiments-02/mavlink_02`, baseline `043d574...`, and status Executed.
  Its old developer approvals, retirement decisions, coverage, hardware deferrals,
  R2U2 evidence and execution history do not establish acceptance for sharp.
- Developer, 2026-11-19: “replicate the Action Request CR02 in this repository.
  Use the HAMR change plan workflow”.
- Developer, 2026-11-19: “Adapt to current architecture”, after the legacy build,
  VMM-location and timing mismatches were presented.
- Planning uses sharp's current committed baseline. Only the supplied CR folder was
  untracked at survey; it is provenance outside the pinned baseline.
- Resolved (RD-1), Developer (user), 2026-11-19: “1: accept.” Three waves,
  proposed test/coverage and both-board verification/build scope, developer approval,
  and no additional external review gate are accepted. No additional frozen areas
  were specified; requirements ownership is governed separately by RD-4.
- Resolved (RD-2), Developer (user), 2026-11-19: “2: accept.” The proposed
  1900 us MCS cycle, ModeManager-first ordering and architecture amendment are
  accepted for implementation; budgets still require timing validation.
- Developer review response, 2026-11-19 (verbatim): “1: accept. 2: accept.
  3: accept. 4: I own the requirements, you make suggestions but do not update.
  5: I will run hardware acceptance tests.”
- Requirements ownership is an explicit constraint: the agent must not edit current
  or archived requirements documents, including requirements/data-dictionary.md.
  The agent records suggestions in the CR/report artifacts; the developer applies
  any required requirements changes before the affected acceptance gate.

## 3. Baseline

The repository was reorganized: the former `ardupilot-basic/` tree is now `sharp/`.
The Git root is the parent INSPECTA-Open-Platform repository. Source files are
`sysml/Platform.sysml`, `sysml/SW.sysml`, and `sysml/GumboLib.sysml`; supporting SysML
libraries are now vendored under `sysml/aadl-lib/`. Generated/custom code lives in
`hamr/microkit/`. No workflow-status file was present in sharp at intake.

The model contains five thread/process pairs: LowLevelEthernetDriver, RxFirewall,
TxFirewall, MavlinkFirewall, and ArduPilot/VMM. It has no ModeManager, Mode ports,
ErrorStatus port, rejection-count state, or HLR-30 temporal monitor. Keep exact
current identifiers: `MavlinkFirewall`, not the source project's `MAVLinkFirewall`.

All packet paths have four corresponding event-data lanes. RawEthernetMessage is
1600 bytes. The current Rx-to-Mavlink carrier is UdpFrame_Impl with 42 header bytes
and 1558 payload bytes, without an explicit active payload length; Mavlink-to-VMM
currently returns RawEthernetMessage. VMM C integration is under
`components/seL4_ArduPilot_ArduPilot/`, including `src/virtio/net.c` and board files.

Rx contracts currently guarantee mode-independent forwarding. The direct UDP rule
accepts whitelist destination 68 unless BOTH MAVLink endpoints match. GumboLib's
IPv4 maximum is 9000, incompatible with the requested 1586 maximum in a 1600-byte
carrier. Tx derives IPv4 output size from the total length field. MavlinkFirewall
currently blocks COMMAND_INT/LONG command 42650. The Vest parser README expressly
states that CRCs are not validated; SECURE_COMMAND operation 7 and dialect metadata
validation require additional implementation and specification work.

The current MCS schedule is ArduPilot 600 us, then Tx, driver, Rx and Mavlink at
300 us each: 1800 us total. Model periods/frame are 1800 us with a 1 us clock.
The schedule is emitted in `meta.py`, not a domain-scheduling XML file. Regeneration
must preserve exact nanosecond values; the previously observed integer-millisecond
conversion defect must not reappear. Tool version and emitted values must be recorded.

Build entry points are `make CONFIG=zcu102.mk` and `make CONFIG=qemu.mk` with
board extensions zcu102.system.mk/qemu.system.mk. The Docker host bridge and GEM
cached-data/uncached-descriptor split are existing integration constraints.

Earlier session verification/builds passed all four baseline Rust component checks
on both boards, but those results precede the repository move and are historical.
Their build logs are not present at the surveyed current path. This planning run
has not re-run tipe, tests, coverage, Verus, image builds or hardware tests. Acquire
fresh baseline evidence at W1 before changes; do not claim inherited results as a
clean current baseline. ArduPilot/VMM is C and has no component Verus crate.

`requirements/hlrs.md` and `requirements/data-dictionary.md` already describe the
requested design, while the model/code still implement the baseline design. Record
that implementation gap, rather than treating those requirements as implemented.

## 4. Consistency Findings

| ID | Finding | Class | Resolution |
|---|---|---|---|
| F1 | Copied Executed plan names another repository and old baseline | impact | Archive it as source history; this document starts Draft with a fresh approval record |
| F2 | LLR-20's custom.mk, separate VMM and 1000/300 ms assumptions conflict with current MCS deployment | impact / review | Adapt paths/build commands per developer direction; accepted RD-2 allocation; validate actual timing |
| F3 | Mode-independent Rx/Mavlink guarantees conflict with Recovery suppression | impact | Guard forwarding by the frozen mode snapshot and specify every output, empty-input case and initialization |
| F4 | UdpFrame_Impl has no active payload bound; current parsing accepts a prefix of padded storage | impact | Introduce preserved bounded carrier and update Rx, Mavlink, VMM and generated queues together |
| F5 | Existing IPv4 limit 9000 conflicts with required 1586 and fixed carrier | impact | Revise shared specifications/implementations and Tx size proofs with full regression evidence |
| F6 | Existing direct-UDP policy is weaker than HLR-13's two independent exclusions | impact | Require source !=14550 AND destination !=14562 on the whitelist route; preserve separate exact MAVLink route |
| F7 | CRC/dialect checks, exact single-frame consumption and SECURE_COMMAND rejection are absent | impact | Add independent executable validation and matching specs; preserve legal v2 truncation and allowed file transfer |
| F8 | Previous project's temporal timeout issue was deferred at closeout | note | Do not inherit that waiver; D2 acceptance remains required here |
| F9 | Old requirements point to manual_reqs.md and retired document names not present here | impact | Use current hlrs.md and data-dictionary.md, retain RC_INSPECTA_00 IDs, explicitly map changed documentation |
| F10 | Source refers to a bundled dialect, but no matching dialect source/metadata baseline has been established in sharp | impact / review | RD-3 accepts metadata pinning/validation scope; execution records the exact source and generation manifest before W2 acceptance |

No remaining finding blocks preparation of this Draft after the architecture
clarification. RD decisions block approval/execution of their affected work.

## 5. Impact Analysis

### 5.1 Impacted

| Artifact / component | Required change | Wave |
|---|---|---|
| Requirements traceability and data dictionary | Agent proposes architecture/traceability/layout amendments in CR feedback; developer alone edits requirements | W1, final W3 sweep |
| SysML types and interfaces | Mode enum; sampled Mode/ErrorStatus data ports; bounded MAVLinkUDPMessage_Impl preserving 1600-byte frame, u16 payload offset/length | W1 |
| SW wrappers and connections | Add ModeManager thread/process, ErrorStatus feedback, mode fan-out, carrier rewiring for all four lanes; preserve VM bindings | W1 |
| RxFirewall contracts/implementation | Frozen-mode gate on all eight packet outputs, strict UDP routing, bounded payload extraction and safety | W1/W2 |
| MavlinkFirewall contracts/implementation | Bounded single-frame validation, blacklist, saturating count, final ErrorStatus publication, mode gate and diagnostics | W1/W2 |
| ModeManager contracts/implementation | Normal initialization, same-dispatch latch/publish Recovery, persistent latch, one-time transition log | W1/W2 |
| GumboLib and firewall_core | 1586 bound, safe length helpers and proof connections; Tx proof/test non-regression | W1/W2 |
| Vest parser and dialect metadata | Correct framing, CRC extra, supported incompatibility flags, v1 lengths/v2 truncation, signature byte bounds; pinned metadata generation | W2 |
| VMM C and VirtIO path | Receive four unchanged direct frames and four new carriers; inject carrier.ethernet_frame with existing frame sizing; preserve lane correspondence | W1/W3 |
| Generated Rust/C/queues/build rules | In-place HAMR regeneration and marker review; orphan cleanup only for confirmed removed types/interfaces | W1/W2 |
| Temporal monitor | HAMR-generated R2U2 spec/runtime/reporting tied to frozen Mode and final ErrorStatus | W1 spec, W2 integration, W3 deployment |
| MCS schedule and platform definition | Add ModeManager, processor binding/domain/channel resources and revised frame; measure monitor overhead | W1 candidate, W3 acceptance |
| Board build/Docker/docs | Preserve both backends; reproducible R2U2 dependencies, supported board makefiles, current network configuration | W3 |

### 5.2 Non-Impact Argument

| Boundary | Non-impact claim and required evidence |
|---|---|
| Tx policy and VM-to-Tx-to-driver topology | No Mode input or Recovery suppression is added to Tx. IPv4 bound correction is an explicit impact, not a no-change claim. Preserve all other forwarding/ARP sizing/empty-input behavior and prove regressions |
| Ethernet driver hardware backends | No new control ports or packet formats reach the driver. Preserve DMA cache ownership, descriptor mapping, defensive transmit-size guard and QEMU sDDF adapter; compile/verify both features |
| ArduPilot/Linux workload | No flight-control behavior or guest-container changes. VMM receive-carrier adaptation is explicit impact; preserve existing telemetry routing and host bridge |
| Security boundaries | No TCP ingress is newly permitted, no whitelist relaxation, no signature authentication claim, no reset-to-Normal command |
| Provenance documents | Source sketch and archived requirements/history stay immutable; no old approval is converted into approval here |
| Source repository / HAMR toolchain | No edits to the other project's implementation or global tool installation in this change; pin/review any required tool upgrade separately |

## 6. Waves

| Wave | Intent and invocations | Deltas | Verification gate |
|---|---|---|---|
| W1 | Baseline capture; agent requirements suggestions and developer-authored architecture amendment; SysModeling delta; CompGUMBOSpec(component=RxFirewall), CompGUMBOSpec(component=MavlinkFirewall), CompGUMBOSpec(component=ModeManager), affected Tx/shared-bound contracts; SysGUMBOIntegrationCheck; CodeGen | Traceability, types/ports/new process, frozen-mode and count contracts, R2U2 specification, rewoven code/APIs/queues, VMM carrier compile adaptation, candidate MCS schedule | Baseline versions/results captured; tipe clean; integration checks non-vacuous/passing; exact generated schedule units validated; all new APIs and VMM carrier references compile on both boards. Scaffolds are not deployed as functional completion |
| W2 | CompDev(component=RxFirewall), CompDev(component=MavlinkFirewall), CompDev(component=ModeManager); shared parser/network implementation; Tx and driver regressions through CompDev/TestOnly and CompDev/VerifyOnly as applicable | Independent executable logic, specs/proofs, application and GUMBOX tests, metadata source, actual generated R2U2/reporting tests | Full branch coverage of changed application logic and GUMBOX oracles, or an explicitly reviewed gap; affected Verus checks pass; generated monitor verdict/log timing tests pass; shared-core and Tx regressions pass; source diffs confirm separation of concerns |
| W3 | MCS schedule review using SysSchedDef adapted to meta.py; both-board verification/builds; QEMU traffic/temporal tests; ZCU102 hardware acceptance; ChangeExec final reporting | Accepted schedule, reproducible builds, packet/dispatch/monitor evidence, requirement matrix and residual issues | Final cross-crate verification and tests pass for both feature sets; both loader images build; QEMU functional suite and ZCU102 physical acceptance pass; D2 verdict/publication/log timing demonstrated; remaining gaps require explicit developer disposition |

Waves are sequential and close at ChangeExec.AP1. Each subordinate audited workflow
retains its review gates. SysSchedDef is a draft workflow whose current text focuses
on domain XML; use its review intent against this MCS schedule and document the
adaptation. It is not sufficient evidence of MCS runtime isolation or timing by itself.

**Accepted scheduling allocation — Resolved (RD-2), Developer (user), 2026-11-19:** add ModeManager first with a provisional
100 us budget and keep ArduPilot at 600 us plus four existing 300 us budgets, giving
1900 us total. Align modeled frame and affected periodic dispatches with the
accepted schedule. Proposed order: ModeManager -> ArduPilot -> TxFirewall ->
LowLevelEthernetDriver -> RxFirewall -> MavlinkFirewall. At the end-of-frame D0
assertion, the next ModeManager dispatch can publish Recovery before Rx and the
next Mavlink dispatch D1. This is an ordering argument, not a measured guarantee.
Validate the accepted allocation after monitor cost measurement; seek review before
changing it. Never silently scale all
budgets to the old domain schedule or assume the inherited 1800 us frame still fits.

Define D0/D1/D2 by Mavlink compute dispatches, including empty ones. Evaluate the
monitor on the frozen Mode snapshot and post-count ErrorStatus; first true at D0
starts one obligation. D1 or D2 Recovery succeeds; missing Recovery in D2's frozen
snapshot produces one timeout log during D2 even if D3 recovers. Repeated true does
not restart it. Reboot resets monitor and reporting state. Inject missing/late
ModeManager publications to exercise the negative cases independently of forwarding.

## 7. Back-Propagation Plan

| Document | Planned update | When |
|---|---|---|
| requirements/hlrs.md (developer-owned) | Agent suggests changes in CR feedback preserving IDs/functional obligations and adapting LLR-20 to CONFIG makefiles, integrated VMM and accepted MCS timing; developer applies edits. No separate wall-clock D2 bound | W1 before model acceptance, final W3 reconciliation |
| requirements/data-dictionary.md (developer-owned) | Agent suggests layout/control/counter clarifications; developer alone updates the document | W1/W2 |
| doc/00-overview.md and doc/03-sysmlv2-model-and-gumbo-contracts.md | Six-component architecture, bindings, frozen sampled semantics, monitor trust boundary, accepted schedule | W1/W3 |
| doc/04-rx-firewall.md and doc/06-mavlink-firewall.md | Normal/Recovery, bounded carrier, strict UDP, exact MAVLink framing/CRC/dialect/blacklist, counting and diagnostics | W2/W3 |
| doc/05-tx-firewall.md | Correct shared maximum and non-regression statement; no mode gate | W2 |
| hamr/microkit/README.md and build notes | Both board commands, reproducible R2U2 tools/options, network and cache behavior preserved, evidence paths | W3 |
| reports/CR-02/ (new execution evidence) | Baseline vs final, requirement/contract/test/proof matrix, trace/capture timings, tool versions, coverage gaps and unverified boundaries | Each wave and ChangeExec closeout |

Resolved (RD-4), Developer (user), 2026-11-19: “I own the requirements, you make
suggestions but do not update.” The agent must not edit requirements/hlrs.md,
requirements/data-dictionary.md, or archived requirement revisions. W1 and later
reconciliation produce feedback in the CR/report artifacts and await developer edits
where required for the next gate. This constraint applies throughout ChangeExec.

## 8. Risks and Open Questions

1. CRC/dialect compatibility: pin a provenance-traceable ArduPilotMega metadata source
   (including common/standard/minimal) and generator/version/options; no new packet
   acceptance from unknown metadata. Resolved (RD-3), Developer (user),
   2026-11-19: “3: accept.” Pinning ArduPilotMega metadata and the CRC-validation
   scope are accepted. Record the exact source revision, included definitions,
   content hashes and generator/version/options before W2 acceptance; no unselected
   revision is represented as already approved or reproducibly pinned.
2. Timing: sub-millisecond truncation, monitor/reporting cost and MCS dispatch behavior
   can violate the nominal ordering argument. Inspect generated nanoseconds and
   instrument actual freeze/publication/monitor/verdict/log phases on both targets.
3. Recovery is intentionally latched and suppresses ARP as well as MAVLink ingress;
   it can prevent ground-station connectivity until reboot. Preserve outbound
   telemetry when underlying network state permits; do not promise reachability.
4. Carrier migration touches the C boundary; size/alignment and queue-layout checks
   must cover both Rust and C. No independently versioned struct definitions.
5. CRC/specification helpers, FFI, GEM DMA, Vest/R2U2 compilers and runtime remain
   explicit trust boundaries. Application verification is not a whole-system temporal
   or cryptographic proof.
6. Old source timeout deferral must not be used to close this replication. Physical
   ZCU102 testing is developer-operated. Resolved (RD-5), Developer (user),
   2026-11-19: “I will run hardware acceptance tests.” The agent supplies the test
   procedure/evidence checklist; the developer runs it and provides logs/results
   for reports/CR-02/. Hardware acceptance remains pending until that evidence is
   reviewed. No additional external review gate is required under accepted RD-1.

## 9. Acceptance Criteria and Report Obligations

- Initial Mode is Normal, count 0, ErrorStatus false. Both sampled consumers have
  deterministic startup values. Manager publishes each dispatch and latches Recovery
  on true until reboot; its transition message appears once per boot.
- Across all four lanes, counters increase exactly once per malformed/blacklisted
  input, including in Recovery, saturate at 20, and publish ErrorStatus last on every
  dispatch, true iff post-count >=5. Empty and Recovery-only suppressed inputs do not
  increment. Cover threshold crossing on any lane and multi-rejection saturation.
- Frozen Recovery suppresses all eight Rx packet outputs and all four Mavlink packet
  outputs in that dispatch; later mode publications do not change current decisions.
- Strict routing and byte preservation pass all lanes. Source 14550/destination 68 is
  rejected by the direct route; exact 14550->14562 follows Mavlink; allowed UDP/ARP,
  disallowed TCP, absent inputs, malformed headers and exclusive output are covered.
- Exercise IPv4 1586/1587/9000/65535, minimal header/UDP lengths, inconsistent IP/UDP
  declarations, payload offset/length overflow, and the 1600-byte carrier boundary.
  Tx 1586 yields output size 1600; ARP sizing remains 64. Preserve defensive driver
  size behavior for 0, 1, 1599, 1600, 1601 and 65535.
- Test v1/v2 valid frames, CRC and CRC-extra failures, unsupported metadata/flags,
  incomplete signatures, legal v2 zero truncation, extra/trailing/concatenated frames,
  COMMAND_INT/LONG 42650 and SECURE_COMMAND 11004 operation 7; allow unrelated
  commands and valid file transfer. No claimed signature authentication.
- Execute the generated R2U2 artifact and reporting integration for D1/D2 success,
  missing/late/never Recovery, repeated assertions, empty dispatches and reboot;
  verify actual same-D2 timeout logging once per boot. Monitoring cannot authorize
  forwarding or alter counters/mode.
- Fresh tests, application/GUMBOX coverage, shared-library and all-component Verus
  checks, and verified image builds pass with both board feature sets. C/VMM paths
  receive compile/integration evidence rather than a nonexistent Rust proof claim.
- Capture QEMU telemetry/command acknowledgements and five rejected command attempts;
  prove five attempts reached the classifier (four queue-one lanes can drop a burst),
  then verify ModeManager Recovery and ingress suppression. Repeat required functional
  and timing acceptance on ZCU102. No silent transfer of old hardware exemptions.
- Reports map each obligation to model/contract, implementation, executable test,
  proof or explicit runtime evidence, with source hashes, tools, commands, final
  schedule, reproducibility details, residual risks and non-impact diffs.

## 10. Review Record

| ID | Item | Decision | Rationale | Decided by | Date |
|---|---|---|---|---|---|
| RD-1 | Wave granularity, testing/coverage, approval/external review and frozen areas (§2, §6) | Resolved: Accepted three waves, proposed testing/coverage, both-board verification/builds and developer approval; no additional external review | “1: accept.” | Developer (user) | 2026-11-19 |
| RD-2 | LLR-20 architecture amendment and measured MCS budget/frame proposal (§4, §6) | Resolved: Accepted ModeManager-first, 100 us manager / 1900 us cycle and architecture adaptation; validate budgets at runtime | “2: accept.” | Developer (user) | 2026-11-19 |
| RD-3 | Dialect metadata source/version/generation and CRC proof boundary (§4, §8) | Resolved: Accepted ArduPilotMega metadata pinning and CRC-validation scope; exact revision/generation manifest required before W2 acceptance | “3: accept.” | Developer (user) | 2026-11-19 |
| RD-4 | Requirements authorship/review boundaries (§7) | Resolved: Developer owns requirements; agent suggests changes only and must not update requirements documents | “I own the requirements, you make suggestions but do not update.” Plan revised in §2, §5–§7 | Developer (user) | 2026-11-19 |
| RD-5 | ZCU102 operator/evidence and any external review gate (§8, §9) | Resolved: Developer will run ZCU102 hardware acceptance; agent supplies procedure and records developer-provided evidence | “I will run hardware acceptance tests.” | Developer (user) | 2026-11-19 |

Approval requires every RD item resolved and a separate explicit developer approval
of this repository's plan. Body changes require re-analysis of affected impact/waves
and renewed review. No implementation, generation, tests, deployment or Git commit
is performed by this planning run.

## Plan approval — 2026-11-19

Developer (user) explicitly approved this replication plan with “approve” after
resolving RD-1 through RD-5. ChangePlan.AP1 is complete. Requirements remain
developer-owned; the agent provides suggestions only. The developer performs
hardware acceptance. ChangeExec is now eligible to start as a separate workflow;
no implementation or execution is performed by this approval recording.

## Scoped requirements-edit authorization — 2026-11-19

After receiving five specific LLR suggestions, Developer (user) instructed:
“You can make these updates to the LLRs”. This is a scoped exception to RD-4's
suggestions-only rule, authorizing only the described edits to the current
requirements/hlrs.md: LLR-6 metadata reproducibility, LLR-11 sampled-value
retention, LLR-13 counting boundary, LLR-19 preserved interface layouts, and
LLR-20 current two-platform MCS deployment/timing. The agent applied these
approved edits. Original HLR text, requirement IDs, the data dictionary and
archived requirements remain unchanged. Requirements ownership and hardware
acceptance remain with the developer; this does not authorize unrelated
requirements edits or start ChangeExec.

## Approved W1 integration-gate amendment — 2026-11-19

Developer (user) approved the concrete proposal in reports/CR-02/integration-review.md
with “approve”. This supersedes only W1's “integration checks non-vacuous/passing”
clause: Logika passes with its expected handshake count explicitly recorded (N=0 is
vacuous by design); generated non-vacuous system-property VCs must verify carrier
bounds/preservation, Tx-to-driver size safety and Recovery publication/propagation
before W1 acceptance. Add SysGUMBOSysSpecCheck within W1. Its audited property-review
gate remains required. All original W1 compile/schedule, W2/W3 implementation/runtime,
requirements ownership and hardware acceptance obligations remain unchanged. This
amendment changes the proof route, not functional requirements or the accepted schedule.

## Developer scheduling correction — 2026-11-19

Developer explained that initialization completes before time_triggered calls and
inputs are updated immediately before each component dispatch, not at frame start.
Developer accepted retaining generated ModeManager-last order and instructed “continue”.
The current cycle is ArduPilot -> Tx -> driver -> Rx -> MAVLink -> ModeManager.
It is a rotation of manager-first with the same causal MAVLink D0 -> manager -> Rx ->
MAVLink D1 order. No schedule override was applied. The earlier claimed necessity for
manager-first initialization or Recovery propagation was incorrect and is superseded.
Current proofs and review: reports/CR-02/runtime-codegen-review.md and reports/CR-02/system-proof-manager-last/.
