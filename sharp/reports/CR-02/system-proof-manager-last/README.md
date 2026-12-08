# Current CR-02 system proofs: ModeManager last

The schema is ArduPilot -> Tx -> driver -> Rx -> MAVLink -> ModeManager.
These sources match the current in-place generated system proof and verified dependency
sources. The earlier ../system-proof bundle retains the historical manager-first result.

Run with project Docker Rust 1.97.1 and Verus 0.2026.08.23.fbbbbcf:

```
cd proof-harness/proof
RUSTC_BOOTSTRAP=1 cargo-verus verify -Z build-std=core,alloc,compiler_builtins -Z build-std-features=compiler-builtins-mem --target aarch64-unknown-none -- --rlimit 100 --smt-option smt.random_seed=7
```

Generated source files are verbatim; the separate harness preserves existing toolchain
pins without editing generated manifests. Final result: 45 verified, 0 errors. Three
negative controls fail at their intended producer-dependent assertions. Control logs and
mutated VC files are evidence only, never accepted proof sources.
