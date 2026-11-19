# RxFirewall GUMBO contract audit and sign-off

Component: RxFirewall. Model: sysml/SW.sysml (RxFirewall GUMBO block) and
sysml/GumboLib.sysml (routing/bounds helpers). Date: 2026-11-19.
Auditor: HAMR GUMBO Contract Audit. Classification: security-critical.
Workflow: CompGUMBOSpec(component=RxFirewall), audited. Status: awaiting AP1.

## Executive summary

The revised contract covers every lane in both modes, including no-input dispatches.
Five baseline gaps were addressed; no catalog finding remains open in this Rx contract.
Full installed model type-check: Well-formed; see rx-contracts-tipe.log.
This is specification review, not implementation verification or deployment acceptance.

## Findings and revisions

| ID | Catalog | Severity | Baseline counterexample | Resolution |
|---|---|---|---|---|
| RX-1 | AP-7 | High | Recovery plus valid ARP required forwarding, conflicting with HLR-29 | All allow antecedents require frozen Mode Normal; Recovery requires both lane outputs absent |
| RX-2 | AP-5 | High | Normal, valid IPv4 UDP source 14550/destination 68 could follow direct route | Direct route now separately excludes source 14550 and destination 14562 |
| RX-3 | AP-4 | High | Correct frame plus output offset 65535 and arbitrary length satisfied frame-only equality | Equality additionally requires valid_mavlink_carrier: exact offset 42 and validated UDP payload length |
| RX-4 | AP-5 | High | IPv4 total length 9000 or UDP length 7 could be treated as routable | IPv4 range 20..1586; UDP route requires IP >=28, UDP >=8 and UDP length == IP length-20 |
| RX-5 | AP-6 | Medium | No exported port invariant for bounded MAVLink output | Per-lane output integration guarantees export direct policy and valid carrier |

Representative revised clauses (applied to lanes 0..3):

```
Mode == SW::OperatingMode.Recovery implies (NoSend(VmmOut0) & NoSend(MavlinkOut0));
not HasEvent(EthernetFramesRxIn0) implies (NoSend(VmmOut0) & NoSend(MavlinkOut0));
```

Allow-direct guarantees require Normal, input present and valid ARP or strict allowed
UDP, then require unchanged direct output and no MAVLink output. Allow-MAVLink
requires Normal, input present and exact MAVLink UDP endpoints, then requires the
unchanged frame with valid payload offset/length and no direct output. Disallowed
frames require both outputs absent, independently of mode. Initialize emits no frames.

## Catalog pass

AP-1: no tautological assumptions or guarantees. No compute input assumptions.
AP-2: drop consequents use conjunctions of NoSend, with no forwarding alternative.
AP-3: explicit empty-input clauses cover every lane.
AP-4: mode and all carrier fields constrain results.
AP-5: enum has two cases; Normal partitions into ARP, direct UDP, MAVLink UDP,
and complement; Recovery and absent input force no output. UDP underlength or
inconsistent declarations fall in the disallowed complement. TCP and IPv6 are dropped.
AP-6: output filtering/bounds invariants exported on all eight packet outputs.
AP-7: ARP and IPv4 are disjoint by EtherType; direct and MAVLink routes are disjoint
by endpoint rules; all allow clauses exclude Recovery and disallowed predicates.
Empty-input clauses cannot conflict with clauses requiring input presence.
AP-8: Rx uses no receiver integration assumptions. Exported invariants reflect its
own filtering. Downstream contracts/integration checks are pending workflows.
AP-9: no randomness, freshness or variation requirement applies.

## Requirement traceability and boundary

| Requirements | Contract home |
|---|---|
| HLR-5/13/18 | hlr_05_13_rxN_direct; hlr_18_llr_3_rxN_mavlink and shared route predicates |
| HLR-15/17/29 | hlr_15_rxN_disallow; hlr_17_rxN_no_input; hlr_29_rxN_recovery |
| LLR-1/2 | Independent per-lane clauses; opposite output forced absent; existing four queue-one lanes |
| LLR-3/4 | input_eq_mav_output, valid_mavlink_carrier, strict valid_ipv4_udp and bounded valid_ipv4_length |
| LLR-5 | No MAVLink payload parsing in Rx predicates |
| LLR-10/11 | Mode refers to input snapshot; no local mode re-read/state introduced |
| LLR-18 | Logging remains an implementation/runtime-test obligation |

GUMBO postconditions constrain dispatch results. They do not by themselves establish
bridge sampling/default retention, memory access safety of executable implementations,
queue capacity enforcement, diagnostic order or runtime timing. Mode startup Normal
must be established by manager initialization/generated sampled plumbing. These are
pending implementation/integration evidence, not waived requirements.

Shared valid_ipv4_length now uses 20..1586; Tx contract behavior changes through this
helper. Tx/shared-bound review and proof regressions remain required before W1/W2
acceptance. No executable Rust, VMM or schedule source has been changed here.

## Demonstration tests

Specification-only review of the new interfaces: existing generated Rx GUMBOX still
uses UdpFrame_Impl and lacks Mode, so it cannot evaluate these revised contracts.
Per CompGUMBOSpec.3's pre-CodeGen rule, generated-oracle demonstrations are deferred
to CompDev.3 after regeneration. Regression cases RX-1..RX-5 must assert rejection
of the counterexamples above using the updated GUMBOX postcondition functions.
No Verus run is claimed for this contract audit.

## Sign-off requested

Approve the RxFirewall contracts and the audited revisions to their shared networking
helpers to continue with MavlinkFirewall contracts. No findings are waived. Runtime,
logging, bridge initialization and shared Tx regressions remain tracked future evidence.

## Developer-requested specification readability revision

Named byte-count helpers and big-endian field getters now express IPv4/UDP lengths.
The UDP route reads ipv4_contains_udp_header, udp_contains_header and
udp_length_matches_ipv4_payload. Carrier checks use udp_payload_offset_bytes and
udp_payload_length_bytes. Tx size equality uses ipv4_total_length_bytes plus
ethernet_header_bytes. Existing public helper signatures remain unchanged.

Equivalence was checked by definition expansion against the captured pre-edit file:
IPv4 total length is the same big-endian bytes 16/17; UDP length is bytes 38/39;
constants remain 14,20,8,28,1586,42 with u16 types; subtraction guards and operand
order are unchanged. This is direct substitution, not a new policy or proof claim.
The pre-existing little-endian ipv4_length helper remains unchanged; callers of the
new getters explicitly request network-order fields. No executable/generated Rust,
requirements, ports or layouts were edited. Full-model type-check passes. Generated
Verus checks remain pending regeneration; they cannot validate this model revision yet.

## Approval

Developer (user), 2026-11-19: “I approve RX firewall contract updates”. Includes the named IPv4/UDP readability revision. CompGUMBOSpec(RxFirewall).AP1 is complete.
