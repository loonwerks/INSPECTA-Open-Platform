# CR-02 W3 static schedule review

SysSchedDef was applied to the generated Microkit MCS schedule in
[meta.py](../../hamr/microkit/meta.py), as specified by the CR-02 plan.
The schedule is shared by the ZCU102 and QEMU builds. The W1-approved
manager-last ordering is retained.

| Component | Domain and scheduler channel | Slot start (µs) | Budget (µs) |
| --- | ---: | ---: | ---: |
| ArduPilot | 2 | 0 | 600 |
| TxFirewall | 3 | 600 | 300 |
| LowLevelEthernetDriver | 4 | 900 | 300 |
| RxFirewall | 5 | 1200 | 300 |
| MavlinkFirewall | 6 | 1500 | 300 |
| ModeManager | 7 | 1800 | 100 |
| **Cycle** | | | **1900** |

An AST check of the actual generator output found one schedule assignment
with six distinct user slots. Every channel matches its SysML process domain
and scheduler-to-monitor channel, and each nanosecond timeout matches the
thread's model budget. The summed 1,900,000 ns matches the SysML frame period.
Resolving the aliases in the CR-02 system-proof schema gives the same order.
The regenerated system proof from W2 passed 45 obligations with zero errors.

The scheduler waits for every scheduled partition to report ready, then
advances one slot at a time on timer notifications. Under the slot budgets,
MavlinkFirewall publishes ErrorStatus in its D0 dispatch before ModeManager
runs in the same cycle. ModeManager publishes Recovery then, and the two
firewalls can observe it in their next dispatches. The C sampled-data
receivers retain the last available value. The application and monitor read
Mode within their scheduled dispatch path.

This is static conformance evidence. The system proof assumes the modeled
dispatch boundaries, and the scheduler advances on the timer regardless of
completion. W3 deployment evidence must measure the timing of sampled input,
compute, publication, and the monitor/log path on the actual images. The D2
requirement is expressed in dispatches.

At the schedule review, LLR-20 still described a manager-first initial slot.
The developer has since updated LLR-20 to match the approved manager-last
order, with one dispatch per component and a 1,900 µs cycle. The deployed
Recovery/D2 timing evidence remains deferred as recorded in the
[W3 closeout](w3-build-and-runtime.md).
