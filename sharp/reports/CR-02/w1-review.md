# CR-02 W1 wave review

Date: 2026-11-19. Profile: audited. Status: W1 work/gates completed; ChangeExec.AP1
wave approval pending. This is an intermediate scaffold, not functional acceptance.

## Delivered

- Six-component model, single sampled Mode fan-out, ErrorStatus feedback, bounded
  MAVLink carrier and four-lane preservation. All component contract reviews approved.
- Non-vacuous generated system properties for carrier preservation/bounds, Tx size
  safety and Recovery propagation. Current manager-last schema: 45 verified, 0 errors;
  three premise-removal controls fail as expected. Logical-channel abstraction limits
  remain as reviewed in runtime-codegen-review.md.
- In-place HAMR generation with existing editable bodies preserved before adaptation,
  followed by edits only to developer-owned Rx/MAVLink application code and VMM user C.
- Rx constructs frame+offset+length with declared IPv4/UDP length validation. MAVLink
  reads the bounded slice and forwards the entire original carrier. VMM receives each
  MAVLink lane into a correctly sized carrier, then copies only ethernet_frame into
  the existing raw-frame receive path. Direct lanes and transmit interfaces unchanged.
- Actual generated manager-last cycle retained, no manual schedule override. Nanosecond
  allocation is 600000/300000/300000/300000/300000/100000, total 1900000.
- Removed three confirmed orphan generated UdpFrame artifacts (old C queue header,
  implementation, and unreferenced Rust type file); recorded hashes and recovery archive.
- Architecture documentation updated with an explicit W1 snapshot and pending W2 behavior.

## W1 verification gate

| Check | Result | Evidence |
|---|---|---|
| Baseline versions/tests/proofs | Captured for both board settings; baseline firewall_core test compile issue separately recorded | baseline/ |
| Full model type-check | Well-formed | system-proof-manager-last/installed-model-tipe.log |
| Assembly handshakes | N=0, vacuous by design, as amended | integration-check-results.json |
| Non-vacuous system properties | 45 verified, 0 errors; 3 negative controls fail | system-proof-manager-last/ |
| Generated schedule units/order | Exact 1900 us cycle, manager last | runtime-schedule-check.json |
| C carrier layout | AArch64 size 1604; u16 fields at offsets 1600/1602 | carrier-c-layout.log |
| Rust APIs/components | All 5 Rust component crates compile for zcu102 and qemu_virt_aarch64: 10 successes | w1-compile/results.json; mavlink-results.json |
| C interfaces/VMM | 31 translation units per board compile with -Wall -Werror, including generated bridges/queues, VMM user code and virtio/net.c | w1-compile/c-results.json |
| R2U2 generated artifact | Pinned compiler 4.2.4 produces spec.bin and generated resource config; monitor-bearing crate compiles on both boards | w1-compile/*-mavlink.log; summary.json |

The C scan initially included one stale UdpFrame queue and failed on its removed C
payload type. After reference-checked orphan cleanup, all 31 current units compile on
both boards. Initial logs are retained as *.initial.log and c-results-initial.json.
These are translation-unit and static-library compile checks, not complete image-link,
application proof, unit-test/coverage, runtime or hardware acceptance results.

The board SDK/config include path was supplied separately for every Rust/C build.
The driver uses its existing board-specific feature selection. LLVM warning-as-error
C checks use the existing libvmm/sDDF and board defines. No VMM C proof is claimed.

## Scaffold boundaries requiring W2

Existing executable Rx/MAVLink policy has only been adapted to the new interfaces.
Mode gating, retained count update/final ErrorStatus publication, full framing/CRC/
dialect/SECURE_COMMAND policy and diagnostics are not yet implemented or verified.
ModeManager still has generated initialize/compute scaffolding and no functional latch
implementation. Existing tests need migration to the new mode/carrier/state APIs.

The new SECURE_COMMAND GUMBO hook has no baseline body. Its developer-owned Verus
hook is explicitly uninterpreted, matching the approved abstract @spec boundary; its
GUMBOX executable hook deliberately calls unimplemented! rather than inventing policy.
W2 must replace both with reviewed definitions and independent executable logic.
This hook is not invoked by the current legacy live classifier; GUMBOX evaluation
that reaches it will stop. No acceptance tests or component proof run is claimed for
this scaffold, and no image was built or deployed from it.

R2U2 monitor compilation does not show timely verdict delivery or one-time same-D2
logging. The generated handler remains scaffolding. W2 must exercise real generated
monitor traces and reporting, including missing/late mode updates and empty dispatches.
The baseline firewall_core src_port test-initializer compile error remains tracked.

## Build preservation and tooling

Host toolchain unchanged. Docker r2u2_cli 4.2.4 was installed with its existing Rust
1.97.1 using --locked. The component make invocation uses -o r2u2_cli to avoid the
generated recipe repeatedly installing via an unavailable +stable toolchain. The
actual pinned compiler still compiles the .c2po/.map into .bin/.cargo config. Generated
monitor source has an unreachable-pattern warning; it was not manually patched.

No generated marker region was edited by the agent. User app/helper bodies were
adapted after generation. The GUMBO model and its contract meaning did not change
in this adaptation. No new model assumptions or proof axioms were introduced.
Global tool upgrades, driver DMA changes, guest/network settings and image deployment
were not performed. Generated trailing whitespace remains recorded rather than
manually changing generator output.

## Developer-owned reconciliation

LLR-20 still describes manager-first order. The developer explicitly directed retaining
the generated cyclic rotation; budgets, once-per-cycle dispatch and D2 requirements
remain unchanged. Suggested order/budget wording is in runtime-codegen-review.md.
Requirements were not edited. Document reconciliation remains with the developer;
wave approval should acknowledge that pending wording rather than claim it is updated.

## Next wave and approval

Approve W1's reviewable intermediate state and compile/proof evidence to start W2:
component implementations and proof/test/coverage work for RxFirewall, MavlinkFirewall,
ModeManager; shared network/parser refinement, metadata pinning, real R2U2 tests,
and Tx/driver regressions. All W3 deployment, timing and developer-operated ZCU102
acceptance obligations remain. The W1 scaffold must not be represented as a completed
or verified CR-02 implementation.
