# MAVLink parser using upstream Vest

Both this crate and the MAVLink firewall use the official `vest_lib` crate from
https://github.com/secure-foundations/vest, pinned to commit
`e0671fbbec7c7a4daeb5581fd12d21ec89ec005c` (Vest 0.2.0).
No library source is vendored or patched locally.

Regenerate from this directory using the matching official compiler:

```sh
cargo +1.97.1 install --git https://github.com/secure-foundations/vest \
  --rev e0671fbbec7c7a4daeb5581fd12d21ec89ec005c --locked vest
vest src/mavlink.vest -o src/mavlink.rs
```

`src/mavlink.rs` is compiler output. The grammar accepts only the unsigned and
signed v2 incompatibility flag values and selects a 13-byte signature for the
signed variant. The `parse_mavlink_msg` entry point composes the generated frame
parser with Vest's `AndThen(Tail, MavlinkMsgFmt)` to require exact consumption.
This composition lives in `src/lib.rs` because the pinned compiler emits
serializer proof obligations it cannot discharge for a top-level
`Tail >>= mavlink_msg` definition.

`parse_validated_mavlink_msg` adds dialect membership, version-specific payload
lengths, and CRC validation using the parsed fields. The CRC calculation reads
the original header and payload bytes and uses the pinned dialect extra.
`DIALECT.md` records how to reproduce that metadata. Signature bytes are
checked for completeness.

The library uses `default-features = false` and `alloc` for the seL4 target.
The shared crates use `vstd` and `verus_builtin_macros` version
`0.0.0-2026-08-23-0033` and `verus_builtin` version
`0.0.0-2026-08-09-0044`. Verification requires Verus `0.2026.08.23.fbbbbcf`,
with Rust 1.97.1. Preserve these aligned dependency pins after HAMR regeneration.
