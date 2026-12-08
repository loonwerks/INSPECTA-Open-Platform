# Core-owned UDP payload bounds

Date: 2026-11-30. Developer-requested implementation follow-up to the carrier helper
readability review. This does not advance the pending ChangeExec W1 approval or claim
completion of W2 application behavior.

## Implementation

firewall_core owns PayloadBounds (offset/length, in bytes from Ethernet frame start).
EthFrame::parse caches an optional validated range; udp_payload_bounds() returns a
small Copy value without borrowing or owning packet bytes. The original frame must
be paired with its own parse result. Like the existing representation fields, the
cached field is public to preserve transparent cross-crate open Verus specifications;
validity is established by the parser contract for its input, not by arbitrary caller
construction or later mutation of representation fields.

UdpRepr now includes declared length and parses the actual eight-byte UDP header.
The supported IPv4 total-length maximum is 1586; minimum is 20, and the declared
packet must fit the supplied frame after its Ethernet header. The core only constructs
bounds when UDP length is at least eight, equals IPv4 length minus the fixed IPv4
header, and therefore fits the validated IPv4 packet and carrier. Payload offset is
derived from EthernetRepr::SIZE + Ipv4Repr::SIZE + UdpRepr::SIZE (42), with no duplicate
wire reads or arithmetic in RxFirewall.

Tx policy is preserved: malformed UDP lengths do not erase otherwise valid IP
metadata. Such packets have no payload bounds. If IP declares less than a complete
UDP header, Ipv4ProtoPacket::UdpHeaderMissing represents that fact without reading
padding as UDP ports/length. Rx filters missing/invalid UDP bounds before either
forwarding route and copies the validated bounds into the generated MAVLink carrier.
No generated code, GUMBO model, requirement, direct-lane or Tx application code changed.

EthFrame::parse retains its pre-existing minimum supplied-slice preconditions; this
change does not turn it into an arbitrary-short-input parser. Declared lengths within
a suitably sized supplied slice are validated. RawEthernetMessage callers supply 1600
bytes. Core tests also exercise a 64-byte supplied slice containing a too-large declared
IP packet.

## Evidence

- Core tests: 24 pass. Includes empty/max payload, storage padding, malformed UDP
  lengths, IP underflow/overflow boundaries, physically truncated frame, no UDP bounds
  for TCP/IPv6, and missing UDP header without loss of Tx IP metadata.
- Core Verus: 41 verified, 0 errors. Parser postconditions establish the presence,
  exact offset/length and containment of valid bounds; getter returns the cached value.
- Rx and Tx release static libraries compile for zcu102 and qemu_virt_aarch64 (4 builds).
- Tx tests: 4 pass.
- Rx tests remain blocked by the existing generated-test macro invocation missing its
  Mode argument. Full Rx verification still fails pending initialization/carrier-output
  obligations; Tx verification fails its existing empty-output initialization guarantees.
  No claim of complete component verification is made. Captured consumer logs describe
  these separate W2 gaps.

The legacy core test fixture missing src_port was repaired as part of updating its
UdpRepr construction for the new length field. Existing representation fixtures now
include the cached optional metadata. No test was deleted or disabled.

The existing core Makefile's verify target puts --release after --target, rejected
by installed cargo-verus. Verification used the equivalent valid argument order:

```
RUSTC_BOOTSTRAP=1 cargo-verus verify --release -Z build-std=core,alloc,compiler_builtins -Z build-std-features=compiler-builtins-mem --target aarch64-unknown-none -- --rlimit 100 --smt-option smt.random_seed=7
```

No assumptions, admits, external bodies or disabled verification were added. Existing
GUMBO firewall contracts were not weakened to accommodate the parser. The network
specifications were updated to express the requested tighter packet bounds. Proofs
use Docker's existing Rust 1.97.1 / Verus 0.2026.08.23.fbbbbcf. Logs, build results and
final source hashes are in core-payload-bounds/.
