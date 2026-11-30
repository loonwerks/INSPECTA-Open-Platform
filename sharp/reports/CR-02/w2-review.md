# CR-02 W2 review

## Implementation

RxFirewall, MavlinkFirewall, and ModeManager have completed their component
reviews. The application entry points use the verified network or protocol
helpers and generated port APIs. GUMBOX supplies test oracles. The R2U2 handler
reports the deadline verdict through a logging-only callback. RxFirewall's
targeted dispatch test confirms one MAVLink routing diagnostic for the Normal
route and suppression during Recovery.

The developer directed MavlinkFirewall to skip classification and preserve its
count in Recovery, superseding the earlier W2 counting expectation in the
approved plan. LLR-12 and LLR-13 and the generated contracts reflect that
decision. ErrorStatus is still published every dispatch. HLR text was
preserved at the developer's direction. HLR-31's wording about all channels on
each dispatch remains a possible interpretation issue for requirements review.

The pinned ArduPilotMega metadata and reproducibility instructions are in the
[dialect manifest](../../hamr/microkit/crates/mavlink_parser_vest/DIALECT.md).
See the [Rx](w2-rx-coverage.md), [MAVLink](w2-mavlink-coverage.md), and
[ModeManager](w2-mode-manager-coverage.md) component reviews for coverage and
monitor and publication evidence.

## Test and verification results

| Suite | Passing tests | Verus obligations |
| --- | ---: | ---: |
| firewall-core | 24 | 41 |
| MAVLink parser | 3 | 231 |
| TxFirewall | 8 | 20 |
| RxFirewall | 6 | 42 |
| MavlinkFirewall | 14 | 43 |
| ModeManager | 5 | 9 |
| Ethernet driver component with mocked QEMU interface | 3 | 18 |
| Ethernet driver core | 8 | Hardware support crate |
| Regenerated CR-02 system proof | — | 45 |

All listed Verus checks completed with zero errors. Verified static-library
builds passed for each of the five Rust components using both ZCU102 and
QEMU feature sets. Driver component verification covers the Rust boundary.
Hardware and DMA calls remain outside Verus.

The Tx tests exercised malformed UDP, IPv4 total lengths 1586, 1587, 9000,
and 65535, preservation of the maximum frame, 1600-byte output sizing, and
64-byte ARP output sizing. The generated oracle was also exercised on every
lane using ARP, valid UDP, malformed UDP, IPv6, and absent input. LLVM
reported 26/26 application branches and 87/126 GUMBOX branches. All 422
GUMBOX regions were exercised. Uncovered GUMBOX outcomes include oracle
rejection of incorrect outputs and short-circuited combinations of clauses.
These gaps are submitted for W2 review.

The driver test exercised sizes 0, 1, 1599, 1600, 1601, and 65535 on each of
the four transmit lanes through the real Rust dispatch and a mocked device
interface. It compared the bytes and lengths passed to that interface and
confirmed that out-of-range sizes produced no send. The mocked interface
supplies no RX input. LLVM reported 7/10 application branches, with gaps on
the receive path. The driver implementation and its existing size guards
were preserved for both board configurations.

The existing Tx initialization proof now states the generated initialization
API's empty-output premise explicitly. Runtime Tx forwarding behavior is
covered by the regressions and Tx has no Mode input. No hardware, DMA, or
deployment changes were made for these regressions.

## W3 boundary

Loader image builds, QEMU traffic and timing, ZCU102 hardware acceptance,
and the final schedule and requirements reconciliation remain W3 work. The
W2 build evidence covers both board configurations at the component-library
level. Developer-owned LLR-20 schedule wording remains pending.
