# CR-02 W1 structural architecture review

Date: 2026-11-19. Workflow: ChangeExec / SysModeling. Profile: audited.
Status: SysModeling.AP1 approved by Developer (user), 2026-11-19: “I approve the model updates”. W1 remains in progress.

## Execution baseline

Approved plan baseline: `0e464b1190db52dfbdd722c009ce8b6847d809a8`.
Execution baseline: `1c4be605c50885c78109d5cdd2c3a0e1aed5c074`.
Drift consists of approved planning records and the five explicitly authorized LLR edits;
no model or HAMR source drift existed before execution. Baseline hashes and logs are
in [baseline/baseline.json](baseline/baseline.json) and [baseline/results.json](baseline/results.json).
Requirements remain unchanged during this execution. The retired CR-01 data dictionary
is preserved; current LLR-3 supplies the carrier definition.

## Architecture delivered

| Element | Structural change | Requirement home |
|---|---|---|
| OperatingMode | Normal and Recovery enumeration; Normal initialization is a forthcoming contract/implementation obligation | HLR-24/26; LLR-10/11 |
| ModeManager | Rust periodic thread in native process, domain 7, 1 MiB stack; sampled ErrorStatus input and one sampled Mode output fanning out to both firewalls | HLR-23/24/26/27; LLR-11/14 |
| RxFirewall | Sampled Mode input, four bounded MAVLink carrier outputs | HLR-29; LLR-1–4/10/11 |
| MavlinkFirewall | Sampled Mode input and ErrorStatus output; four carrier inputs/outputs | HLR-25/28/31/32; LLR-5–13 |
| ArduPilot/VMM | Four MAVLink inputs accept the carrier; adapter will extract original ethernet_frame | LLR-19 |
| Feedback/fanout | Mavlink.ErrorStatus → manager.ErrorStatus; manager.Mode → Rx.Mode; manager.Mode → Mavlink.Mode | HLR-24–29; LLR-11/12/14 |
| Runtime monitor | Associated with MAVLinkFirewall per LLR-15; observes its frozen Mode and final ErrorStatus; specification and implementation pending | HLR-30; LLR-15–18 |
| Ethernet/Tx/direct Rx path | Existing frame types, lanes, connections and component budgets preserved | Existing firewall requirements; LLR-19/21 |

`MAVLinkUDPMessage_Impl` contains `ethernet_frame: RawEthernetMessage` (1600 bytes),
`payload_offset: Unsigned_16`, and `payload_length: Unsigned_16`. The four numbered
Rx→MAVLink→VMM lanes retain their ordering. Bounds relating offset/length to the frame,
strict UDP eligibility, and CRC/dialect classification are forthcoming contract obligations.
Legacy unused UDP carrier/helper definitions remain until contract/code-generation cleanup.

All six component periods and processor frame are 1900 µs; processor clock is 1 µs,
maximum domain 7. Intended approved schedule:

| Slot | Budget µs |
|---|---:|
| ModeManager | 100 |
| ArduPilot | 600 |
| TxFirewall | 300 |
| LowLevelEthernetDriver | 300 |
| RxFirewall | 300 |
| MavlinkFirewall | 300 |

Budgets total 1900 µs. The model records periods and budgets. Actual slot order is a
later meta.py change; the existing generated runtime schedule has not been updated.

## Validation and limitations

Both baseline and modified full models report `Well-formed!`; installed-model output
is [sysmodeling-tipe.log](sysmodeling-tipe.log). Informational CASE OS assumptions default
to Linux as in the baseline. Type checking does not prove behavioral contracts.

Baseline component make test/verus targets returned success for both zcu102 and
qemu_virt_aarch64. Mavlink has 8 passing tests, Rx 4 and Tx 4 per board. The driver test
target is a no-op; its separately invoked core tests pass all 8. Driver verification
reports 18 verified, 0 errors per board. Other verification targets can reuse cached
proof artifacts; command success is not a claim of a fresh proof run for each board.
Parser tests pass but contain zero tests.

The additional firewall_core test target fails to compile at src/lib.rs:456: a test's
UdpRepr initializer omits src_port. This is a captured pre-existing baseline failure;
see [baseline/firewall-core-test.log](baseline/firewall-core-test.log). Repair and rerun
this test before claiming a fully passing implementation validation suite.

Existing GUMBO signatures and equality helpers were adapted to carrier types only.
Mode guards, persistent state/defaults, rejection counting, recovery latching and R2U2
monitor semantics are not yet specified or verified. Behavioral requirements have
component homes above and will be completed in CompGUMBOSpec. The baseline Rust code
has not been regenerated and does not implement the changed model. No new image was
built or deployed; hardware acceptance remains with the developer.

## Approval requested

Approve the structural architecture to continue W1 with CompGUMBOSpec, integration
checking, code generation, VMM adaptation and schedule changes under the approved plan.
SysModeling.AP1 requires: “stop; present a summary; await approval” under audited profile.

Developer-requested architecture revision: consolidated ModeManager outputs into one sampled Mode port, with a single process passthrough and two system connections. Full model type-check rerun successfully. Architecture subsequently approved by Developer (user), 2026-11-19.

Approval recorded after the single Mode fan-out revision. This approves the structural model; subsequent component contracts retain their audited sign-off gates. The earlier statement locating the runtime monitor in ModeManager was a reporting error, corrected to MAVLinkFirewall per LLR-15.

## Developer scheduling correction — 2026-11-19

Developer explained that initialization completes before time_triggered calls and
inputs are updated immediately before each component dispatch, not at frame start.
Developer accepted retaining generated ModeManager-last order and instructed “continue”.
The current cycle is ArduPilot -> Tx -> driver -> Rx -> MAVLink -> ModeManager.
It is a rotation of manager-first with the same causal MAVLink D0 -> manager -> Rx ->
MAVLink D1 order. No schedule override was applied. The earlier claimed necessity for
manager-first initialization or Recovery propagation was incorrect and is superseded.
Current proofs and review: runtime-codegen-review.md and system-proof-manager-last/.
