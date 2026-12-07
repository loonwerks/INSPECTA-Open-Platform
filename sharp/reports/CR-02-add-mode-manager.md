# CR-02 — Add ModeManager

| Field | Closeout record |
| --- | --- |
| Change ID | CR-02-add-mode-manager |
| Date | 2026-12-07 |
| Status | Closed. Developer accepted the final ChangeExec review on 2026-12-07. |
| Baseline | `0e464b1190db52dfbdd722c009ce8b6847d809a8` |
| Final implementation and requirements revision checked | `d08d196fa2e9bde8cb049d951841c2657b652348` |
| Scope | Mode management, receive and MAVLink filtering, shared parser, VMM carrier integration, generated monitor, and deployment |
| Change provenance | [Developer sketch](../action-requests/CR-02-add-mode-manager/add-mode-manager-sketch.md) and [approved plan and review record](../action-requests/CR-02-add-mode-manager/change-plan.md) |

## Requirements reconciliation

Requirement IDs were retained. HLR text and the data dictionary remain
developer-owned. The current LLRs incorporate the authorized metadata,
sampled-control, counter, VMM, and deployment revisions. The developer
updated LLR-20 at `d08d196` to match the approved manager-last schedule and
its 1,900 µs cycle. LLR-12 and LLR-13 preserve ErrorStatus publication
in Recovery while skipping classification and retaining the rejection
count. This developer decision superseded the plan's initial Recovery
counting expectation. HLR-31 still refers to all input channels at each
dispatch. The developer directed preservation of the HLR text.

## Traceability

| Requirements | Model and contract | Implementation and evidence |
| --- | --- | --- |
| HLR-23–29, LLR-10–14 | `sysml/SW.sysml` defines OperatingMode, sampled ErrorStatus and Mode, retained state and update guarantees. `sysml/Platform.sysml` defines Recovery propagation. | ModeManager, RxFirewall and MavlinkFirewall applications and GUMBOX suites cover initialization, publication, retained Recovery, output suppression and count behavior. The system proof checks the connected mode flow. |
| HLR-5, 13, 15, 17, 18, 29 and LLR-1–4, 19 | Four ingress lanes, exclusive routing and bounded carrier guarantees in `SW.sysml` and `GumboLib.sysml`. | RxFirewall and firewall-core check lengths and ports, retain the original frame, and provide bounded UDP payload metadata. The generated Rust/C interfaces and queues carry the new type, and the VMM C adapter passes the preserved Ethernet frame into the existing receive path. |
| HLR-19–22, 31–32 and LLR-5–9, 12–13 | MavlinkFirewall classification hooks, output preservation and saturated count guarantees in `SW.sysml`. | Vest validates exact frame structure and supported flags. The shared parser checks dialect lengths and CRC, and the application implements the blacklist and post-count ErrorStatus. Parser and component tests cover allowed file transfer and rejection paths. The [dialect manifest](../hamr/microkit/crates/mavlink_parser_vest/DIALECT.md) pins source and generation inputs. |
| HLR-30 and LLR-15–18, 20 | GUMBO monitor in `SW.sysml`; generated C2PO specification, binary and runtime bindings; approved MCS schedule in `meta.py`. | The monitor callback logs a missed deadline once per boot. Generated-monitor host tests cover D1, D2, D3 and missing Recovery. Both board images embed the reviewed schedule and monitor. The deployed timing limitation is documented below. |
| HLR-12, 14, 16 and LLR-4, 19–21 | Tx validity and size contracts plus the system proof of the Tx-to-driver bound. | Tx and shared parser regressions cover malformed IPv4 UDP, maximum Ethernet size, ARP sizing and byte preservation. Driver tests cover all four lanes and six size boundaries using the QEMU device mock. Tx has no Mode input. |

The final SysML model type-checked as **Well-formed**. HAMR generation
updated the Rust bridges and GUMBOX oracles, C bindings and queues,
scheduler metadata, R2U2 artifacts, and `sys_cr02_proof` from the
corresponding model. The application, tests, VMM carrier adapter, and
preserved monitor callback are developer-written integration. W1 records
the generation and preservation evidence. [W1 review](CR-02/w1-review.md)
· [Generation review](CR-02/runtime-codegen-review.md)

## Final test and verification pass

| Crate | Host tests passed | Initialize lines | Compute lines | Verus obligations per board |
| --- | ---: | ---: | ---: | ---: |
| RxFirewall | 6 | 4/4 | 51/51 | 42 |
| TxFirewall | 8 | 4/4 | 48/48 | 20 |
| MavlinkFirewall | 14 | 7/7 | 27/27 | 43 |
| ModeManager | 5 | 6/6 | 12/12 | 9 |
| Ethernet driver component | 3 | 5/5 | 5/5 | 18 |

Shared tests passed for firewall-core (24), the MAVLink parser (3), and
the Ethernet driver core (8), for **71 tests total**. The driver host
component tests use the mocked QEMU interface. Previously approved branch
coverage gaps and the C/VMM and hardware trust boundaries are documented
in the [W2 review](CR-02/w2-review.md).

The final Verus pass used both board feature sets and the project Docker
toolchain. The regenerated system proof used the pinned temporary harness
with the current generated sources. Verus reported zero errors for the
board components and verified 41 firewall-core, 231 parser, and 45 system
obligations. The Docker orchestration returned a nonzero status despite
the completed per-crate proofs and zero-error verifier summaries. See the [final-pass logs](CR-02/final-pass/).

## Deployment and deferred evidence

Verified loader builds completed for both boards at the W3 build
revision `2cc00d3`. QEMU produced 1,939 MAVLink v2 datagrams and
returned an accepted acknowledgement and version reply to a read-only
request. A later Verus-enabled QEMU build also passed. The developer's
ZCU102 serial log shows scheduler startup, MAVLink routing and five
rejections, followed by interleaved messages consistent with a Recovery
transition and a timeout. The serial capture does not correlate those
messages to individual dispatches. The developer closed W3 with deployed
Recovery/D2 timing and post-Recovery ingress suppression evidence deferred.
The host monitor tests establish logical dispatch behavior. [W3 schedule](CR-02/w3-schedule-review.md) · [Build and runtime evidence](CR-02/w3-build-and-runtime.md)

The change preserves the four-lane topology and the Ethernet driver
hardware/DMA boundary. The W3 scheduler retains the approved board-common
budgets and manager-last order. The runtime evidence is scoped to the
recorded image builds and captures. The developer accepted the final report at `ChangeExec.AP2` on 2026-12-07.
