# CR-02 W2 MavlinkFirewall coverage review

## Implementation and validation

MavlinkFirewall classifies a bounded UDP payload as exactly one MAVLink v1 or v2 frame, using Vest for supported flags, the signature field, and exact consumption. The validator uses Vest’s parsed fields to check dialect membership, fixed v1 and maximum v2 payload length, and the transmitted checksum. It computes the CRC over the original header and payload bytes with the dialect extra. The classifier checks both firmware-activation rules. Tests exercise the secure operation using decoded values with complete and truncated fields.

Normal mode forwards an allowed carrier unchanged on its original lane. Recovery skips classification and forwarding and preserves the rejection count. In Normal mode the counter saturates at 20. The component publishes ErrorStatus from the post-dispatch count in both modes. The application uses the protocol helpers directly. The GUMBOX protocol hooks implement their generated contracts independently of dispatch state and output APIs.

The ArduPilotMega table was generated from MAVLink XML revision `c3c725aaabb0e10a363d432ade31a5b56ec7eb35` with its pinned pymavlink 2.4.50 revision `1aa625b34ee7038b8a34671931ab9c55455197c0`. The dialect manifest lists the complete include closure, hashes, and generation command. A second generation matched the table byte for byte.

Fourteen MavlinkFirewall tests and three standalone parser tests passed. Coverage cases include supported v1 and v2 frames, legal truncation, FILE_TRANSFER_PROTOCOL forwarding, CRC and CRC-extra failures, unsupported metadata and flags, incomplete signatures, trailing and concatenated frames, lane preservation, threshold crossing, saturation, and count retention in Recovery at both sides of the ErrorStatus threshold.

The monitor test invokes the generated R2U2 binary through the component entry points. It checks Recovery first observed at D1, D2, D3, and never. The reporting latch first sets at D2 for the D3 and never cases and resets on initialization. The targeted test emitted exactly two timeout error lines across the four boot scenarios, one for each missed deadline. Empty later dispatches retain ErrorStatus and the rejection count.

## Coverage

| File | Covered branches | Total | Coverage |
| --- | ---: | ---: | ---: |
| MavlinkFirewall application | 57 | 62 | 91.94% |
| Generated R2U2 integration | 9 | 12 | 75.00% |
| Generated MavlinkFirewall GUMBOX | 107 | 146 | 73.29% |
| Shared wire validator in the component suite | 12 | 18 | 66.67% |

The application gaps include the checksum-valid blacklisted forwarding branches and defensive branches in the oracle and test fixtures. The blacklist classifiers have separate decoded-value tests. The monitor gaps include repeated false callbacks after the timeout latch, non-expired cached verdicts, and a cached false verdict overwritten by a later result within one step. The actual monitor tests exercise the required deadline and the once-per-boot reporting path. The GUMBOX gaps include oracle rejection branches for incorrect outputs and unexercised combinations of input and output clauses. The shared validator's standalone suite exercises wire rejection cases beyond the coverage measured from the component suite.

Docker Verus returned **231 verified, 0 errors** for the shared parser and **43 verified, 0 errors** for MavlinkFirewall after the Vest refactor in an AArch64 run. The monitor's log emission uses a narrow external body that writes the error diagnostic. Actual monitor timing and logging are tested through the generated runtime.

The developer approved the MavlinkFirewall updates and verification results. ModeManager implementation, Tx and driver regression gates, and system-level acceptance remain part of CR-02.
