# CR-02 in-place code generation and corrected schedule review

Date: 2026-11-19. Profile: audited. CodeGen completed; composite boundary review
and revised system-property review pending. W1 remains in progress.

## Generated output

HAMR generated into sharp/hamr/microkit using the existing Microkit annotation and
model-relative output path. Logs: runtime-codegen.log and runtime-codegen-manager-last.log.
Added ModeManager, bounded MAVLink carrier data/queues, sampled Mode/ErrorStatus APIs,
rewoven contracts/GUMBOX, R2U2 monitor scaffolding, system proof crate and build entries.
Existing archived proof evidence and developer requirements were preserved.

No global tool installation or generator source was changed. New ModeManager editable
Cargo.toml and rust-toolchain.toml were seeded from the existing project's August
Verus/Rust 1.97.1 pins. Existing manifests were preserved except HAMR's managed R2U2
dependency region. The generated system-proof manifest still defaults to the generator's
newer toolchain; the separate reviewed proof harness uses the current project pins.

## Preservation checks

runtime-codegen-preservation.json compares all four existing app.rs and tests.rs files
against the pre-generation source snapshot, removing only HAMR-managed marker regions.
All eight editable bodies are unchanged. The custom meta.py tail is byte-identical;
this preserves descriptor/data mappings, QEMU board handling and all custom mappings.
Runtime source hashes before generation are in runtime-codegen-before.json. A complete
pre-generation source archive is retained at /tmp/cr02-runtime-before.tar.gz.

No generated proof bodies, guarantees or API implementation code were manually patched.
The attempted schedule-override command was aborted before its script was created.
There is one generated schedule assignment and no override. Generated formatting includes
trailing whitespace; git diff --check flags it. It was left as generator output rather
than manually reformatted.

## Schedule correction and verification

| Component | Budget ns |
|---|---:|
| ArduPilot | 600000 |
| TxFirewall | 300000 |
| LowLevelEthernetDriver | 300000 |
| RxFirewall | 300000 |
| MavlinkFirewall | 300000 |
| ModeManager | 100000 |

Total: 1900000 ns (1900 us). AST validation of actual meta.py is recorded in
runtime-schedule-check.json. Inputs are sampled before each component dispatch;
all initialization finishes before time_triggered begins. Manager-first is not needed
for initial Normal values. The two cyclic orders preserve MAVLink D0 -> manager ->
Rx -> MAVLink D1 causality. The code generator's domain-ordered output is retained.

The model proof schema now matches this actual order. Recovery_Propagation carries
retained/published mode and the processed-error implication at END and START. MAVLink
may assert a new error before manager runs; the proof does not require that new error
to have been processed prematurely. Manager establishes the implication again before
the next frame. Component contracts and their meaning were not changed.

Current [proof bundle](system-proof-manager-last/README.md): **45 verified, 0 errors**.
All three producer-premise removal controls fail at the intended assertions. Full
installed model reports Well-formed. Historical manager-first proof results remain
in system-proof and are explicitly superseded by this bundle for current scheduling.
The proof still uses HAMR's logical channel model; runtime sampling, monitor deadlines
and physical timing require the previously planned execution evidence.

Generated C carrier layout checked with clang -target aarch64-none-elf: size 1604,
payload_offset at byte 1600, payload_length at 1602. See carrier-c-layout.log.
Rust uses the generated C representation; no separate handwritten carrier was added.

## Requirements feedback (developer-owned)

LLR-20 still names ModeManager first. Suggested replacement: list ArduPilot, TxFirewall,
LowLevelEthernetDriver, RxFirewall, MAVLinkFirewall, ModeManager with respective budgets
600,300,300,300,300,100 us, retaining 1900 us total and all dispatch/timing obligations.
This follows the developer's scheduling correction. Requirements were not edited;
record this as pending developer reconciliation, not as satisfied document alignment.

## Remaining W1 work and limits

Existing Rx/MAVLink application bodies retain the old carrier API. New generated
interfaces therefore need application-level carrier adaptation and VMM C receive
adaptation before the W1 both-board compile gate. Legacy UdpFrame generated artifacts
are retained pending confirmed-reference cleanup during that adaptation. No compile,
application proof, functional-image or runtime-monitor correctness claim is made here.
New ModeManager and R2U2 files are scaffolding; full behavior belongs to W2.

The baseline firewall_core test compile error, W2 protocol-hook definitions/CRC/dialect
manifest, actual monitor timing/reporting, driver/Tx regressions and W3 board acceptance
remain tracked. No new loader image was built or deployed.

## Review requested

Accept the generated-output preservation review and corrected cyclic system-proof
schema/results, then continue W1 with carrier/VMM integration and both-board compile
checks. This is the audited CodeGen sub-workflow boundary and the revised
SysGUMBOSysSpecCheck property-review gate; neither closes W1 as a whole.

## Approval

Developer (user): “approve”, accepting the generation review and corrected cyclic proofs. Continue W1 carrier/VMM adaptation and both-board compile checks.
