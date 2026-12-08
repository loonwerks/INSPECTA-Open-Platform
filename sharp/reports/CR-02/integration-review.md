# CR-02 integration check and proposed W1 gate amendment

Date: 2026-11-19. Profile: audited. Tx/shared-bound approval recorded from Developer
(user): “approve”. All four component contract reviews are now approved.

## Executed check

Command from project root:

```
sireum hamr sysml logika --sourcepath sysml/aadl-lib:sysml sysml/Platform.sysml
```

Logika exited 0 with no errors; only existing virtual-processor Linux assumptions.
See integration-check.log and integration-check-results.json. Receiver-side
integration assumes: zero. Expected sender-guarantee ⇒ receiver-assume handshakes:
N=0. The sole compute assume bounds MavlinkFirewall's own retained count; it is not
a receiver integration assumption and creates no connection obligation.

Result: **vacuous by design**. No connection compatibility VC was proved. Newly
created scratch files were removed and any existing evidence was preserved. No
integration_constraints directory was emitted for this run; zero handshakes have no
per-connection evidence files to preserve.

The model follows the preferred reusable-component style: receivers handle malformed
or out-of-policy inputs rather than assuming the current producer filters them.
Own output invariants remain exported. No receiver assumptions were added solely
to make Logika produce a nonzero obligation count.

## Approved-plan discrepancy

The approved W1 gate requires integration checks to be non-vacuous/passing. The
workflow SysGUMBOIntegrationCheck permits N=0 when explicitly recorded, but that
workflow result does not satisfy the stronger approved CR gate. W1 remains open.
There is currently no machine-checked cross-component argument for this revision.
Component type checking and the vacuous Logika result do not supply that argument.

## Proposed amendment for developer review (not yet approved)

Keep reusable component contracts and add SysGUMBOSysSpecCheck within W1. Replace
the W1 phrase “integration checks non-vacuous/passing” with:

> Logika integration check passes, with expected handshake count recorded (N=0 is
> vacuous by design). Non-vacuous generated system-property verification conditions
> establish the selected cross-component arguments below; these must verify before
> W1 acceptance. Report the actual number and meaning of proved conditions.

Proposed proof scope:

1. Rx-to-MAVLink carrier preservation and payload bounds across all four connected
   lanes, under the modeled queue/dispatch semantics.
2. Tx-to-driver carrier size bound <=1600 on all four connected lanes, using Tx's
   component guarantees rather than assuming the desired output bound.
3. ErrorStatus observed true by ModeManager forces retained/output Recovery in that
   dispatch; publication through the single Mode fan-out reaches both consumers'
   modeled snapshots and suppresses their outputs at subsequent scheduled dispatches.

Proofs must distinguish sender publication from receiver sampling and include the
actual accepted schedule in composition semantics. No physical timing, DMA, CRC,
R2U2 compiler/runtime correctness or same-D2 logging claim follows from these proofs.
Those retain their existing W2/W3 evidence requirements. Conditional predicates or
unproved assumptions must not be represented as discharged end-to-end properties.

Execution after approval: author the composition/properties, type-check, generate
system VCs via CodeGen, discharge actual generated Verus VCs, and present the
property-review audit gate. If tool support or contracts block a proposed property,
report it and revise through the audited workflow rather than silently reducing
scope. Existing editable-code preservation, generated-output review, VMM adapter and
schedule validation obligations remain in W1. No requirements edits are proposed.

Alternative: explicitly select context-specialized receiver handshakes and accept the
reusability cost. This would require contract revisions and renewed affected contract
reviews. The recommended amendment above retains the approved reusable interfaces.

Decision required: approve the proposed W1 system-property proof amendment. The
approved change plan has not been rewritten to imply this decision was already made.

## Amendment approval

Developer (user), 2026-11-19: “approve”. The proposed W1 system-property proof amendment is approved. See system-property-review.md for generated VC results and boundaries.
