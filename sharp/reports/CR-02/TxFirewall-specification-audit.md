# TxFirewall and shared-bound contract review

Date: 2026-11-19. Component: TxFirewall. Model: sysml/SW.sysml and
sysml/GumboLib.sysml. Auditor: HAMR GUMBO Contract Audit. Security-critical.
Workflow: CompGUMBOSpec(component=TxFirewall), audited. Status: awaiting AP1.

## Result

No open catalog findings, none waived. The installed full model is Well-formed;
see tx-contracts-tipe.log. The existing four-lane allow/drop/empty-input contract
remains in place. New per-output integration guarantees explicitly bound sz<=1600.
New initialize guarantees require NoSend on all four outputs. Tx has no Mode port;
its behavior remains independent of Normal/Recovery.

The previously approved shared IPv4 helper now requires total length 20..1586.
valid_output_ipv4_size uses the named big-endian ipv4_total_length_bytes getter
plus ethernet_header_bytes (14). Therefore allowed IPv4 output sizes range 34..1600,
with no u16 addition overflow. ARP output remains exactly 64. Full Ethernet frame
bytes are copied unchanged from corresponding input to output.amessage.

## Requirement traceability

| Requirement | Contract home |
|---|---|
| HLR-7 | hlr_07_txN_can_send_valid_arp, valid_arp, valid_output_arp_size |
| HLR-12, LLR-4 | hlr_12_txN_can_send_valid_ipv4; valid_ipv4_length; valid_output_ipv4_size; llr_4_txN_carrier_size_bound |
| HLR-14 | hlr_14_txN_disallow and complement of tx_allow_outbound_frame |
| HLR-16 | hlr_16_txN_no_input and hlr_16_initial_txN |
| LLR-1/19 | Same four corresponding lanes, frame types and Tx topology |

N denotes 0..3. The global lower length bound is part of the LLR-4 safe-networking
refinement already reviewed with Rx; it is not a new Tx routing exception.

## Catalog review

AP-1: guarantees constrain independent outputs; no tautologies or input assumptions.
AP-2: disallowed input requires NoSend, with no alternate forwarding disjunct.
AP-3: each lane's HasEvent(input) | NoSend(output) excludes fabricated empty-input output.
AP-4: frame bytes and output size are constrained; no omitted control input.
AP-5: present frames partition into valid ARP, valid IPv4 and disallowed complement;
absent inputs and initialization are covered explicitly.
AP-6: existing integration exports valid ARP/IPv4 and exact output sizing; explicit
new size bounds make the carrier safety property directly available downstream.
AP-7: ARP/IPv4 are disjoint by EtherType; disallowed complement cannot overlap either
allow case. Bound agrees with both exact sizing rules.
AP-8: no receiver integration assumptions; own output properties are exported.
AP-9: no variation/randomness requirement.

## Boundary examples and pending evidence

IPv4 total length 1586 with otherwise valid header requires size 1600 and unchanged
bytes. Length 1587, 9000 or 65535 is disallowed. Length below 20 is disallowed.
Valid ARP retains size 64. Absent input requires no output. These implications hold
independently on every lane and require no Normal/Recovery condition.

The contracts are ahead of generated Rust; no new executable proof/test claim is
made. Following code generation, CompDev must verify the shared executable maximum,
Tx sizing proof and all component regressions for both boards. Driver defensive size
handling remains unchanged and requires its own regression evidence. The baseline
firewall_core test initializer compile error remains tracked for repair.

## Demonstration tests

Pre-CodeGen contract review per CompGUMBOSpec.3: existing generated specifications
predate the shared bound, so they do not establish this revision. No open finding
requires a permissiveness demonstration. CompDev must exercise IPv4 lengths
19/20/1586/1587/9000/65535, ARP size, absent inputs and lane correspondence with the
updated generated GUMBOX and independent implementation.

## Sign-off requested

Approve the Tx/shared-bound contract review to continue W1 with integration checking
and code generation under their audited gates. Runtime and executable verification
obligations remain required; no requirements document was edited.

## Approval

Developer (user), 2026-11-19: “approve”. Tx/shared-bound contract sign-off complete. Executable regressions remain pending.
