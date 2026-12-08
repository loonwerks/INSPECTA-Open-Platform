# MavlinkFirewall GUMBO contract audit and sign-off

Component: MavlinkFirewall. Model: sysml/SW.sysml, MavlinkFirewall GUMBO block.
Date: 2026-11-19. Auditor: HAMR GUMBO Contract Audit. Security-critical.
Workflow: CompGUMBOSpec(component=MavlinkFirewall), audited. Status: awaiting AP1.

## Executive summary

Four-lane forwarding and classification contracts now include the frozen mode,
a persistent saturating rejection counter, final ErrorStatus value and a temporal
monitor specification. Full installed model reports Well-formed; see
mavlink-contracts-tipe.log. Three baseline catalog gaps were addressed; no unresolved
catalog finding in the dispatch/state contract. Protocol-specific @spec hook definitions
remain explicit W2 refinement obligations, not established protocol correctness.

## Findings and revisions

| ID | Catalog | Severity | Baseline counterexample | Resolution |
|---|---|---|---|---|
| MV-1 | AP-7 | High | A well-formed allowed frame in Recovery was required to be sent | Allow requires frozen Normal; all Recovery outputs must be absent |
| MV-2 | AP-4 | High | ErrorStatus could be false after five rejected inputs, with no count state or constraints | Count initializes zero; exact all-lane update saturates at 20; ErrorStatus equals post-count >=5 |
| MV-3 | AP-6 | Medium | No exported guarantee prevented invalid/blacklisted output carriers | Every output exports msg_is_allowed; allow copies entire corresponding carrier |

## Revised contract behavior and requirement traceability

| Requirement | Contract home |
|---|---|
| HLR-19/32, LLR-8 | msg_is_blacklisted combines COMMAND_INT/LONG 42650 and SECURE_COMMAND 11004 operation 7 hooks; rejected lanes emit nothing |
| HLR-20/22, LLR-6/7/9 | msg_is_allowed requires storage bounds, well-formed frame and no blacklist match; Normal+allowed requires unchanged output |
| HLR-21/28, LLR-1/2/3/10 | Per-lane absent-input and Recovery NoSend clauses; exact carrier equality when forwarded |
| HLR-25/31, LLR-11/12/13 | rejected_count initialization, bound, monotonicity, exact saturated update and final ErrorStatus value |
| HLR-30, LLR-15/16/17 | First threshold crossing triggers Eventually [1,2] Recovery; monitor observes frozen Mode and final ErrorStatus |
| LLR-5 | payload_fits_carrier checks only storage bounds; no Ethernet/IP/UDP routing policy duplicated here |
| LLR-18 | Diagnostic content/order remain application and runtime-test obligations |

The shared Rx networking helpers are unchanged in this step. In MavlinkFirewall,
payload_fits_carrier guards offset <=1600 before subtracting it from capacity, then
requires length <= remaining capacity. Validity of the content is handled by the
well-formedness hook rather than inferred from the storage bound alone.

A present malformed or blacklisted input contributes one rejection through one
boolean per lane. Both criteria still contribute only one. Absent input and allowed
input contribute zero. Count calculation is independent of Mode, so it continues in
Recovery; mode-only suppression never counts. The state assumption count<=20 is
inductive (initial count=0 and post-bound), not an input-packet restriction. All four
lanes remain constrained even when count saturates. ErrorStatus is unconstrained by
mode or input presence and must equal the post-count threshold result every dispatch.

Arithmetic review enumerated all 21 reachable prior counts and all 16 four-lane
rejection masks: the guarded u16 expression equals min(20, prior+rejections) in all
336 cases and is bounded/nondecreasing. This is a finite arithmetic sanity check,
not a generated GUMBOX test or Verus proof.

## Temporal monitor and limitations

```
(In(rejected_count) < error_threshold() and ErrorStatus) implies
  Eventually [1,2] (Mode == SW::OperatingMode.Recovery)
```

Under initialization, monotonicity and exact ErrorStatus, this antecedent is true only
at the first threshold-crossing dispatch D0. The temporal window checks frozen Mode
at D1 or D2 and is not restarted by repeated true ErrorStatus. The monitor clause does
not force the application to change mode: it observes the result of the separate
manager/publication path. Negative missing/late-publication traces must demonstrate
actual verdict availability and one-time logging during D2 after generation.

The contract does not express instruction ordering of final ErrorStatus publication,
one-time diagnostic calls, generated monitor execution or reporting time. W2/W3 must
check these explicitly, including empty dispatches, D1/D2 success, D3/never failure,
repeated true status and reboot reset. No inherited timeout deferral is accepted.

## Specification hook boundary

The existing msg_is_wellformed and COMMAND flash hooks remain component-owned @spec
definitions; SECURE_COMMAND has a separate named @spec hook. These declarations
are not definitions of the MAVLink protocol and do not by themselves constrain CRC,
metadata, field reads or file-transfer acceptance. W2 must supply their definitions
and independent executable implementations, refine exactly-one-frame/v1/v2/CRC-extra/
flags/signature/truncation checks, and pin the dialect manifest. The actual definitions
must be reviewed, type-checked and audited again if they change the accepted meaning.
No protocol-validation completeness or proof is claimed at this structural contract gate.
Approval here preserves these obligations; it does not waive them or authorize arbitrary
hook behavior. Existing source-project contracts informed the counter/monitor pattern;
no source project's approval or verification evidence is inherited.

## Catalog pass

AP-1: no tautological clauses. AP-2: rejects require NoSend without a weak disjunct.
AP-3: explicit no-input clause on each lane. AP-4: every carrier field is preserved;
Mode gates forwarding; ErrorStatus and count are constrained. Hook semantics pending
as stated above. AP-5: each lane partitions into absent, present allowed, and present
rejected; Normal/Recovery covers both enum values. AP-6: each packet output exports
its own allowed invariant. ErrorStatus's relation to internal count belongs in compute,
not a one-port integration clause. AP-7: Recovery and allowed forwarding cannot overlap;
rejected and allowed are complements; other simultaneous clauses agree. AP-8: no
receiver-side integration assumptions; incoming malformed carriers are handled, not
excluded. AP-9: no randomness/variation obligation.

## Demonstration tests

Per CompGUMBOSpec.3 pre-CodeGen review, demonstrations use the revised generated
GUMBOX after regeneration in CompDev.3. Existing generated code lacks the new mode,
count and carrier interfaces. Deferred regression cases: MV-1 Recovery-with-allowed
input; MV-2 threshold crossings on every lane, multiple rejections, malformed plus
blacklisted counted once, empty dispatch, Recovery counting and saturation; MV-3
modified or disallowed output. Protocol-hook vectors and temporal monitor traces are
separate mandatory W2 evidence. No Verus run claimed for this specification audit.

## Sign-off requested

Approve this dispatch/state/monitor contract structure to continue with ModeManager
contracts. Protocol-hook refinement, actual monitor timing/reporting and application
proof/test evidence remain required by the approved W2/W3 plan.

## Approval

Developer (user), 2026-11-19: “I approve”, responding to the MAVLinkFirewall dispatch/state/monitor contract sign-off. CompGUMBOSpec(MavlinkFirewall).AP1 complete. W2 protocol-hook refinement and runtime-monitor validation remain required.
