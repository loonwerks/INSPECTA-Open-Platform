# Workflow Status

Project: sharp / INSPECTA-Open-Platform | Profile: audited | Updated: 2026-12-07

| Step | Status | Updated | Notes |
|---|---|---|---|
| ChangePlan(cr=CR-02-add-mode-manager) | done | 2026-11-19 | Approved by Developer (user) via explicit “approve”; RD-1..5 resolved |
| ChangePlan(cr=CR-02-add-mode-manager).1 | done | 2026-11-19 | Supplied sketch/revisions retained unchanged; architecture adaptation explicitly confirmed |
| ChangePlan(cr=CR-02-add-mode-manager).2 | done | 2026-11-19 | Baseline 0e464b1190db52dfbdd722c009ce8b6847d809a8; untracked request provenance excluded; prior evidence historical |
| ChangePlan(cr=CR-02-add-mode-manager).3 | done | 2026-11-19 | Legacy/current mismatches identified; adaptation and all RD decisions confirmed; requirements developer-owned |
| ChangePlan(cr=CR-02-add-mode-manager).4 | done | 2026-11-19 | Model/contracts/code/carrier/CRC/monitor/schedule/both-board impact and explicit non-impact recorded |
| ChangePlan(cr=CR-02-add-mode-manager).5 | done | 2026-11-19 | Three gated waves proposed; no execution started |
| ChangePlan(cr=CR-02-add-mode-manager).6 | done | 2026-11-19 | Approved plan reflects resolved RD-1..5; original sketch/history preserved |
| ChangePlan(cr=CR-02-add-mode-manager).AP1 | done | 2026-11-19 | Approved by Developer (user); requirements edits and hardware acceptance remain developer-owned |
| ChangeExec(cr=CR-02-add-mode-manager) | done | 2026-12-07 | W1–W3 closed; developer accepted final ChangeExec report and recorded deferrals |
| CR-02 scoped LLR updates | done | 2026-11-19 | Developer authorized the five proposed edits to LLR-6/11/13/19/20; HLRs, IDs, dictionary and source archives unchanged; other RD-4 restrictions retained |
| ChangeExec(cr=CR-02-add-mode-manager).1 | done | 2026-11-19 | Approved/no open RD rows; source/model unchanged since plan baseline; authorized LLR and planning-record drift reconciled at 1c4be605c50885c78109d5cdd2c3a0e1aed5c074 |
| SysModeling(CR-02).1 | done | 2026-11-19 | Reuse sysml/ and vendored aadl-lib; no folder migration |
| SysModeling(CR-02).2 | done | 2026-11-19 | OperatingMode and bounded frame/offset/length carrier defined; requirements unchanged |
| SysModeling(CR-02).3 | done | 2026-11-19 | ModeManager native domain 7; single sampled Mode output fans out to Rx/Mavlink (developer requested); ErrorStatus feedback |
| SysModeling(CR-02).4 | done | 2026-11-19 | Feedback/fan-out and four carrier lanes connected; 1900 us model frame; runtime meta.py pending |
| SysModeling(CR-02).5 | done | 2026-11-19 | Installed full model reports Well-formed; sysmodeling-tipe.log recorded |
| SysModeling(CR-02).AP1 | done | 2026-11-19 | Developer: “I approve the model updates”; includes single Mode fan-out revision |
| CR-02 baseline support tests | done | 2026-11-19 | Ethernet core 8 pass; parser 0 tests; firewall_core test compile fails (pre-existing missing src_port), recorded for repair |
| SysModeling(CR-02) | done | 2026-11-19 | Full model tipe passed; architecture explicitly approved by developer |
| CompGUMBOSpec(component=RxFirewall).1 | done | 2026-11-19 | Four-lane frozen-mode, routing, bounds, initialize and output integration contracts |
| CompGUMBOSpec(component=RxFirewall).2 | done | 2026-11-19 | Full installed model Well-formed; reports/CR-02/rx-contracts-tipe.log |
| CompGUMBOSpec(component=RxFirewall).3 | done | 2026-11-19 | Catalog audit; generated oracle stale, demonstrations deferred to CompDev.3 |
| CompGUMBOSpec(component=RxFirewall).4 | done | 2026-11-19 | RX-1..5 addressed; no open catalog findings; shared Tx regression pending |
| CompGUMBOSpec(component=RxFirewall).AP1 | done | 2026-11-19 | Developer: “I approve RX firewall contract updates”; includes readability revision |
| CR-02 Rx specification readability | done | 2026-11-19 | Developer requested named IPv4/UDP getters, byte counts and predicates; direct substitution equivalence inspected; full model tipe passes; approved with Rx contract updates |
| CompGUMBOSpec(component=RxFirewall) | done | 2026-11-19 | Contracts tipe-clean, audited and developer-approved |
| CompGUMBOSpec(component=MavlinkFirewall).1 | done | 2026-11-19 | Mode gating, all-lane saturated count/status and first-trigger temporal monitor; protocol hooks require W2 refinement |
| CompGUMBOSpec(component=MavlinkFirewall).2 | done | 2026-11-19 | Installed full model Well-formed; mavlink-contracts-tipe.log |
| CompGUMBOSpec(component=MavlinkFirewall).3 | done | 2026-11-19 | Catalog audit; protocol/refinement and runtime evidence boundaries explicit |
| CompGUMBOSpec(component=MavlinkFirewall).4 | done | 2026-11-19 | MV-1..3 addressed; 336-case counter sanity check; generated tests deferred |
| CompGUMBOSpec(component=MavlinkFirewall).AP1 | done | 2026-11-19 | Developer: “I approve”; W2 hook definitions and runtime monitor validation still required |
| CompGUMBOSpec(component=MavlinkFirewall) | done | 2026-11-19 | Dispatch/state/monitor structure approved; protocol-hook refinement remains W2 obligation |
| CompGUMBOSpec(component=ModeManager).1 | done | 2026-11-19 | Normal initialization, exact retained Recovery latch and single Mode post-state publication |
| CompGUMBOSpec(component=ModeManager).2 | done | 2026-11-19 | Installed full model Well-formed; mode-manager-contracts-tipe.log |
| CompGUMBOSpec(component=ModeManager).3 | done | 2026-11-19 | Catalog audit and four-case state/input partition reviewed; no open findings |
| CompGUMBOSpec(component=ModeManager).4 | done | 2026-11-19 | No further revision required; generated publication/retention evidence pending |
| CompGUMBOSpec(component=ModeManager).AP1 | done | 2026-11-19 | Developer: “approve”; generated publication/retention evidence remains pending |
| CompGUMBOSpec(component=ModeManager) | done | 2026-11-19 | Tipe-clean, audited and developer-approved |
| CompGUMBOSpec(component=TxFirewall).1 | done | 2026-11-19 | Existing policy preserved; explicit output size bounds and empty initialization added |
| CompGUMBOSpec(component=TxFirewall).2 | done | 2026-11-19 | Full installed model Well-formed; tx-contracts-tipe.log |
| CompGUMBOSpec(component=TxFirewall).3 | done | 2026-11-19 | Four-lane/shared-bound catalog review; no open findings |
| CompGUMBOSpec(component=TxFirewall).4 | done | 2026-11-19 | Existing exact sizing and explicit bounds agree; executable regressions pending |
| CompGUMBOSpec(component=TxFirewall).AP1 | done | 2026-11-19 | Developer: “approve”; executable regressions remain pending |
| CompGUMBOSpec(component=TxFirewall) | done | 2026-11-19 | Contracts tipe-clean, reviewed and explicitly approved |
| SysGUMBOIntegrationCheck.1 | done | 2026-11-19 | Logika exit 0/no errors; expected handshakes N=0, vacuous by design; no connection VCs proved |
| SysGUMBOIntegrationCheck.2 | done | 2026-11-19 | No failed handshakes; N=0 conflicts with stronger CR W1 non-vacuous gate |
| SysGUMBOIntegrationCheck.3 | n/a | 2026-11-19 | No failing constraints to revise; no context assumptions added |
| SysGUMBOIntegrationCheck | done | 2026-11-19 | Vacuous by design (N=0); scratch clean; currently no machine-checked cross-component argument |
| CR-02 W1 integration gate amendment | done | 2026-11-19 | Developer: “approve”; add generated non-vacuous system-property proofs within W1; plan amendment recorded |
| SysGUMBOSysSpecCheck(CR-02).1 | done | 2026-11-19 | cr02 composition: six components, actual intended order and connected lane aliases |
| SysGUMBOSysSpecCheck(CR-02).2 | done | 2026-11-19 | Carrier bounds/preservation, Tx driver size, Recovery channel propagation; count loop carries |
| SysGUMBOSysSpecCheck(CR-02).3 | done | 2026-11-19 | Installed full model Well-formed; system-proof/installed-model-tipe.log |
| SysGUMBOSysSpecCheck(CR-02).4 | done | 2026-11-19 | Staged HAMR generation; verbatim sys_cr02_proof/data/GumboLib output and pinned proof harness preserved; runtime regeneration pending |
| SysGUMBOSysSpecCheck(CR-02).5 | done | 2026-11-19 | 45 verified, 0 errors using existing Docker Verus; all three premise-removal controls fail as expected |
| SysGUMBOSysSpecCheck(CR-02).6 | done | 2026-11-19 | Initial two loop-closure failures fixed by adding END count invariant in model; regenerated and verified |
| SysGUMBOSysSpecCheck(CR-02).AP1 | done | 2026-11-19 | Developer: “approve”; system-property claims and abstraction limits accepted |
| SysGUMBOSysSpecCheck(CR-02) | done | 2026-11-19 | Generated system VCs verified and property review approved |
| CodeGen(CR-02).1 | done | 2026-11-19 | Reuse Microkit/model-relative output; current dependency/toolchain pins preserved for new editable manager config |
| CodeGen(CR-02).2 | done | 2026-11-19 | In-place generation completed; reports/CR-02/runtime-codegen.log; pre-generation source backup and hash manifest captured |
| CodeGen(CR-02).3 | done | 2026-11-19 | Eight editable app/test bodies and custom meta tail preserved; generated manager-last schedule AST checked; carrier C ABI checked; adapters pending W1 |
| CodeGen(CR-02).4 | n/a | 2026-11-19 | Existing project regeneration, not first generation |
| CodeGen(CR-02) | done | 2026-11-19 | In-place output reviewed; no manual generated-source patches; runtime-codegen-review.md |
| CR-02 schedule correction | done | 2026-11-19 | Developer requested retaining generated manager-last order; 1900 us unchanged; no override; LLR-20 reconciliation developer-owned |
| SysGUMBOSysSpecCheck(CR-02)/manager-last | in-progress | 2026-11-19 | Revised schema and cyclic carries verify 45/0; three negative controls fail as intended; property re-review pending |
| SysGUMBOSysSpecCheck(CR-02)/manager-last.AP1 | done | 2026-11-19 | Developer: “approve”; corrected cyclic schema/results accepted |
| ChangeExec(CR-02)/CodeGen boundary | done | 2026-11-19 | Developer: “approve”; proceed with W1 carrier/VMM compile integration |
| ChangeExec(CR-02)/W1 carrier adaptation | done | 2026-11-19 | 10 Rust board builds and 31 C units per board pass; carrier/VMM adapted; explicit W2 hook scaffold retained |
| ChangeExec(cr=CR-02-add-mode-manager).W1 | done | 2026-11-19 | Model/contracts/proofs/generation/carrier integration and both-board compile gates complete; w1-review.md; functional W2 work pending |
| ChangeExec(cr=CR-02-add-mode-manager).AP1/W1 | done | 2026-11-30 | Developer: “Approve W1”; developer-owned LLR-20 wording remains pending |
| ChangeExec(cr=CR-02-add-mode-manager).W2 | done | 2026-11-30 | All component work and regressions complete; 71 tests, both-board verified component builds and system proof pass; w2-review.md |
| CR-02 core-owned UDP payload bounds | done | 2026-11-30 | Developer-requested follow-up: core 24 tests/41 verified; Rx/Tx both-board builds and Tx tests pass; existing W2 component/test gaps retained; core-payload-bounds.md |
| CompDev(component=RxFirewall).AP1 | done | 2026-11-30 | Developer approved W2 coverage gaps; 6 tests pass, application branches 56/60, generated GUMBOX branches 108/152; reports/CR-02/w2-rx-coverage.md |
| CompDev(component=RxFirewall).6 | done | 2026-11-30 | Docker AArch64 Verus: 42 verified, 0 errors |
| CompDev(component=RxFirewall).7 | done | 2026-11-30 | Initialization and carrier contracts discharged; frozen mode checked by enum pattern; six tests pass and branch totals retained |
| CompDev(component=RxFirewall).AP2 | done | 2026-11-30 | Developer approved Rx verification; reports/CR-02/w2-rx-coverage.md |
| CompDev(component=RxFirewall) | done | 2026-11-30 | Both audited sign-offs approved; six tests pass and Verus 42/0 |
| CompDev(component=MavlinkFirewall) | done | 2026-11-30 | Developer approved the W2 updates and reported verification |
| CompDev(component=MavlinkFirewall).AP1 | done | 2026-11-30 | Developer approved MavlinkFirewall updates; 14 component tests and 3 parser tests pass; app 57/62, GUMBOX 107/146 branches; reports/CR-02/w2-mavlink-coverage.md |
| CompDev(component=MavlinkFirewall).AP2 | done | 2026-11-30 | Developer approved MavlinkFirewall updates; 43 component, 231 parser and 45 regenerated system obligations verified |
| CompDev(component=ModeManager) | in-progress | 2026-11-30 | Normal initialization, latched Recovery, Mode publication and transition logging implemented |
| CompDev(component=ModeManager).AP1 | done | 2026-11-30 | Developer approved coverage; five tests pass; application 4/4 and generated GUMBOX 8/8 branches; reports/CR-02/w2-mode-manager-coverage.md |
| CompDev(component=ModeManager).6 | done | 2026-11-30 | Docker AArch64 Verus: 9 verified, 0 errors |
| CompDev(component=ModeManager).7 | done | 2026-11-30 | Verification passed on first run |
| CompDev(component=ModeManager).AP2 | done | 2026-11-30 | Developer approved ModeManager verification |
| CompDev(component=ModeManager) | done | 2026-11-30 | Coverage and verification approved; five tests and nine Verus obligations passed |
| CompDev(component=TxFirewall)/TestOnly | done | 2026-11-30 | 8 tests pass; application 26/26 and GUMBOX 87/126 branches; coverage gaps submitted in W2 review |
| CompDev(component=TxFirewall)/VerifyOnly | done | 2026-11-30 | 20 verified, 0 errors on each board feature set |
| CompDev(component=LowLevelEthernetDriver)/TestOnly | done | 2026-11-30 | 3 mocked QEMU component and 8 driver-core tests pass; all four TX lanes and six size cases |
| CompDev(component=LowLevelEthernetDriver)/VerifyOnly | done | 2026-11-30 | 18 verified, 0 errors on each board feature set at the existing hardware boundary |
| ChangeExec(cr=CR-02-add-mode-manager).AP1/W2 | done | 2026-11-30 | Developer approved W2 and documented coverage gaps; w2-review.md |
| ChangeExec(cr=CR-02-add-mode-manager).W3 | done | 2026-12-07 | Developer closed W3 with deployed Recovery/D2 and post-transition evidence deferred; w3-build-and-runtime.md |
| SysSchedDef(CR-02).1 | done | 2026-11-30 | Actual meta.py slots match SysML domains, budgets, 1900 us frame and system-proof schema; w3-schedule-review.md |
| SysSchedDef(CR-02) | done | 2026-11-30 | Draft workflow static exit criteria met; runtime timing remains a W3 gate |
| ChangeExec(CR-02)/SysSchedDef boundary | done | 2026-11-30 | Developer approved static schedule; image builds and runtime checks authorized |
| ChangeExec(CR-02)/W3 loader builds | done | 2026-11-30 | QEMU and ZCU102 verified loaders built; embedded schedule and monitor binaries checked; w3-build-and-runtime.md |
| ChangeExec(CR-02)/W3 QEMU smoke test | done | 2026-11-30 | Scheduler and guest boot; 1939 MAVLink v2 datagrams and one successful read-only request/ACK round trip; w3-build-and-runtime.md |
| ChangeExec(CR-02)/W3 deployed timing | waived | 2026-12-07 | Deferred by developer for W3 closeout; interleaved ZCU102 diagnostics lack dispatch correlation |
| ChangeExec(CR-02)/W3 ZCU102 acceptance | done | 2026-12-07 | Hardware evidence reviewed for boot, routing and five rejections; deployed timing and post-Recovery suppression evidence deferred |
| ChangeExec(cr=CR-02-add-mode-manager).AP1/W3 | done | 2026-12-07 | Developer: “We will defer this issue and close out W3” |
| CR-02 LLR-20 schedule reconciliation | done | 2026-12-07 | Developer updated LLR-20; dispatch order, slot budgets, and cycle match the approved schedule |
| ChangeExec(cr=CR-02-add-mode-manager).3 | done | 2026-12-07 | LLR-20 developer reconciliation checked; overview, model documentation and build guide updated |
| ChangeExec(cr=CR-02-add-mode-manager).4 | done | 2026-12-07 | 71 tests pass; Verus zero-error results for five components on both boards, shared crates and 45 system obligations; final-pass logs |
| ChangeExec(cr=CR-02-add-mode-manager).5 | done | 2026-12-07 | Consolidated change report written; reports/CR-02-add-mode-manager.md |
| ChangeExec(cr=CR-02-add-mode-manager).AP2 | done | 2026-12-07 | Developer: “accept”; final report approved with documented W3 deferral |
