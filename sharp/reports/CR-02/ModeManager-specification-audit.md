# ModeManager GUMBO contract audit and sign-off

Component: ModeManager. Model: sysml/SW.sysml, ModeManager GUMBO block.
Date: 2026-11-19. Auditor: HAMR GUMBO Contract Audit. Security-critical control.
Workflow: CompGUMBOSpec(component=ModeManager), audited. Status: awaiting AP1.

## Executive summary

The contract initializes retained_mode and sampled Mode output to Normal. Each
compute dispatch sets retained_mode to Recovery if frozen ErrorStatus is true or
pre-dispatch retained_mode is Recovery; otherwise Normal. Mode equals the resulting
retained_mode. The single Mode output fans out to both consumers in the approved
architecture. No open catalog findings; none waived. Full installed model type-check
reports Well-formed; see mode-manager-contracts-tipe.log.

## Requirements and exact contract

| Requirement | Contract clause |
|---|---|
| HLR-23/24, LLR-11 | hlr_23_llr_11_initial_mode: retained_mode == SW::OperatingMode.Normal |
| HLR-26, LLR-11 | hlr_26_llr_11_initial_publication: Mode == retained_mode |
| HLR-27, LLR-14 | hlr_27_llr_14_latched_transition: retained_mode equals conditional below |
| HLR-26/27, LLR-14 | hlr_26_27_llr_14_current_publication: Mode == retained_mode |

```
retained_mode ==
  (if ErrorStatus or In(retained_mode) == SW::OperatingMode.Recovery
   ? SW::OperatingMode.Recovery else SW::OperatingMode.Normal)
```

The compute contract modifies only retained_mode and introduces no input assumptions.
In(retained_mode) is pre-dispatch state; retained_mode on the left is post-dispatch
state. ErrorStatus is the frozen sampled input. Output equality uses post-state,
avoiding a one-dispatch delay in the Normal-to-Recovery transition.

## State/input partition review

| Previous mode | Frozen ErrorStatus | Resulting state and Mode |
|---|---|---|
| Normal | false | Normal |
| Normal | true | Recovery |
| Recovery | false | Recovery |
| Recovery | true | Recovery |

All four cases have exactly one result. False after true does not clear Recovery.
Reboot initialization restores Normal. No packet data or counter is owned here.

## Catalog audit

| Pattern | Assessment |
|---|---|
| AP-1 tautology | Neither transition nor publication is tautological: the left state/output is independently constrained |
| AP-2 weak drop | Not applicable; this component has no packet/drop outputs |
| AP-3 no-input/no-output | Not applicable to always-available sampled data; publishing every dispatch is intended |
| AP-4 unused security field | ErrorStatus and retained_mode determine the result; Mode is constrained |
| AP-5 incomplete partition | All enum/boolean combinations covered by the exact conditional |
| AP-6 missing integration | No useful state-independent single-port predicate beyond the enum type; transition/publication relations belong in compute, not a tautological integration clause |
| AP-7 overlap/conflict | One exact transition and one post-state publication equality; no conflicting cases |
| AP-8 handshake asymmetry | No receiver integration assumptions; sampled timing/retention and connections require integration evidence |
| AP-9 variation | Not applicable; no randomness requirement |

## Boundaries and pending evidence

Data-port equality specifies the published value; it does not mechanically prove
that the generated application invokes the publish API on every dispatch. That call
and its order relative to state update must be inspected and tested after generation.
Both consumers' Normal startup default, frozen snapshots and retention of the latest
sample require bridge/generated plumbing review and runtime tests. No clock-latency
or D2 guarantee follows from this local state machine alone; the approved schedule,
feedback path and MAVLink monitor require separate integration/temporal evidence.

The manager's one-time transition log is an approved-plan implementation obligation,
not encoded as a GUMBO output. Test one transition log per boot, no repeat on later
true or false inputs, and reset behavior after initialization. No requirements,
packet parsing hooks, Rx/MAVLink contracts, executable Rust or schedule code were
changed in this step.

## Demonstration tests

Pre-CodeGen specification-only audit: ModeManager has no generated crate yet. No
open permissiveness findings require demonstrations. CompDev tests must still cover
initialization and all four table rows, sustained true, false after Recovery, reboot,
and publication through the one output to both consumers. These are implementation
and integration obligations, not substitutes for this specification audit.

## Sign-off requested

Approve the ModeManager contracts to continue W1 with affected Tx/shared-bound
contract review, integration checks and code generation under their audited gates.

## Approval

Developer (user), 2026-11-19: “approve”. ModeManager contract sign-off complete. Generated publication/retention and runtime evidence remain pending.
