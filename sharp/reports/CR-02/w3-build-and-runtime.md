# CR-02 W3 loader builds and runtime evidence

The developer approved the static schedule review. Both loader images were
built from source commit `2cc00d3b934b5a970fb27c5ffd85ee7d41bd6a77`
using the project Docker image `microkit_mcs-microkit_provers:latest`.
The toolchain was Microkit SDK 2.3.0, Rust 1.97.1, Verus
`0.2026.08.23.fbbbbcf`, and Clang 18.1.3.

On separate staged source trees, `make -j 4 CONFIG=qemu.mk` and
`make -j 4 CONFIG=zcu102.mk` both completed. The default Verus-enabled Rust
build target was used. Each build linked the C and VMM objects and generated its
board-specific Microkit loader. R2U2 compiler and runtime were version 4.2.4.
The build invoked `r2u2_cli compile -o . -b ../../.cargo/config.toml spec.c2po temp.map`.

| Loader | Bytes | SHA-256 |
| --- | ---: | --- |
| QEMU | 155,564,252 | `dec5c084adfd25cca012c40bb16550d53d32c530302bec4e29dcd0c8dc40901b` |
| ZCU102 | 155,595,016 | `2cfc8a0e18df494b1b6fdfed4af181a4bf6c8768d0f4e2d44f97b005e15a4d49` |

Both images contain the same six-slot schedule binary
(`4a4e414f8afaffbebb7615199040ba6bb60292cdcfa09ee12034ff9b714a58f2`).
Decoding that binary confirmed channels 2 through 7, the approved timeouts
600000, 300000, 300000, 300000, 300000, and 100000 ns, and six user slots.
Both loaders also contain the reviewed R2U2 binary
(`d46fb7a585a85c88486ac312dde8e891042beb7bcf64ac97698e4c23d05f2202`).

The staged loader images, Microkit reports, serialized schedules, and full
builder logs are in `/tmp/sharp-w3-images/qemu/` and
`/tmp/sharp-w3-images/zcu102/`.

## QEMU telemetry and monitor evidence

QEMU 8.2.2 ran the verified image with the configured ARM64 DockArdu archive
(SHA-256 `9dcf2ccf77e52eb6bb352d453c3fa8f77a24a59538744f95b6baa70750b2bc18`).
The test container had no external network. Its data disk used QEMU's
10.0.2.2 host address to direct telemetry to the container's loopback listener.

Both boots reached the scheduler readiness barrier for domains 2–7 and mounted
the Linux guest data disk. The four-minute run received no MAVLink telemetry.
The six-minute retry received 1,939 MAVLink v2 datagrams across 34 message IDs,
including 22 heartbeats. Its NIC capture showed 1,939 matching ArduPilot
UDP datagrams from guest port 14562 to listener port 14550, plus DHCP traffic.
The guest serial log contained IPv6 and ICMP filtering diagnostics and
occasional driver channel warnings.

The component-level generated monitor test was rerun. It passed the D1, D2,
D3, and never-Recovery cases and produced one timeout for each missed
deadline. The component test gives logical dispatch timing. The passive QEMU
run demonstrates deployed boot and telemetry. Its logs contain no observed
Recovery transition or D2 timeout.

A separate QEMU run confirmed the return path with a read-only
`AUTOPILOT_VERSION` request. The first request received a matching
`COMMAND_ACK` with result 0 and an `AUTOPILOT_VERSION` reply. The capture
recorded the request from UDP port 14550 to port 14562 and the serial log
recorded the RxFirewall MAVLink route. The QEMU serial and probe logs are
in the staging directory. [MAVLink command protocol](https://mavlink.io/en/services/command.html)

## ZCU102 hardware run, 2026-12-07

The [developer-supplied serial log](../../action-requests/CR-02-add-mode-manager/logs/26_12_07_sharp_zcu102.log)
shows the scheduler passing its readiness barrier (line 308), the Linux
guest starting, and RxFirewall routing MAVLink traffic. MavlinkFirewall
logged five firmware-command rejections (lines 2277, 2324, 2385, 2431,
and 2490). Immediately after the fifth rejection, lines 2491–2492 contain
interleaved messages consistent with a ModeManager transition to Recovery
and one MAVLink mode-transition timeout diagnostic.

The serial capture has no dispatch identifiers or timestamps for those
messages. Their proximity on the console cannot establish when either
firewall sampled Recovery relative to D2. The timeout is a hardware finding
that needs investigation before timing acceptance. The capture also lacks
a loader digest, a ground-station acknowledgement trace, and evidence of
continued test traffic after the transition to confirm ingress suppression.

## W3 closeout — 2026-12-07

The developer approved closing W3 and deferred investigation of the
apparent ZCU102 timeout and the associated deployed Recovery/D2 evidence.
The hardware run establishes boot, MAVLink routing, and the rejection
sequence. Post-Recovery ingress suppression remains unverified.
A dispatch-correlated trace of ErrorStatus publication, ModeManager's
sample and publication, and MavlinkFirewall's frozen Mode and monitor
verdict would distinguish late propagation from an unexpected monitor
verdict. The host monitor test establishes logical D2 behavior, and the
QEMU smoke test establishes bidirectional traffic in Normal mode.
