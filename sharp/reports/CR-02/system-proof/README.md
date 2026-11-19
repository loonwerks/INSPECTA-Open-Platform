# CR-02 system-proof evidence

Accepted proof sources are under hamr/microkit/crates/sys_cr02_proof. They are
verbatim HAMR output. model contains the input models. Actual project Platform.sysml
contains the same composition. No project runtime code was regenerated in this step.

The generated manifests pin a newer toolchain than the project currently uses.
The separate proof-harness manifests pin the existing Docker Verus release without
editing generated sources/manifests. The lib paths refer directly to generated files.
From this directory with Rust 1.97.1 and Verus 0.2026.08.23.fbbbbcf:

```
cd proof-harness/proof
RUSTC_BOOTSTRAP=1 cargo-verus verify -Z build-std=core,alloc,compiler_builtins -Z build-std-features=compiler-builtins-mem --target aarch64-unknown-none -- --rlimit 100 --smt-option smt.random_seed=7
```

verus-final.log: 45 verified, 0 errors. The initial log retains the two missing
loop-invariant failures, corrected in the model and regenerated before the final run.
negative-controls contains expected-failure logs, premise-removal counts, and modified
VC files. These are deliberately weakened test copies, not accepted proof artifacts.
manifest.json hashes the accepted source and evidence files.
