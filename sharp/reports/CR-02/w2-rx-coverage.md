# CR-02 W2 RxFirewall coverage review

The W1 approval was recorded on 2026-11-30. RxFirewall reads the frozen mode once per dispatch and suppresses all eight outputs in Recovery. In Normal mode, the direct UDP route excludes both reserved MAVLink ports. The MAVLink route still requires the reserved source and destination pair and uses the payload range validated by firewall_core.

The full SysML model was type-checked with `sireum hamr sysml tipe --sourcepath aadl-lib:. Platform.sysml` from `sysml/`. Sireum reported **Well-formed** with the existing guest OS default warnings. The approved Rx model and generated Rx interfaces were used for this work.

Six Rx tests pass, including the generated initialization and compute property-test harnesses. The compute strategy now supplies both operating modes. A direct entry-point test checks exact packet preservation, exclusive routing, payload offset and length, malformed UDP rejection, and Recovery suppression across all four lanes. A deterministic GUMBOX test covers both modes on every lane with accepted ARP, direct UDP and MAVLink UDP, and rejected TCP, malformed UDP and partially reserved UDP.

| File | Covered branches | Total | Coverage |
| --- | ---: | ---: | ---: |
| RxFirewall application | 56 | 60 | 93.33% |
| Generated RxFirewall GUMBOX | 108 | 152 | 71.05% |

Branch data came from the six-test suite built with Rust branch coverage instrumentation and reported by the matching LLVM tools. The four uncovered application outcomes are absent payload bounds on the four MAVLink forwarding paths. The shared parser supplies bounds for every parsed UDP variant, so those outcomes cannot occur along these paths. The generated oracle reached all 587 regions. Its uncovered branch outcomes include oracle rejections of incorrect outputs, which the passing compute harness cannot produce. This review records partial branch coverage.

## Verification sign-off

The developer approved the coverage gaps. Docker Verus verification for `aarch64-unknown-none` finished with **42 verified, 0 errors**. The initialization proof relies on the generated initialization API starting with empty output ports. The carrier proof connects the shared parser’s validated UDP bounds and routing predicates to the MAVLink output contract. Pattern matching on the frozen mode establishes the Normal and Recovery cases in the prover. The application’s existing external bodies perform logging. No new external bodies, assumptions, or admits were added. All six tests passed again after the proof changes, and the branch counts above were confirmed.

The developer approved RxFirewall verification sign-off. W2 still includes the remaining components, monitor and shared-crate gates. The LLR-20 wording remains developer-owned.

During the W2 regression pass, the MAVLink routing diagnostic was restored at
carrier creation. The targeted Normal/Recovery sequence emitted one routing
line. All six Rx tests passed again.
