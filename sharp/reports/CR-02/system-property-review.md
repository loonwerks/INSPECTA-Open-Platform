# CR-02 system-property proof review

Date: 2026-11-19. Profile: audited. W1 amendment explicitly approved by Developer
(user): “approve”. SysGUMBOSysSpecCheck.AP1 awaiting property review.

## Results

The full installed model is Well-formed. HAMR generated composition cr02 into a
staged workspace; system proof crate name is sys_cr02_proof (current generator naming).
Unmodified generated proof sources verify: **45 verified, 0 errors**. There are three
concrete properties, each with 13 sequential/control-place VCs, one initialization VC
and one frame-loop VC. This count includes trivial structural obligations; it is not
45 separate security claims. Logika's handshake count remains N=0 (vacuous by design).

[Proof sources, reproducible harness, source hashes and logs](system-proof/README.md).
[Final Verus output](system-proof/verus-final.log).

## Proved properties and meaning

| Property | Claim | Requirement trace |
|---|---|---|
| Carrier_Bounds_And_Preservation | After Rx, every present MAVLink input on lanes 0..3 has the validated carrier and unchanged corresponding Rx input frame. After MAVLink, every present output has the same entire carrier as its corresponding input and retains valid carrier bounds | LLR-1/3/4/5/19 |
| Tx_To_Driver_Size | After Tx, every present connected driver input on lanes 0..3 has size <=1600, derived from Tx contracts | HLR-7/12; LLR-4/19 |
| Recovery_Propagation | True ErrorStatus at manager dispatch implies resulting retained/published Recovery; the one output channel fans out to both firewalls; Recovery suppresses all eight Rx outputs and four MAVLink outputs at their scheduled dispatches | HLR-26/27/28/29; LLR-10/11/14 |

The composition schema is exactly manager → ArduPilot → Tx → driver → Rx → MAVLink,
matching the approved intended MCS order. Count<=20 is carried through the frame and
at START/END to discharge MAVLink's inductive state precondition. Initial verification
found two missing END-to-START count carries; these were corrected in Platform.sysml
and all artifacts regenerated. No component contract was weakened or new assumption
added to fix these proof failures. No proof body hints, admits or new axioms were added.

## Non-vacuity controls

Isolated copies removed the relevant producer-contract premises from one transition
VC for each property. All three failed with the intended postcondition error (44
verified, 1 error per copy):

| Property | Removed premises | Expected failed transition |
|---|---|---|
| Carrier_Bounds_And_Preservation | Rx compute/integration clauses | after Rx carrier assertion |
| Tx_To_Driver_Size | Tx compute/integration clauses | after Tx connected size assertion |
| Recovery_Propagation | manager transition/publication clauses | after manager Recovery assertion |

See system-proof/negative-controls/results.json and per-property logs. Negative-control
mutations are preserved only as test evidence; accepted generated proof sources remain
verbatim and passed independently. These controls establish meaningful contract
dependence, not comprehensive premise satisfiability or protocol correctness.

## Trust and runtime boundaries

System proofs consume component contracts as behavioral premises; implementation
conformance is pending W2 verification. The three MAVLink @spec classification hooks
are generated as uninterpreted predicates in this system proof. Thus the result does
not establish their protocol/CRC/dialect semantics; W2 must define and validate them.
Carrier bounds/preservation do not depend on interpreting those classification hooks.

HAMR's proof state represents each connection as one logical channel, with input/output
aliases referring to that channel. Its transition/write-frame model establishes channel
propagation under the schema. It does not independently model the C/Rust queue
implementation, MCS notification delivery, concurrent publication, per-dispatch input
freezing, cached DMA memory, or real elapsed time. Generated bridge/runtime review and
QEMU/ZCU102 evidence must establish conformance to this abstraction.

Recovery publication and suppression are proved in that logical schedule/channel model.
The ErrorStatus implication is checked before MAVLink's next dispatch updates the
feedback channel. No system assertion claims a false ErrorStatus clears Recovery.
The manager's local approved contract provides the persistent latch behavior.

No system-proof claim of HLR-30 same-D2 monitor verdict/logging is made. R2U2 generation,
actual monitor sampling, negative timing traces and one-time reporting remain W2/W3.
The staged generation has not been applied to runtime crates or meta.py, so the deployed
schedule is not claimed to conform yet. W1's executable/VMM/both-board compilation
and exact schedule-unit gates remain open. Requirements were not edited.

## Toolchain and reproducibility

The installed generator emits Rust 1.99.1 / October Verus manifests. Project Docker
has Rust 1.97.1 / Verus 0.2026.08.23.fbbbbcf. A separate relocatable harness pins the
existing project versions and loads generated proof/data/GumboLib source files directly.
Generated manifests and source files were not rewritten to fabricate a tool match;
no global tools were upgraded. The pinned harness and Cargo.lock are preserved.
Future runtime code generation must explicitly retain compatible project dependencies
or separately review a tool upgrade; success here does not resolve that runtime task.

## Review requested

Approve that these properties express the intended W1 cross-component arguments and
that their stated abstraction/trust limits are accurate. Then continue W1 with in-place
code generation, editable-code preservation, VMM adaptation and both-board compile/
schedule validation. W1 is not complete merely because these proofs passed.

## Approval

Developer (user), 2026-11-19: “approve”. System-property review accepted, including the stated channel-model and runtime timing boundaries.

## Developer scheduling correction — 2026-11-19

Developer explained that initialization completes before time_triggered calls and
inputs are updated immediately before each component dispatch, not at frame start.
Developer accepted retaining generated ModeManager-last order and instructed “continue”.
The current cycle is ArduPilot -> Tx -> driver -> Rx -> MAVLink -> ModeManager.
It is a rotation of manager-first with the same causal MAVLink D0 -> manager -> Rx ->
MAVLink D1 order. No schedule override was applied. The earlier claimed necessity for
manager-first initialization or Recovery propagation was incorrect and is superseded.
Current proofs and review: runtime-codegen-review.md and system-proof-manager-last/.
