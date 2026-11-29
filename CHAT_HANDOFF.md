# HMI Studio — curated engineering handoff

## DEV-01 acceptance — 2026-11-25
- Verified PR #21 merge, owner-configured synchronization credential, automatic PR #22 merge and successful no-change post-merge reconciliation. See docs/DEV_01_ACCEPTANCE.md for exact evidence. Formal acceptance recorded in canonical roadmap source; this acceptance PR still requires independent review and exact-head CI.
- Next: reconcile legacy PRs #20, #13 and #12 with current main and applicable claims; preserve scope and review each independently.

## DEV-01 review corrections — 2026-11-25
- PR #21 predecessor c08424c passed hosted Required CI and handoff. The corrected branch adds required scoped milestone changes and shared reservations, trusted GitHub reconciliation through reviewed PRs, explicit parent/related scopes and generated view consistency. No new application or installer work.
- Reconciliation reads verified GitHub observations; publication requires an approved repository-scoped ROADMAP_SYNC_TOKEN. Offline dashboard remains supported; public hosting not authorized. Shared reservation race handling is conservative; coordinate legacy PRs #12, #13 and #20 before integration.
- Next: independently inspect corrected head and exact-head CI, review synchronization permissions and activation. Do not claim a merge or acceptance before verified evidence.

## DEV-01 completion proposal — 2026-11-25
- Based on observed main `d1571fc5cd801a2b7d65b63dd3de7d25bf531817`. REUSE-02C.3 merged in [PR #19](https://github.com/kandyman991/HMIStudio/pull/19). Its exact source `9560d35eaae751a5352cb40c78015931f448a8f2` passed Desktop CI 45575498171, tag CI 45575498358 and handoff 45575498315. [PR #20](https://github.com/kandyman991/HMIStudio/pull/20) remains a separate draft in the observed snapshot. Preserve its handoff and roadmap changes when reconciling. PRs #12 and #13 remain separate.
- DEV-01 uses per-milestone structured records. Generate the detailed plan and offline dashboard with `node roadmap/generate.mjs`. Three original plans are preserved as exact migration inputs. The prior roadmap HTML was unavailable. See [roadmap/README.md](roadmap/README.md) and D-DEV-01.
- Next for DEV-01: verify exact-head hosted Required CI and handoff, resolve independent review findings and follow the existing merge policy. No desktop installer acceptance or public website deployment is needed. Issue #10 remains tracked under RUST-02/RUST-04.


## Current milestone: RUST-00/01 (2026-11-24)
- Repository: this public HMIStudio repository. Main observed at 196d40fdb61a45c19883cf914c2c0f44af0343d9.
- [PR #1](https://github.com/kandyman991/HMIStudio/pull/1) remains draft. Its prior observed source head b11912d600080e3c8176d15cd7e06a20ea244863 passed both hosted Windows MSI and Ubuntu DEB build/test/upload jobs in [Desktop CI run 45374916620](https://github.com/kandyman991/HMIStudio/actions/runs/45374916620).
- The first shell has a React workspace, typed Tauri IPC and Rust in-memory insertion/selection. It is not a complete editor. No PLC connectivity or runtime generation is implemented.
- Original HTML prototype was not recovered; the current shell is a reconstruction. Do not claim exact visual fidelity.
- This PR adds repository continuity rules and a read-only snapshot workflow. Prior CI does not prove the new head passed.
- Read-only handoff workflow passed on predecessor 80a6b74ed29b58aa1068f549289ed3bcc6c3f431 ([run 45376915780](https://github.com/kandyman991/HMIStudio/actions/runs/45376915780)).
- Dependency lockfiles generated using npm and Cargo; local npm ci, TypeScript/Vite build, icon generation, Cargo locked metadata and rustfmt check passed. Native preflight unavailable because host lacks GTK/WebKit development libraries; no host provisioning performed. Both registries verified public. Locked native test and packaging CI must run on final head.
- Remaining: review PR independently, obtain exact-head CI, compare prototype, install/launch/close on Windows and Linux. Do not mark RUST-00/01 accepted until gates are met.
- Parallel assignment: RUST-03A project model may proceed in its own independent crate. Its branch/PR/test state is not verified here. Inspect live GitHub before integration; do not overwrite concurrent work.
- No private source has been imported. No license selected. No production or physical-device acceptance claimed.

## Independent review observation — 2026-11-24
- Reviewed predecessor `0f2dddb810f617341d774534170fffc0e8e41a5d`: [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45377768471) and [handoff CI](https://github.com/kandyman991/HMIStudio/actions/runs/45377768467) succeeded. Both desktop jobs passed npm ci, frontend build, rustfmt, locked Rust tests, locked packaging, lockfile-diff check and artifact upload. Registry sources in both lockfiles are public; this is not a complete vulnerability or license audit.
- Review found inconsistent lockfile status in decision/policy records and a UI command overlap risk: the React busy flag alone is not a synchronous single-flight guard, and menu insertion could be offered before the initial snapshot. Corrected records, added an immediate single-flight guard and disabled menu insertion until snapshot availability. Native/local preflight not executed during review; require fresh CI and final-head review.
- No verified prototype comparison or approved deviation, nor Windows/Linux install/launch/close evidence. PR remains candidate and draft; no acceptance or merge claimed.

## Owner-directed acceptance change — 2026-11-24 (D-008)
- Supersedes the earlier manual merge gates above. PR #1 predecessor 3767484d2afd590273ee7347f4674f7e655d8289 passed [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45379956997) and [handoff CI](https://github.com/kandyman991/HMIStudio/actions/runs/45379957113).
- Manual Windows/Linux install/launch/close, command interaction and original prototype comparison or approved deviation are explicitly deferred to RUST-02 workspace acceptance. No manual test or visual fidelity result claimed. Do not block routine development or request owner installation before then.
- PR #2 RUST-03A is open at observed head ca60316e163eb0441e7d2eb9ccb3be2900d0dcfd; verify its own CI and review. Do not overwrite concurrent work.

## Integration observation — 2026-11-24
- PR #1 merged as 7a07d7e74cc156ed76238e89068ff320b84a5978; reviewed source 1ec641d6b668e2343eb1ad187eb161c86b191d82 passed desktop CI 45395978746 and handoff CI 45395978594. Dependency concerns and third-party distribution obligations tracked in #4. RUST-01 manual acceptance remains deferred to RUST-02.
- PR #2 predecessor ca60316e163eb0441e7d2eb9ccb3be2900d0dcfd passed project model CI 45385961404. Reconciled with main without conflicts; corrected portable paths and action read permissions, 76 local tests passed, crate advisory scan clean. See docs/PROJECT_MODEL_VALIDATION.md. Final corrected-head CI still required.
- PR #3 observed head 33db7fcdf51a5e43a4da703af75e5f3e3919f76d is stacked on ca60316; preserve its ancestry and integrate updated main before review.
## RUST-03B integration review — 2026-11-24
- PR #2 merged as 0ccf044d2a65cc86400e053647e95520fcfe98c1; source 36943f5 passed project model CI 45405558411, desktop CI 45405558172, handoff 45405558243. 76 local model tests passed.
- PR #3 predecessor 33db7fcdf51a5e43a4da703af75e5f3e3919f76d passed engineering core CI 45399624280 and project model CI 45399623931. Reconciled with main without conflicts. Persistence and ID retirement findings corrected; 58 core tests passed locally, no lockfile advisory findings. See docs/ENGINEERING_CORE_VALIDATION.md. Corrected-head hosted CI pending.
- No Tauri integration, production functionality, real power-loss or Kotlin parity acceptance yet. Issue #4 remains. Manual desktop acceptance at RUST-02.
## RUST-02A start — 2026-11-24
- PR #3 merged as 101c8f311a5fb8110ccfe127c0f4edde39c100f0. Corrected source 897693263da6e1d3f5644944fe3bc566288a5cdf passed core CI 45408061199, desktop CI 45408060862, handoff CI 45408061233. Both platform jobs in both matrices succeeded.
- Branch feat/rust-02a-session-workspace starts from that main. Replaces demo Engine with restricted ProjectSession bridge; tabs, layer selection, basic edits, undo/redo, diagnostics, panel visibility. Local frontend build and three isolated host tests passed. Native CI pending. No disk operations exposed. See docs/WORKSPACE_IMPLEMENTATION.md.
- Retain issue #4 and D-008 manual acceptance. No private source migration.
## RUST-02A independent review — 2026-11-24
- Reviewed PR #5 predecessor 9874868f1570bf7b7597d6869842ff6e68b38ef2 against main 101c8f311a5fb8110ccfe127c0f4edde39c100f0 (zero commits behind). Source review found inspector blur-triggered IPC could silently swallow the next toolbar action, rejected values could remain displayed, and selection could change during a pending operation.
- Corrective commit c258c10953f63df31ee573e0b153d73f2813a860 uses explicit Apply/Enter and Escape reset for inspector fields, guards command overlap and navigation, and clears stale selection on screen creation. No new dependencies. Static source inspection only; frontend build and native tests have not yet run on corrected source. Original desktop CI 45410119932 was in progress at review; handoff CI 45410119886 passed on the predecessor only.
- Review of Cargo lock delta found three added registry packages already used by the model; issue #4 residual advisories remain. No fresh independent advisory scan performed. No disk access or new native integration authorized. Explicit manual RUST-02 acceptance remains deferred under D-008.
## RUST-02A merge and RUST-02B candidate — 2026-11-24
- PR #5 merged as d17f299c4173f55e67bb30f0c9492f6c72039bf7 after independent source review and exact-head ee7995608a9a254ce32a8bb634f288c5569b0cfa Desktop CI 45410721032 and handoff CI 45410721077. Both desktop jobs passed locked tests, build, installer and lockfile checks. Manual acceptance remains deferred under D-008. Issue #4 remains open; no fresh independent advisory scan claimed.
- RUST-02B branch feat/rust-02b-workspace starts from that merged main. Adds bounded side dock swapping, pointer/keyboard resizing, three predefined layouts, versioned preferences with v1 migration, session-only screen tab lifecycle, and a shared command registry. Adds five state regression tests to npm build. No new dependencies or native permissions. No local test or visual acceptance claimed by this implementation session.
- Docking is limited to left/right swapping and a bottom diagnostics dock; arbitrary floating/nested docking and user-named presets are not implemented. Tab state deliberately does not persist across restarts of the in-memory project. RUST-02C still owns native persistence.
## RUST-02B merge and RUST-02C candidate — 2026-11-24
- PR #6 merged as 264ace7e47d3c16c21c8415875fb64db1bf7c1d0. Source 77d020fcf1876ff94a4d06315509f8c59df89d2a was independently reviewed against d17f299c (zero behind); Desktop CI 45413654836 and handoff CI 45413654872 passed. No blocking findings, new dependencies or permissions. Manual keyboard/dock checks deferred to RUST-02.
- RUST-02C branch feat/rust-02c-native-persistence starts from that merge. Native project dialogs, OS advisory locks, guarded storage, 30-second Rust autosave, explicit recovery and close/save/discard flow. See docs/NATIVE_PERSISTENCE.md for decisions, local evidence and limitations.
- Local official Node 22 frontend build and 5 isolated Rust storage-host tests passed; native Tauri compilation unavailable locally (missing WebKitGTK development libraries). No local installation or visual acceptance. Exact-head hosted desktop CI and independent review required. Issue #4 remains.
## RUST-02C independent review — 2026-11-24
- PR #8 predecessor de884bbf087b2d87b0b26df83361e0a2eb83b128 is zero commits behind main 264ace7e. Desktop CI 45416711659 and handoff CI 45416711993 passed; Windows MSI and Ubuntu DEB jobs completed locked builds/tests and installer upload.
- Review found stale recovery after undo to the saved state. Corrected session-owned autosave cleanup and redo bookkeeping; added host regression test. Static inspection only; no local compilation or test execution on the correction. No new dependencies or permissions in correction; predecessor reports targeted advisory and license checks on four new registry packages, not a full audit. Issue #4 remains.
## RUST-02C merged; partial desktop evidence — 2026-11-24
- PR #8 merged at 4ca18a5973e0b624d06318c4767812989802c29b; exact source 620c09cc347c859b9e9ad8431890fdcfcf55872c passed Desktop CI 45418769428, engineering core CI 45418769365 and handoff CI 45418769375. Native logs show 9 Windows / 10 Linux tests passed, including the new regression.
- Linux CI DEB extracted into isolated temporary storage; app launched with isolated XDG directories and X11, mapped a window and exited normally after WM_DELETE_WINDOW. No package-manager install, interactive/visual acceptance or native Wayland test. Windows desktop unavailable. Acceptance issue #10 tracks the outstanding D-008 gates.
- RUST-04A preparatory draft from the merged source: nested row/column insertion and sibling order, typed engine transactions, pure selection-rule tests. No new dependencies, schema changes or native permissions. No local build/test claim. Existing #7/#9 are independent.
## RUST-04A merged / RUST-04B candidate — 2026-11-24
- PR #11 merged at 58d83ca540463d9507c1cd76555d0bac5bb6378b. Reviewed source 6030fa387a3fee3bd2b13ae8779ff2c690db0db5; desktop CI 45421552926 and handoff 45421552619 passed, 7 frontend tests on both platforms, 9 Windows / 10 Linux native tests. No blocking findings.
- Issue #10 records owner Windows checklist 9/9, Linux CI and isolated launch/close, waiver of duplicate Linux manual tests. Owner explicitly authorized #11 merge while rejecting current visual direction. Visual acceptance carried into RUST-04; original HTML was unavailable at that historical observation, since recovered in PR #13. D-008 follow-up records scope.
- RUST-04B branch feat/rust-04b-layout-rendering adds base flow CSS mapping, size/arrangement editing via Rust commands, grouped toolbars/library/ruler/inspector and pure tests. No new dependencies, native permissions or schema changes. Unsupported layout/live/responsive features explicitly marked; no visual parity or local test claim.
## Next exact action
Verify fresh exact-head hosted CI and final review of corrected RUST-04B, then engineering merge when authorized. Continue RUST-04B.1 visual alignment before RUST-04C pointer manipulation; retain #10/RUST-04 visual acceptance.

## Maintenance
Append or supersede entries when milestone state changes. Include date, source SHA, PR/CI/test links, failures and next action. Do not paste private chat or secrets. Live GitHub evidence overrides stale observations; owner-approved documented decisions govern intent.

## CI-02 candidate — 2026-11-24
- Started from verified main `58d83ca540463d9507c1cd76555d0bac5bb6378b`. Owner requested change-aware CI ahead of REUSE-02A; existing PRs #7/#9/#12/#13 left intact. PR #9 exact head `34ae0c6e73b54ac30b11e3b6f72f4306922ea9af` desktop run 45438220109 and handoff 45438220116 now passed; remaining independent audit scope is not waived.
- CI-02 introduces routing tests, stable Required CI, conditional hosted jobs, manual installer dispatch, three-day artifact retention and pinned Rust cache. CI workflow changes deliberately force full validation on this PR. No local native or workflow execution claimed. Branch protection API returned 403; verify required contexts before transition. Existing #7 tag-engine audit must be preserved when reconciled. Next: independently review and verify CI-02 exact-head CI and branch-protection transition, then merge before REUSE-02A. No private source transferred.

## REUSE-01 audit review observation — 2026-11-24
- PR #9 predecessor `268a12dcc8ac9476616abc25f6b3566a2709b678` passed Desktop CI 45432107611 and handoff CI 45432107921; new reconciled head requires fresh CI. Main observed `58d83ca540463d9507c1cd76555d0bac5bb6378b` (#8 and #11 merged). See docs/reuse/AUDIT_SUMMARY.md for owner decisions and partial independent source verification, findings and limitations.
- No private code transferred; no runtime or PLC acceptance. REUSE-01 remains candidate until final review and CI. Next: finish review and merge PR #9 after exact-head CI, then REUSE-02A source/provenance/advisory/sensitive-content preflight in a separate branch. Do not import before clearance or integrate a bridge before applicable decisions and PR #7 integration.

## CI-02 merge and REUSE-01 reconciliation — 2026-11-24
- CI-02 PR #14 independently reviewed at `de86b95bdea35f08e89963ec92cfefe002976a47`; Desktop CI 45440535709 (including Required CI and both installers) and handoff 45440535863 passed; merged as `39eba35a90fdfa27bc613a14b15b9e0bb461c639`. Read-only GitHub API verification found no enforced branch protection or active branch rules on main. Manual dispatch not exercised independently.
- PR #9 predecessor `34ae0c6e73b54ac30b11e3b6f72f4306922ea9af` passed Desktop CI 45438220109 and handoff 45438220116. Reconciled four shared record conflicts retaining both tracks; new exact-head Required CI and handoff pending. Verify documentation-only routing without installer artifacts. Audit is a planning baseline, not transfer clearance. REUSE-02A remains separate after merge; no source transferred.

## REUSE-01 merged; REUSE-02A started — 2026-11-24
- PR #9 exact head `6d346ce` passed Required CI 45445225707 and handoff 45445226131; all non-applicable jobs skipped and zero installer artifacts. Merged as `238fd18a4006ced60b5459a37ff18ac1471a6e2c`. CI-02 documentation-only demonstration complete; independent manual dispatch remains pending.
- REUSE-02A evidence-only branch: pinned source and lockfile verified, limited sensitive-content scans identified one fixture endpoint requiring disposition. See docs/reuse/REUSE_02A_PREFLIGHT.md for evidence and remaining rights, advisory, notice and isolated contract validation gates. No private source transferred. Next: finish preflight checks and independent review; no import until cleared. PR #7 remains a bridge dependency.

## REUSE-02A technical validation follow-up — 2026-11-24
- PR #15 predecessor `d26373a120c3ec6b77500f6022c4bb42581fcfa7` passed Desktop Required CI 45445542303 and handoff 45445542430; non-applicable jobs skipped. Pinned private engine `92a612d104693800d7119ee4dc0114636b19002f`: isolated offline locked suite 37/37 passed; sanitized candidate contract 4/4 passed; Gitleaks original/candidate zero findings; fresh RustSec audit 2 vulnerabilities/12 warnings; 222/222 archive checksums and license census verified. No private source transferred.
- Controlled 27-file candidate allowlist and import steps: docs/reuse/REUSE_02A_IMPORT_PLAN.md; evidence and limitations: docs/reuse/REUSE_02A_PREFLIGHT.md. Transfer still blocked by substantive per-file rights/disclosure attestation and final dependency notice/license review; private Kotlin fixture parity pending. No production, device, release or bridge acceptance. PR #7 remains open; process/numeric safety and applicable owner decisions retained. Next: complete remaining clearance and review exact new #15 head/CI before separate import-only PR.

## REUSE-02A notice and fixture follow-up — 2026-11-24
- PR #15 predecessor `a8c7f9fedf8421621571a7106dfc3fd31d37ac0d` passed Required CI 45447543946 and snapshot 45447543876; unrelated jobs skipped. Private HMI Forge #57 `c8c7ef9b11729d0f603e9459946a596d1b10f2a1` contains matching sanitized fixture; Kotlin contract 3/3 and preflight routing passed locally; exact-head private CI and merge pending.
- Exact dependency license selections and source provenance assessment recorded in docs/reuse/REUSE_02A_NOTICE_REVIEW.md. Source-only scope is distinct from binary notice/release gates. Owner rights attestation for exact 27-file allowlist remains required; no source pushed to public repo. Next: record attestation, finish #57 and #15 CI/review, then separate import-only PR; retain PR #7 and safety gates for bridge.

## REUSE-02A owner rights attestation — 2026-11-24
- Owner confirmed the exact 27-file allowlist rights and no unauthorized proprietary/customer material; see D-009 follow-up and REUSE_02A_NOTICE_REVIEW.md. No production/release clearance.
- #15 predecessor `a82bc361f56087187264836dc961f8ec26a01c94` passed Required CI 45449132831 and snapshot 45449133015; new documentation head needs exact-head checks. Private #57 at `c8c7ef9b11729d0f603e9459946a596d1b10f2a1` still awaiting CI. Next: review/merge #57 and #15 after respective gates, then separate source-only import PR; no source transfer yet.

## REUSE-02B source import — 2026-11-24
- HMI Forge #57 merged `03a5887d1d763c936e5377741ee472680b700085` after exact-head Linux CI, Android API 26/34 and Android ARM passed. HMIStudio #15 merged `5173d9a60ffb87b52edde1719043bfcbff4d3be5` after Required CI and snapshot; owner authorization and both exact-head reviews recorded. Private main fixture checksums reverified.
- Branch feat/reuse-02b-engine-import: only 27 approved payload files plus PROVENANCE.md, CI validation wiring and engineering documentation. Final destination hash/mode checks, disclosure scan, fmt, shell syntax and 222-package license inventory pass. Classifier 9/9 passed. Repeat pinned audit exit 1 with 2 vulnerabilities/12 warnings; hosted audit is enforced without ignores. No engine binary artifact, sidecar, Tauri/UI wiring, runtime publishing or physical PLC use.
- Next exact action: verify import PR head, hosted Windows/Linux test-server suite and all applicable exact-head gates, address security advisories in separately reviewed changes as needed, independent review before merge; no bridge until PR #7 and supervision/numeric requirements are resolved. No manual installer acceptance for this scope. CI workflow changes trigger existing full fallback including unrelated installer checks; no engine is bundled.

## REUSE-02B dependency remediation — 2026-11-24
- PR #16 initial head `e14451343ed5bfe020d75ffde97fd557f872230b`: Desktop CI 45455020647 Windows/Linux functional tests and all other selected jobs passed except Linux engine audit and aggregate Required CI. Handoff 45455020664 passed. No merge.
- Remediation batch: exact official public async-opcua Git revision `ca18bb73bac4ff2627943c760c97123062988468` (verified GitHub commit, tree `3b8b55a602b7c2818965625bacee645dc9c0fdc9`) with rsa 0.10.0, url 2.5.9, YAML and postcard dependency corrections. Local pinned RustSec DB audit exit 0, zero vulnerabilities; one chrono maintenance warning remains (no ignore). Source-only registry/Git inventory 211+9 and 37 new/changed registry license notices verified; strengthened exact source/checksum/license gate and 15 Python tests pass. Isolated locked test-server suite 37/37 passed, including encrypted OPC UA. Original 25 non-Cargo payload files unchanged, protocol/Kotlin unchanged.
- See crates/hmi-engine/PROVENANCE.md, new dependency inventory and D-009 follow-up. This is a reviewed candidate using an unreleased upstream revision, not a new general Git-dependency policy. Return to compatible registry release when available. Next: verify new exact-head CI including audit, review the pinned upstream and dependency/notice changes, merge only after gates. No release, hardware, bridge or runtime publishing acceptance; retain PR #7 and process/numeric requirements for bridge.

- Isolated fmt, Clippy and rustdoc passed; exact final lockfile repeat audit exit 0, zero vulnerabilities, one chrono maintenance warning.

## RUST-06A review and reconciliation — 2026-11-24
- REUSE-02B PR #16 merged at `78f3a64c06d00afcc392edccad9da9fd757d0392` preserving import and remediation commits; exact-head Desktop CI 45458106267 and handoff 45458106080 passed, review 6044916091. Chrono maintenance warning and pinned unreleased OPC UA dependency remain documented release limitations.
- PR #7 reconciled from `de9e207a43b9c8ab322b1d3db33fd0832febe596` with that main, clean ordinary merge. Independent review fixes exact range/map integer comparison, safe linear transform limits, bounded operator input, shutdown/cancel admission and result handling, default allocation limit and extreme duration cancellation. See docs/TAG_ENGINE_VALIDATION.md; 50 local Rust tests, fmt/Clippy/rustdoc, 15 CI regressions passed; strict local RustSec audit zero vulnerabilities/warnings, 20 archive checksums/licenses verified. Dedicated CI exact-head checkout and cache align with CI-02; strict independent audit retained. No changed tag lockfile, UI, model, physical drivers or engine bridge.
- Next exact action: verify reconciled PR #7 exact head, fresh Required CI, handoff and dedicated audit/checks, independent final review and merge. No manual installer acceptance. REUSE-02C bridge preflight thereafter: bounded/coalesced subscriptions/resync, process supervision, framing, exact numeric limits or safe refusal, no stale command replay; preserve simulator and production boundary.

## REUSE-02C.1 bridge supervision — PR #17 candidate — 2026-11-24
- Branch `feat/reuse-02c1-bridge-supervision` at base `5fa32afa14d2b5d765e6563bef9a840c4adf2b2a` (main after PR #7). Original candidate pushed at a7277f4e9f1ffb05a2c8e1824e481eec1269c47b; author results below are historical. Earlier uncommitted bounded-transport, event-sink, framing, supervisor and O-5 changes are preserved.
- Added:
  - bounded S7 command queue (8) with not-transmitted overflow and a coalesced demand wake;
  - stop by flag rather than queue, with a bounded join;
  - transmit-time refusal of stopping, withdrawn and pre-connection writes;
  - engine supervision of in-flight `write`/`browse` against client disconnect, closed output, event failure and `shutdown`, with ordered deferral (max 32);
  - `OUTCOME_UNKNOWN:` / `NOT_TRANSMITTED:` driver outcomes;
  - immediate release of pulses whose start outcome is unknown;
  - no replay or re-arming.
  
  Protocol 3 and Kotlin are unchanged. A test-only driver factory and a simulated PLC transport were also added. Details are in docs/reuse/REUSE_02C1_BRIDGE_SUPERVISION.md.
- Local Linux results (rustc 1.100.0, `--locked`):
  - fmt clean, and strict Clippy (`-D warnings`) clean for hmi-engine (default and test-server) and tag-engine;
  - hmi-engine 53/53 with test-server, 35/35 with default features; tag-engine 61/61;
  - 13 new deterministic tests; 7 of 8 re-introduced defects caught.
  
  The intermittent tag-engine `bridge_supervisor` failure (an `ETXTBSY` fixture race) was fixed: 0 failures in 200 parallel runs, against 41 in 100 before. Simulated drivers only.
- Open findings F-1 to F-9: arming across reconnection, unconfirmed release after an unknown start, release bounds of non-S7 drivers, no explicit protocol-3 uncertain code, bridge still not wired. Next: verify corrected-head hosted CI and complete independent review; owner decisions on F-1 and F-2 before any physical write; then bounded subscription delivery, resync and request correlation.

- Independent corrective review: found starvation of due pulses under deferred/ready traffic; added explicit dispatch-boundary deadline priority, fair ordinary-work selection preserving request FIFO, and a simulated deferred-browse regression. Corrected-head CI and final review required. No real PLC or installer acceptance. REUSE-02C.2 follows merge.

- Independent corrective Linux preflight: 54 engine test-server, 36 default and 61 tag-engine tests passed, engine strict test-server Clippy and fmt passed; original-scheduler mutation failed the added regression as expected. No lockfile change. Hosted gate still required.

## REUSE-02C.1 merged; REUSE-02C.2 dispatch foundation candidate — 2026-11-25
- PR #17 merged at `dbdeeb2ea74555ba879380168e17c923a1c41da2`; exact source `8e900bc7c1883c0ad9fac3103e21cbb322915b97`, Required CI 45489970600 (Windows/Linux engine tests, Linux notice and advisory gate), dedicated tag CI/audit 45489971060 and handoff 45489970760 passed. Installer builds skipped. Independent review verdict recorded as GitHub review 6053509356 (comment; formal self-approval refused by GitHub). No hardware acceptance.
- Branch feat/reuse-02c2-bridge-dispatch starts from that verified merge. Typed protocol-3 messages, single-flight request correlation, absolute reply deadline, bounded event mailbox, sticky failure and explicit resync-required invalidation, read-only browse fixture operation. No dependencies changed; 70 local locked tag-engine tests, strict Clippy, rustdoc and fmt passed. See docs/reuse/REUSE_02C2_BRIDGE_DISPATCH.md.
- Next exact action: verify new PR exact-head CI and independent review, then implement coalesced bounded tag subscriptions, generation-scoped cache invalidation and authoritative resynchronization baseline in isolated simulation. No configure/start/writes or Studio wiring exposed; no complete resynchronization or milestone acceptance claimed.

## REUSE-02C.2 PR #18 completion candidate — 2026-11-25
- Predecessor d2b9b96 passed Desktop CI 45569339342, tag CI 45569339255 and handoff 45569339262. Main remained dbdeeb2; no concurrent branch changes observed.
- Replaced unbounded tag subscriptions with bounded latest-state mailboxes (64 subscribers, 256 events and 4 MiB serialized payload per mailbox), ordered coalescing barriers, explicit baseline generation marker, overflow/resubscribe and discard on unsubscribe. Isolated read-only loopback bridge requires complete good/type-correct values for each expected point before publishing; generation-aware refresh and fresh process recovery reject stale data. Maximum four synthetic scalar points for this slice; no physical endpoints, write or arming controls.
- Local locked/offline Linux: 80 ordinary tag-engine tests plus 1 explicitly invoked real freshly built engine-child test passed; strict Clippy, rustdoc and fmt passed. No dependency or protocol changes. Added cross-platform real-child check to dedicated hosted CI; exact-head CI pending. See docs/reuse/REUSE_02C2_BRIDGE_DISPATCH.md.
- Next exact action: verify corrected exact-head hosted CI and dependency gates, independently review PR #18 and fix findings before merge; preserve isolated scope and subsequent general EngineDriver/numeric/termination/UI work. No hardware or production acceptance.

- Independent corrective review on PR #18 predecessor e12569e: reproduced false initial publication from pre-acknowledgement loopback events; reject events queued before configure/start acknowledgements and invalidate. Added deterministic fixture covering both phases; original implementation failed regression, corrected passed. Isolated locked/offline Linux: 81 ordinary tag-engine tests, strict Clippy, fmt, diff and lockfile checks passed. Corrected exact-head hosted CI, final independent review and merge pending; real-child test required on hosted Windows/Linux.

## REUSE-02C.2 merged; REUSE-02C.3 isolated EngineDriver candidate — 2026-11-25
- PR #18 merged at 9dc343b052f456ad507dfc69e2a82fb28345f108; exact reviewed head 8d81c149dffdd5c0112356de9a76dbc9f4c03e95, review 6053747116, Desktop Required CI 45571815356, dedicated Windows/Linux real child and audit 45571815369, handoff 45571815372 passed. Installer jobs ran due workflow change; no manual or hardware acceptance.
- Branch feat/reuse-02c3-engine-driver from verified merge: explicitly registered isolated read-only EngineDriverFactory, exact checked scalar protocol-3 conversions, cancellable startup, generation-aware reads, child-loss bad quality and fresh baseline recovery. No dependency/schema/wire changes or write/physical/UI functionality. See docs/reuse/REUSE_02C3_ENGINE_DRIVER.md.
- Linux locked/offline: 85 ordinary tag-engine tests, strict Clippy, rustdoc, fmt, lockfile/diff checks passed. Two explicit real-child smoke tests passed with an existing previously built engine binary; exact-source fresh binary tests required on hosted Windows/Linux. Next exact action: independent review and exact-head CI before merge; preserve simulation scope and follow up with general mapping/quality/write termination.

- Independent static review of PR #19 predecessor 8a78179c5f7b3a702ecf68c979168e2c3bf47e69: found that a post-baseline wire-valid but out-of-range scalar was returned as an item TypeMismatch without invalidating the generation. Corrected to validate the complete decoded snapshot before returning any read results and disconnect on failure, returning ConnectionLost. Added a deterministic synthetic child regression (negative Long for UInt32, bad quality/fault, fresh changed baseline). New regression and corrected source require hosted validation; no local execution claimed by reviewer. No physical endpoints, writes, dependencies or protocol changes. Next: verify exact corrected head Required CI, tag CI (including fresh children on Windows/Linux and audit), handoff and complete independent review before guarded merge.

## REUSE-02C.4A write lifecycle — draft candidate — 2026-11-25
- Branch `feat/reuse-02c4a-write-lifecycle` starts from verified main `9dc343b052f456ad507dfc69e2a82fb28345f108` (PR #18 merge). PR #19 then merged as `d1571fc5cd801a2b7d65b63dd3de7d25bf531817`; reconciled by ordinary merge (shared-record conflicts only, both entries kept). Open PRs observed: #19 REUSE-02C.3 (`8a78179`, draft, under independent review, branch untouched), #12, #13. Only `crates/hmi-engine/` and docs changed; `crates/tag-engine/` EngineDriver untouched. Protocol 3, Kotlin message set, dependencies and `Cargo.lock` unchanged.
- Added:
  - engine-side `Limits`, with every driver wait bounded: write/pulse start/browse 10 s, each release 5 s, each driver stop 5 s;
  - write and pulse-start timeouts reported as `DRIVER_ERROR`/`OUTCOME_UNKNOWN:`, with a timed-out pulse start released at once;
  - connection loss releases that source's pulses and disarms, and reconnection never re-arms (D-02C4A-1, resolves F-1);
  - failed or timed-out releases reported and marked unconfirmed, then blocked with `BUSY` until an explicit re-arm, never rewritten automatically (D-02C4A-2, mitigates F-2);
  - bounded termination with hung drivers (resolves F-3 for the engine).
  
  Details are in docs/reuse/REUSE_02C4A_WRITE_LIFECYCLE.md.
- Local Linux results (rustc 1.97.0, `--locked`):
  - fmt clean; strict Clippy (default and test-server) and rustdoc `-D warnings` clean;
  - hmi-engine 67/67 with test-server, 49/49 with default features;
  - 13 new deterministic simulated tests, repeated 10× green; 8/8 re-introduced defects caught;
  - `cargo audit`: 0 vulnerabilities, one known chrono warning.
  
  Simulated and synthetic drivers only. No hosted CI claimed.
- After the #19 merge, on the merged tree: hmi-engine 67/67; tag-engine 86 passed (2 ignored by design); both real-child tests passed against an engine freshly built from this branch; lockfiles unchanged.
- Open: owner confirmation of D-02C4A-1/2; whether to add a protocol-4 explicit outcome code or "release now" request; PLC-side command watchdog before physical use; Kotlin not exercised against the new disarm/BUSY behaviour; F-4/F-6/F-7 unchanged. Next: verify exact-head Required CI and handoff, independent review (reconcile with #19 if it merges first), then REUSE-02C.4B write-capable EngineDriver integration in isolated simulation.

## REUSE-02C.4A owner decisions applied — 2026-11-25
- Owner decisions:
  - D-02C4A-1 accepted: global disarm on connection loss under protocol 3; healthy-source monitoring kept; no automatic re-arming or stale replay; per-connection arming is a protocol-4 requirement.
  - D-02C4A-2 accepted with modifications: bounded release attempts and explicit uncertain outcomes; only the affected momentary command is blocked. Ordinary re-arming must not clear it, because authorization and command recovery are separate. Protocol 3 has no recovery operation, so the block is retained for the engine session. An explicit outcome-unknown status and command-specific recovery are protocol-4 requirements. PLC-side watchdogs are still required for physical momentary commands.
  
  Both are recorded in docs/ENGINEERING_DECISIONS.md.
- Correction on PR #20, from the first candidate `26910c1`, whose CI does not carry over:
  - `armWrites` no longer clears unconfirmed commands; nothing in protocol 3 clears them;
  - the refusal message is now `COMMAND_UNCONFIRMED:`.
  
  Tests now cover two sources (one healthy), a second momentary command, re-arm/disarm/stop/start/configure/reconnection not clearing the block, and only the affected command being blocked. The superseded clear-on-arm rule is caught by a regression test.
- Local Linux results (rustc 1.97.0, `--locked`):
  - hmi-engine 71/71 with test-server, 53/53 with default features; `write_lifecycle` 17 tests, repeated 10× green; 11/11 re-introduced defects caught;
  - fmt, strict Clippy and rustdoc clean; `cargo audit` 0 vulnerabilities (chrono warning);
  - tag-engine 86 passed (2 ignored) plus 2 real-child tests against the branch engine;
  - tag-engine and lockfiles unchanged.
- Open: the block is per engine session (L-4, must be addressed before REUSE-02C.4B exposes writes); Kotlin not exercised. Next: corrected-head hosted CI and independent review before merge; REUSE-02C.4B only on separate authorization.

## REUSE-02C.4A independent review and reconciliation — 2026-11-25
- Verified PR #20 predecessor 7b0166c: all 17 hosted checks passed; main advanced to a4babf7 (DEV-01 acceptance). Reconciled generated dashboard conflict through canonical milestone inputs, preserving accepted DEV-01.
- Integration remains blocked by static findings: ambiguous OPC UA pulse-start failures can skip release, queued requests can overtake connection loss, and startup/demand waits are not engine-bounded. See docs/reuse/REUSE_02C4A_WRITE_LIFECYCLE.md §9 and canonical milestone blockers. Correct with scoped reservation and simulation regressions; require fresh exact-head CI and independent review. No physical connectivity or write-capable EngineDriver exposure.

## REUSE-02C.4A review corrections — 2026-11-25
- Scope extension: retained the REUSE-02C.4A reservation and atomically added only crates/hmi-engine/src/driver/opcua.rs. Corrected the three §9 findings (OPC UA ambiguous response markers and compensation, bounded event drain and invalidation of stale queued control requests, cancellable start/demand and bounded failed-start cleanup). No protocol/dependency/tag-engine changes.
- Local Linux isolated locked test-server engine suite: 77 passed, including 22 write lifecycle and 7 session safety; formatting passed. See docs/reuse/REUSE_02C4A_WRITE_LIFECYCLE.md §10. Fresh hosted Required CI, Tag engine CI, handoff and final exact-head review before guarded merge. L-4 remains a blocker before write-capable EngineDriver integration. No physical PLC or production acceptance.

## PR #13 visual reference reconciliation — 2026-11-25
- Reviewed original reference at de777d7368fa2ffe6c95c3f27c49a89802989c8d against main 9c09e363d5df08114202a42ec0c9aa8bca664b80. Verified 116579 bytes, documented SHA-256 and Git blob hash; no application code or dependencies changed. Previous Desktop CI 45431128554 and handoff 45431128532 passed on predecessor only.
- RUST-04 scope reserved for docs/original-visual-reference; canonical milestone and generated views updated. PR #12 remains separate. Visual fidelity and issue #10 acceptance are not claimed. Re-review exact-head hosted checks before merge; do not release the reservation until merge or abandonment.

## RUST-04B independent review corrections — 2026-11-25
- PR #12 predecessor 1dd36b5 reconciled with main 0a74f65 (PR #13 original HTML reference merged). Scope reserved as RUST-04B under RUST-04. Corrected visual baseline, fit/zoom, hidden interaction and preview limits; no Rust/IPC/dependency changes.
- Local 13 frontend tests, TypeScript, Vite and isolated Chromium fixture passed; details in docs/LAYOUT_DESIGNER.md. Original reference hash verified. No native visual acceptance, runtime parity or PLC operation claimed.
- Fresh exact-head hosted Required CI and handoff required; previous passing runs do not carry over. Keep reservation until merge or explicit abandonment. RUST-04B.1 then RUST-04C planned in canonical roadmap.

## RUST-04B.1 workspace alignment candidate — 2026-11-25
- Verified main 9f20def9 (PR #12 merged; exact-head Desktop CI 45624121728 and handoff 45624121871 successful). PR #24 is conflicting with failed Required CI; leave separate. RUST-04B.1 scoped reservation recorded; canonical RUST-04B predecessor reconciled.
- Reference menu hierarchy, dock/catalog/inspector chrome, command search, grid and minimum-height layout refined; no Rust/IPC/model/dependency changes. 14 frontend and 9 roadmap tests passed, TypeScript/Vite and isolated Chromium screenshot/interaction checks passed. See docs/LAYOUT_DESIGNER.md for metrics and limitations.
- Actual native screenshot comparison still required (no local WebKitGTK development prerequisites or Xvfb); do not mark completion or owner acceptance. Submit draft, verify exact-head hosted CI and independent review, obtain native visual comparison, then integrate before RUST-04C.

## RUST-04B.1 independent review — 2026-11-25

- Independent source review of predecessor 5c8459fa69fa5fd060dc52422cbf6ec3c0eb3e9c found outside menu dismissal lost when preview stopped click propagation, command focus/empty search issues, and compact dock resize steps collapsed by the 25% cap. Corrected within existing reserved frontend scope.
- Fresh isolated clone: locked npm install; 14/14 frontend tests with Node 22.23.5 (system Node 22.22.1 lacks TypeScript stripping), TypeScript and Vite passed; unchanged package lock and reference SHA-256. Headless Chromium fixture with unchanged Tauri CSP and synthetic snapshot/persistence IPC verified outside pointer and focus dismissal, selection, Ctrl+K reset, no-match message, Escape/action focus restoration, grid, and six distinct widths per side at 850x500 (127.5, 153, 178.5, 204, 229.5, 255 px); no mutation IPC or page errors. Reproduce by opening File then clicking/focusing a preview component, searching a nonexistent command, Escape, searching Toggle grid and executing it, then keyboard Home and successive arrows on each splitter at 850x500. This is not native acceptance.
- Predecessor Required CI and handoff succeeded ([Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45627392049), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45627392150)). Native desktop screenshot/interaction comparison is still pending; a separate manual Desktop CI dispatch 45627669773 was observed queued for the predecessor, not the corrected source. Host has neither webkit2gtk-4.1 development metadata nor Xvfb. Do not treat browser or build evidence as native acceptance. Fresh hosted CI and final-head review required after this correction.

## RUST-04C direct manipulation candidate — 2026-11-25

- Verified PR #25 merged at bfd81fc (reviewed 9efb5e1; Desktop CI 45628584254, handoff 45628583943 succeeded). Reconciled engineering merge in canonical roadmap, released previous reservation and claimed RUST-04C. Native prototype comparison remains at RUST-04 acceptance, not waived.
- Implemented flow pointer reorder/reparent, constrained fixed-size resize with optional 10 dp snap, scroll pan and semantic cross-axis alignment using existing typed transactions. Immutable gesture preview, one command on release, cancellation and revision/generation checks. Unsupported non-flow/wrapped/responsive layouts explicitly excluded; no Rust/IPC/production changes.
- 17 frontend tests, TypeScript/Vite and isolated synthetic browser gesture fixture passed. See docs/LAYOUT_DESIGNER.md. Final independent review and exact-head CI still required; combined native designer acceptance remains open.
- Existing Rust core commands/transactions/undo_redo suites 29/29 and roadmap tests 9/9 passed.
- Draft PR #26 opened at e59e154 as the supported base-flow completion candidate. Verify the latest head after the roadmap snapshot commit; do not treat this predecessor SHA as final CI evidence. Keep reservation until merge.

- Independent PR #26 review of c7f384c against bfd81fc corrected nested resize grip hit-testing, low-zoom grip extent, stale viewport/source geometry detection and layout-affecting feedback. Fresh isolated frontend build and synthetic Chromium regression passed; see docs/LAYOUT_DESIGNER.md. Predecessor hosted CI passed but does not cover this correction. Require corrected-head CI before merge; native RUST-04 acceptance remains open.
- Follow-up final diff review explicitly made the resize grip border-box, repeated the frontend build and browser fixture, and retained the exact-head CI gate.

## Roadmap reconciliation after PR #26 — 2026-11-25

- Verified PR #26 merged at dfd18a07a9c908b242b5de92cde5563fc378b553 on main, corrected head 01fb1a19159e1851341d0bd52cf6ab6630ce8175, successful exact-head Desktop CI 45631813805 and handoff 45631813614; RUST-04C reservation released. Canonical RUST-04C now reflects verified merge. Live synchronization also verified PR #20 merged at 9c09e363d5df08114202a42ec0c9aa8bca664b80 with exact-head Desktop CI, Tag engine CI and handoff successful, but the live-data-dependent roadmap test 6 fails when its REUSE-02C.4A proposal fixture is promoted. Keep that milestone observation unchanged until scoped DEV-02 fixes the test and reconciles it. No acceptance granted.
- Older evidence-only PR #24 is conflicting and has failed Required CI; leave it unmerged pending DEV-02 reconciliation. This partial reconciliation is based on verified current main and live GitHub observations. No application or CI policy changes. Next action: combined RUST-04 native desktop designer validation against preserved HTML reference, including direct manipulation; record acceptance only with actual evidence.

## DEV-02 roadmap regression correction — 2026-11-25

- PR #27 merged at 3ab9d4644e2479bf6d9ede948e2a14ff1643f831 with exact-head Required CI and handoff successful. Reserved DEV-02 from that main. Fixed roadmap validator tests that depended on the mutable REUSE-02C.4A and RUST-01 records and live reservation context; synthetic fixtures retain rejection checks and explicitly test reservation eligibility.
- Live synchronization verified PR #20 exact-head Desktop CI, Tag engine CI and handoff and merge ancestry; updated REUSE-02C.4A to merged and removed stale CI blocker. PR #24 remains conflicting; supersede only after corrected reconciliation is integrated. No acceptance or application changes.

## RUST-04 native Windows acceptance — 2026-11-25

- Owner tested Windows MSI from main a707bf568c9d71ade77fd3e6a9d457ef03f6f713, Desktop CI run 45640095067. Eight of ten checks passed, including original HTML visual fidelity; drag/reorder and nested reparent failed. Full checklist in docs/LAYOUT_DESIGNER.md. RUST-04 remains in progress and blocked; register RUST-04C.1, reserve exact scope after this record integrates, correct and retest. No overall acceptance or Linux acceptance inferred.

## RUST-04C.1 correction candidate — 2026-11-25

- PR #30 merged at 55b3f04; reserved RUST-04C.1 on fix/rust-04c1-native-drag. Reproduced compact center drag misclassified as resize and zero-area empty flow target in predecessor frontend. Corrected grip geometry, empty auto-flow editor target, main-axis background insertion and capture/focus handling. Local 20 frontend tests, TypeScript/Vite and rendered synthetic browser pointer and prior resize regression passed. See docs/LAYOUT_DESIGNER.md for evidence and retest steps. Independent review and exact-head hosted CI required; native Windows retest remains outstanding and RUST-04 blocked.

## RUST-04C.1 Windows retest — 2026-11-25

- Owner reported PASS for both previously failing Windows checks (selection/drag/reorder and nested reparenting), no additional observations. Latest successful main installer run 45652237283 at a204ba08926ce4bc27a742d90602c27d5a7c4ab3 contains PR #32; Windows artifact 15040567730. Installed binary checksum not independently inspected. Cumulative Windows checklist 10/10 across original and targeted retest; no full corrected-build regression or Linux manual acceptance inferred. See docs/LAYOUT_DESIGNER.md. RUST-04 remains in progress; next action resolve remaining Linux native evidence or scoped owner decision, then formal acceptance under D-008.

## RUST-04 scoped acceptance — 2026-11-25

- Owner directed skipping Linux installation and removing it as an acceptance prerequisite. RUST-04 accepted for supported designer scope on cumulative owner Windows 10/10 and verified successful build a204ba0 (run 45652237283); Linux installation/manual interactions deferred, not passed. RUST-02 deferred visual fidelity gate satisfied by prior Windows visual PASS; retain historical issue #10 limitations. RUST-05 acceptance dependency on RUST-04 is satisfied; remaining reuse prerequisites unchanged. See D-008 follow-up and docs/LAYOUT_DESIGNER.md.

## Review depth decision — 2026-11-25

Owner approved lightweight independent consistency review for documentation/roadmap-only PRs; full technical review remains required for implementation or control changes. Both retain exact-head Required CI, handoff and applicable gates. Apply to PR #34 evidence with explicit scrutiny of its owner-approved policy changes; do not self-exempt.

## REUSE-03A started — 2026-11-25

Owner approved O-3, O-4 and synthetic-only O-1 fixture scope. Reserved REUSE-03 in RUST-05 group from main f86f433; initial compatibility tests and proposed model contract in docs/reuse/REUSE_03A_MODEL_V2.md. Keep schema v1 active until v2 is complete. No private transfer, decoder or runtime work. Next exact action: typed industrial/security additions and validated commands, then expression/action/catalog contracts and migration freeze.

## REUSE-03A industrial/security declarations — 2026-11-25

Typed candidate model and deterministic validation added; existing v1 serialization and behavior unchanged. Seven new synthetic regressions cover command and limit validation, loopback isolation and permission references. Conservative float32 narrowing refusal is a candidate engineering default, not production enforcement. Next exact action: complete typed engineering integration and remaining action/enumeration/component/expression contracts before schema activation. PR #35 remains draft.

## REUSE-03A expression/enumeration candidate — 2026-11-25

Added staged typed Rust expression parser/type checker/snapshot evaluator and discrete enum mappings; eight new original synthetic test groups pass. Contract-1 numerical behavior is f64; refuse lossy canonical integer input. No Kotlin transfer or runtime binding; cross-runtime edge parity remains unverified. Next exact action: action/component contracts, canonical typed engineering integration and v1-to-v2 migration. PR #35 stays draft and reservation remains active.

## REUSE-03A components/actions — 2026-11-25

Added nine passive reusable symbol definitions and staged line/arrow/polygon/text-input/dropdown contracts, faceplate classification/arguments, ordered actions and dynamic startup resolution. Initial createIndustrialSymbol typed session command integrates allocation, undo/redo and atomic rollback using v1-compatible data. Classification/placement and remaining typed commands still need canonical integration; schema stays v1. Next exact action: canonical integration, reference/remap/transaction tests and strict migration activation. PR #35 remains draft; reservation active.

## REUSE-03A canonical v2 candidate — 2026-11-25

Draft branch now writes schema 2; v1 fixtures/schema immutable, additive strict migration and typed project groups integrated. Group replacement commands use strict validation, normalized references and existing persistence/undo; duplicate operations refused on nonempty v2 until remap is complete. Unsupported desktop and tag-engine consumers refuse nonempty v2; native Tauri offline dependency unavailable. Scope extended atomically to consumer paths. Next exact action: finish canonical component placement, copy/remap, consumer validation and cross-runtime parity before freezing v2. PR #35 remains draft.

## REUSE-03A canonical placement and copying — 2026-11-25

Five typed leaf kinds now occupy canonical nodes with one matching contract. insertV2Component is atomic; classified symbol creation persists metadata. Screen/node/definition copies preserve and remap declarations; inherited permissions cannot be lost on move/copy. Cross-definition reparenting remains refused and reference-bearing deletion requires explicit cleanup. Existing desktop/tag consumers reject unsupported features. Next exact action: downstream compatibility and expression conformance before freeze. PR #35 remains draft; reservation active.

## REUSE-03A desktop v2 engineering integration — 2026-11-25

Valid v2 open/save/recovery, static five-component preview, typed inspector and insert/duplicate operations now integrated. Single-contract edits avoid full JS project round trip; deletion removes intrinsic contracts only. Runtime activation refusal unchanged. Frontend 23 tests via temporary transpilation and isolated native host 10 tests passed; full native Tauri/visual acceptance not claimed. Scope extended to src/ and tests/. Next exact action: cross-runtime expression conformance and exact-head hosted CI/technical review before schema freeze. PR #35 remains draft.

## REUSE-03A expression conformance — 2026-11-25

Pinned actual private Kotlin/JVM contract-1 oracle 92a612d compiled separately; 12,664 original synthetic vectors match Rust after numeric text formatting fixes. Public fixture replay is automated; no private source or project fixture transfer. Exact-head hosted CI and independent full technical review remain prerequisites for schema freeze; no runtime or Android parity claim. Next exact action: independently review final PR #35, correct any findings, verify exact-head checks, record freeze and merge only when gates satisfied. Reservation active.

## REUSE-03A independent review correction — 2026-11-25
- PR #35 predecessor d0c68d14018dca7a3d0ba3e68e031ad90a9bef11 passed Desktop CI 45686447457, Tag engine CI 45686447214 and handoff 45686446711. Corrected canonical v2 diagnostic paths; 104 local locked offline model tests passed (including corpus replay and schema checks). V1 schema bytes unchanged and v2 hash recorded.
- Formal freeze proposal in docs/reuse/REUSE_03A_MODEL_V2.md; do not certify freeze or merge before completing independent technical review and exact corrected-head hosted checks. REUSE-03 remains in progress; no runtime, device or visual acceptance.

## REUSE-03A merge / REUSE-03B start — 2026-11-25
- PR #35 verified merged at b9ae1d5; exact head 1ddf0b4 passed all 17 jobs including Required CI. Schema v2 formally frozen; see docs/reuse/REUSE_03A_MODEL_V2.md. RUST-05 reservation retained for REUSE-03B. Synthetic-only fixtures; no legacy source transfer, production authority or runtime acceptance.
- Next: read-only legacy decoder, deterministic canonical mapping and complete migration report; retain unsupported-feature refusal.
- REUSE-03B initial portable decoder crate and six synthetic regression groups implemented; locked offline tests, Clippy and rustdoc passed. See docs/LEGACY_IMPORT.md for narrow supported subset and strict refusal of all unmapped content. Scope narrowed to crates/legacy-import/ using compare-and-set on the retained claim. No schema change, private fixture transfer or runtime approval. Continue full source validation and mappings; draft PR requires review and exact-head CI.

## REUSE-03B.2 — 2026-11-25
- PR #36 predecessor 8458d45 passed Desktop CI 45699525142 and handoff 45699525091. RUST-05 reservation retained. Added conservative industrial/security mapping and exact limits/reference validation in crates/legacy-import; 11 local regression groups, Clippy and rustdoc passed. Frozen schema unchanged.
- Explicitly refuse unsupported credentials, ambiguous endpoints/access, critical reason/readback override/max-change/decimal/write-only policy gaps; no runtime activation. See docs/LEGACY_IMPORT.md. REUSE-03 remains in progress; next component/layout and expression/enumeration mapping, then remaining import containers/engineering integration. Exact-head hosted CI and independent review remain required.

## REUSE-03B.3 — 2026-11-25
- PR #36 extends graphics mapping: selected component contracts, nested explicit row/column layout intent (warnings, retained decoded absolute geometry), reusable composites with read-only bool/text tag parameters, direct and parser-checked expression remapping, standalone exact int64 enumerations. 17 local regression groups, Clippy and rustdoc passed. Schema unchanged; no renderer or runtime acceptance.
- Unsupported standard definitions, variable/value parameter variants, adaptive/grid/scale groups, dynamic visibility reflow, per-component enumeration use and remaining graphics/actions/alarms/assets/themes are explicitly refused. See docs/LEGACY_IMPORT.md. Next: remaining legacy declaration mappings and safe unsupported preservation/publish guard, then containers and engineering integration. Retain RUST-05 and REUSE-03 in_progress. Exact-head CI and independent review required.

## REUSE-03B.7 independent review — 2026-11-26
- Verified PR #36 predecessor 9047525 all 19 hosted jobs, 54 importer, three quarantine and two engine differential groups on both Windows and Linux. Review found report/source evidence replay, catalog-only marker, bounded reads, post-commit warning visibility and save-copy regression gaps. Correction candidate within existing RUST-05 scope; see docs/LEGACY_IMPORT.md. Review-only bundle v2 retains exact source locally; never publish customer data or review bundles.
- Blocking gate remains: no desktop import/review or production/live consumer integration; predicate alone is not non-bypassable end-to-end enforcement. Preserve simulation freedom and frozen canonical schema. Verify new exact-head CI and independently review corrected source before any formal acceptance. No reservation release or merge.

## REUSE-03B.8 candidate — 2026-11-26
- Verified b3b5898: all 19 hosted jobs, seven quarantine, 54 importer, two address differential tests per platform. RUST-05 reservation extended before desktop changes. Native review lifecycle, guarded edit requests, save-copy and import-specific production screening added; synthetic host regression. Review bundles are not plain projects or ordinary autosaves. No real publisher/live project connector or simulation exporter exists; future consumers must enforce distinct trusted admission paths. No commissioning, schema change or merge.
- Next: verify corrected-head hosted CI and native lifecycle regression, review actual scope and limitations, reconcile remaining archive/semantic and downstream enforcement gates. See docs/LEGACY_IMPORT.md.

## REUSE-03B.8 independent review — 2026-11-26

- Verified [draft PR #36](https://github.com/kandyman991/HMIStudio/pull/36) at `fc2a531fea09fb4ae21723062e7bb240a6dc00e6` against main `b9ae1d5ac102effbcf6f0e2f1cdd8d66fb7facb8`. Hosted Windows and Linux desktop and crate checks passed on that predecessor. [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45829699850), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45829699781), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45829699807).
- Corrections cover quarantined bases and autosaves, save-copy undo boundaries, stale native requests, source protection and committed bundle reopen after interrupted staging cleanup. Native production screening borrows the active project and stays inside Rust. The shared RUST-05 reservation is unchanged. See [review and test scope](docs/LEGACY_IMPORT.md).
- Verified corrected source `13aeca71746a926101c410bc92bce8c477a3d69d` in all 19 hosted jobs. Windows and Linux native tests and Required CI succeeded. The evidence commit records that observed predecessor. Verify its own exact head separately. [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45835880081), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45835880330), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45835880113).
- Next: verify the documentation successor's hosted checks and keep REUSE-03 in progress. Actual live/publish enforcement and isolated runtime admission remain open, along with archive/package and migration coverage. Apply D-004 to isolated reads, writes and operator actions. Formal acceptance and the RUST-05 interoperability milestone remain open.

## REUSE-03B.9 — isolated engine candidate (2026-11-26)
- Verified exact head 2bd11e6 in all 19 hosted jobs; native 14/15 and engineering-core 72/73 tests on Windows/Linux, nine quarantine per platform. RUST-05 extended before engine entry-point edits. Added fixed launch-time isolated mode, loopback-only configuration and factory, no credentials/settings or live driver selection, simulation writes/pulses without production approval; preserve ordinary protocol and production write guards. Two synthetic regression groups; exact-head hosted CI and independent review pending.
- Next: verify mode tests and CI; integrate native project-to-engine isolated launcher and actual production consumer admission, then archive/package format and remaining migration coverage and review-edit recovery. No formal acceptance or merge. See docs/LEGACY_IMPORT.md.

## REUSE-03B.10 - native isolated project simulation (2026-11-26)

- Verified draft [PR #36](https://github.com/kandyman991/HMIStudio/pull/36) at predecessor `8f7d06377e7ac988b7f483d0e3a39654b2d50e33` and main `b9ae1d5`. Predecessor [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45848389015), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45848388871) and [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45848388892) passed. Retained RUST-05 and extended reservation `e7b6ea0` to `e36947b` for the owner-approved draft packaging deferral.
- Native Studio projects, including import reviews, now compile to validated memory-only configurations for a host-selected isolated child. The active project generation, revision and simulation session scope commands. Edits and successful switches retire the old child. The native Simulated tags panel exposes reads, writes and momentary commands. Production/live admission and frozen schema v2 are preserved.
- Next: verify the pushed head's Windows and Linux native real-child regression, Required CI, Tag engine CI and handoff. The owner requested zero installers on this draft. Independently review before merge. Actual publishing/live entry-point enforcement, broader runtime compatibility, archive admission and review-edit crash recovery remain open. See [implementation and reproduction](docs/LEGACY_IMPORT.md#reuse-03b10---native-isolated-project-simulation).
- Follow-up on `2d5ccd1`: the real-child test reached native import on Windows and Linux. The importer correctly refused test bit addresses sharing a byte with a writable mapping. Moved the read-only fixture address, added a fixture admission test and applied canonical engineering ranges to simulated writes. [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45855018223), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45855018079), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45855018070). Both installer steps were skipped. Verify the corrected head.

## REUSE-03B.10 — session-loss review correction (2026-11-26)
- Verified exact head `f8d14cf5461544bbcb836f941625d6347412e0aa`: all 19 hosted jobs passed; Windows 16 standard native tests plus one real-child regression, Linux 17 plus one. [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45856773687), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45856773651), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45856773629). Both installers skipped as authorized. Live RUST-05 reservation still covers all changed executable paths.
- [Targeted review](https://github.com/kandyman991/HMIStudio/pull/36#pullrequestreview-6078409362) found stale frontend values after child failure. Correction candidate reports typed active/stopped/rejected/lost/busy outcomes, verifies the same native session after rejected operations, hides cached values when IPC is unavailable, polls once per second while a session is displayed, and clears lost sessions. Real-child regression force-terminates only the test-owned engine and verifies new session IDs, fresh zero values, stale request refusal and preserved quarantine. No schema, dependency, packaging policy or production admission change.
- Next: verify corrected-head hosted checks, both real-child regressions and independent review. No local Cargo execution or manual UI acceptance. Actual publishing/live entry-point enforcement, archive admission, remaining migration semantics and review-edit crash recovery remain open; retain draft and reservation.

## REUSE-03B.10 — hosted formatting correction (2026-11-26)
- Exact source `e643e61c783aa2f1b6cec1c55ede912ef605ed91`: [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45869026942) failed the same native rustfmt check on Windows and Linux; frontend and all standalone crate jobs passed. [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45869027164) and [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45869027079) passed. Native compilation and real-child tests did not execute on that head.
- Applied the exact rustfmt output to the Unix test command without altering behavior. Retain the draft and RUST-05 claim. Verify corrected-head native tests, both real-child regressions, Required CI, Tag engine CI and handoff; independent review remains required. No local native execution or installer generation claimed.

## REUSE-03B.10 review and REUSE-03B.11 migration advancement (2026-11-26)

Reviewed draft PR #36 at `0636ff3`. Both real-child regressions passed on Windows and Linux. [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45871477172), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45871477557), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45871477571). Corrected stale values during pending IPC and idempotent Start recovery. Mapped nested image declarations and tested missing-resource rollback. Local importer tests (54), frontend tests (23) and frontend build passed. Verify successor CI before integration. Keep the draft and RUST-05 claim. Archive/package admission, further migration coverage, review-edit recovery and production consumer enforcement remain open.

## REUSE-03B.11 image migration reports (2026-11-26)

Verified draft #36 at `4d1da3b` against [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/45887275546), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45887275497) and [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45887275547). All three passed. The successor corrects the asset size destination and adds field-specific image diagnostics on screens and reusable elements. Verify successor CI and independent review. Review-edit crash recovery remains a next implementation target within the retained reservation.

Image-size compatibility follow-up to `1ea025c`: source replay now selects the recorded importer mapping on reopen and save-copy. Two historical synthetic SVG bundles exercise both 0.1.0 representations. Fresh imports use 0.1.1. Verify both crate suites and CI on this follow-up before integration.

## REUSE-03B.12 — Replay review and review-edit crash recovery (2026-11-26)

Independently reviewed `63914d6` on draft #36; all three workflows succeeded ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45891124844), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/45891124805), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45891124815)). No blocking mapping defect found for the two historical fixtures; new regressions reject unknown and inconsistent replay revisions. Recovery candidate adds a separately checksummed, exact-base-bound review sidecar, native writer locking, explicit recovery/discard/cancel, dirty restoration and safe retirement on save-copy or undo. Linux engineering core 81/81, importer 54/54, strict core Clippy/rustdoc and isolated native host harness 19/19 passed. Full Tauri and real child validation remain hosted CI gates (local GTK/WebKit development libraries unavailable). No schema/dependency or CI changes. Retain the RUST-05 claim and draft/in-progress state. Next: verify successor exact-head CI and independently review recovery, then continue remaining migration semantics/archive work; no production acceptance.

## REUSE-03B.12 — Independent recovery review correction (2026-11-26)

Exact-head `d9c930d` passed Desktop CI [45898712080](https://github.com/kandyman991/HMIStudio/actions/runs/45898712080), Tag engine CI [45898712112](https://github.com/kandyman991/HMIStudio/actions/runs/45898712112) and handoff [45898712075](https://github.com/kandyman991/HMIStudio/actions/runs/45898712075), including Windows/Linux native and real-child tests. Independent review identified two related recovery retirement/ownership defects. Successor records exact sidecar identity and refuses retirement when the saved base changed; regressions cover external same-base replacement and clean undo with a changed base. Successor CI and review remain required before remaining migration work. Keep PR #36 draft and retain the shared reservation. See docs/LEGACY_IMPORT.md.

## REUSE-03B.12 — Recovery CI and review correction (2026-11-26)

Verified `d9c930d` all three workflows passed, then reconciled the newer draft #36 head `7af99d3`. Its Desktop CI [45901662617](https://github.com/kandyman991/HMIStudio/actions/runs/45901662617) failed on both engineering-core platforms at clean-undo recovery status; [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/45901662675) and [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45901662650) passed. Corrected review-specific recovery status across responses, explicit retirement ownership/invalidation, missing vs unreadable recovery handling, base recheck and native confirmation identity. Local engineering core 85/85 (21 quarantine), strict Clippy/rustdoc and isolated host harness 21/21 passed. Full native and real-child tests await successor hosted CI. Retain draft/in-progress state and reservation. Next: verify successor exact-head CI and review corrected recovery before advancing migration.

## REUSE-03B.12 — Recovery review closure (2026-11-26)

ChatGPT independently reviewed `58c506b`; all three exact-head hosted workflows passed ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45902678915), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/45902678968), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45902678895)). Both platforms passed engineering-core and native tests and real-child checks. No blocking recovery finding within the documented trust boundary; recovery slice closed, not production acceptance. Roadmap evidence reconciled and generated views regenerated; live RUST-05 claim scope retained. Next: verify reconciliation head, then implement remaining legacy semantics and bounded archive/package decoding. PR #36 remains draft; REUSE-03 in progress.

## REUSE-03B.13A — Bounded revision transport decoder (2026-11-26)

Verified reconciliation head `bc773c2` all three workflows passed ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45906230273), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/45906230251), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45906230262)). Recovery slice closed. Read pinned HMI Forge storage contracts and implemented a pure bounded descriptor/HEAD/current revision decoder, exact embedded project bytes, checksum/ID/version/kind/duplicate/size checks and source identity recheck primitive. Inert history is not replayed or copied into canonical project. Local importer 59/59, engineering core 85/85, strict importer Clippy/rustdoc passed. No new dependency or schema change; existing serde_json raw_value feature enabled. Native directory integration and persistent source-container evidence remain unimplemented; runtime package decoding and other semantic gaps remain open. Next verify successor exact-head CI and independently review decoder before guarded native integration. Retain draft/in-progress state and claim.

## REUSE-03B.13B — Guarded native revision import (2026-11-26)

Verified `2a84648` all exact-head workflows passed ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45907420064), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/45907419972), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45907419983)); independent decoder review found no blocking transport defect. Implemented native directory picker and explicit private evidence consent, bounded read-only source checks and rereads, overlap refusal, version-3 review envelope with exact transport evidence and replay through recovery/save-copy; v2 portable review compatibility retained. Local core 87/87, strict Clippy/rustdoc, isolated host 26/26 and frontend TypeScript check passed. Local Node build tests blocked by ERR_NO_TYPESCRIPT; full native/real-child and frontend tests remain hosted. No new dependency or schema changes. Next verify successor exact-head CI and independently review native revision import, then bounded runtime ZIP package transport. Retain draft/in-progress state and claim. See docs/LEGACY_IMPORT.md.

## REUSE-03B.13B — Windows fixture correction (2026-11-26)

Verified `bc773c2` all workflows passed. Current predecessor `9b7fac5` failed two Windows native revision tests ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45908366285)); tag engine and handoff passed. Reproduced Git CRLF conversion with core.autocrlf=true and verified exact LF/checksum after scoped -text fixture checkout. Production decoder unchanged. Successor CI and independent native import review remain mandatory; no native tests rerun locally. Next: verify successor, review native integration, then bounded ZIP package decoding. Draft #36, REUSE-03 in progress and RUST-05 reservation retained.

## REUSE-03B.13C — Bounded runtime ZIP transport (2026-11-26)

Verified 12ee69f all three workflows passed ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/45909126289), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/45909126398), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/45909126285)); both previously failing Windows tests now pass. Closed native revision import review within documented filesystem boundary. Candidate pure bounded ZIP transport decoder for format 1/2 validates ZIP profile, manifest content hashes/identity, metadata and exact project bytes. Signed packages explicitly unverified; no extraction, runtime authorization or native package admission. Added original Java streaming ZIP fixtures and seven regression groups. Local importer 66, core 87, strict importer Clippy/rustdoc and three locked resolutions passed; new registry dependency license metadata reviewed. Added scoped importer/core RustSec gate; not yet run. Exact-head hosted CI and independent review required. Next verify CI and review ZIP parser/dependencies and package-specific semantics before guarded native integration/persisted evidence. Retain draft #36, REUSE-03 in progress and RUST-05 claim. See docs/LEGACY_IMPORT.md.


## REUSE-03B.13C closure / 13D candidate (2026-11-27)

Verified PR #36 exact head `79860c8` all 19 hosted jobs and 70 importer tests/platform. Original Kotlin writer differential (private runner, pinned source 92a612d, oracle 41055e9, run 46016889677) passed 10/10 including signed identity/escaping, layout v2/v3, startup ordering and LIVE settings. Scope-specific transport review closed. Implemented candidate native package import and v4 exact archive replay; retain RUST-05 reservation. No acceptance or merge of REUSE-03. Next: verify candidate formatter, core regressions, frontend and exact-head native Windows/Linux CI; independently review consent, source overlap, quarantine, recovery/save-copy replay and existing envelope compatibility.

Preflight found a missing visible File menu entry and improved full portable migration refusal before destination locking. Earlier candidate core preflight passed 89 tests and Clippy; local frontend runner Node lacks TypeScript stripping. Re-run core preflight and retain hosted frontend/native gates; no installer generation.

Hardened candidate `273f2da`: private preflight 46018692067 passed deterministic synthetic fixture regeneration, rustfmt, roadmap generation/check, diff check, 90 locked engineering-core tests (including 26 quarantine tests) and strict Clippy, TypeScript checking and Vite build. Native GUI dependencies unavailable on Legion and its Node build lacks TypeScript stripping; native compilation/tests and frontend unit tests remain hosted validation requirements. Importer transport closure rests on verified 79860c8 and the actual pinned Kotlin oracle; no formal acceptance of native admission yet.

## REUSE-03B.13D closure / REUSE-03B.14 start (2026-11-27)

Verified corrected exact head `62c188b`: [Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/46021303006), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/46021302962) and [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/46021302996) passed all 19 jobs. Native Windows 28+2 and Linux 31+2; both actual job logs show new deterministic replacement regression passing. Independent consent, immutability, quarantine and evidence replay review closed within documented constraints. No installer generated. Advance remaining semantic coverage/refusal matrix as REUSE-03B.14; initial source audit identified passive numeric gauge/level and typed reusable parameter gaps. Next: verify reconciliation-head CI, inspect pinned legacy and canonical contracts, implement the first compatible passive numeric declaration slice with exact mapping/replay and negative regressions. REUSE-03 stays in progress, #36 draft, claim retained. No production trust or parity implied. See docs/LEGACY_IMPORT.md.

## REUSE-03B.14A — Passive numeric instruments (2026-11-27)

Verified reconciliation `403a4cf` all 19 hosted jobs passed. Read pinned HMI Forge catalog, feature floor and read/render model; canonical gauge/progressBar have read-only numeric value properties, but source warning/fault thresholds and vertical hint do not have proven equivalent semantics. Candidate supports restricted passive screen instruments, finite ordered range, one read-only numeric binding, matching gauge tag unit, percent level, horizontal orientation and inactive presentation evidence; refuses unrepresentable source contracts. New mapping revision 0.1.2, old replay branches retained, synthetic positive/negative/determinism/replay tests. Exact-head formatter, tests and independent review pending; no local execution. REUSE-03 in progress, #36 draft and RUST-05 retained. See docs/LEGACY_IMPORT.md.

## REUSE-03B.14B — numeric reusable parameters / review cadence (2026-11-27)

Verified corrected head `7e376cf` all 19 hosted jobs and 73 importer tests per platform. Owner directed milestone-based comprehensive review (D-008 follow-up, AGENTS.md and CI policy), no routine independent review of every draft slice; retain exact-head CI/self-review and earlier review for material risk, full pre-merge review. Policy recorded in draft, not merged. Candidate typed numeric reusable parameter specialization requires common concrete read-only type across direct instances; version 0.1.3 and synthetic regression groups. No local formatting/tests. Next verify exact-head CI and correct failures, then continue remaining semantics. No independent milestone acceptance, installers or merge.

## REUSE-03B.14C — passive sensor/flow state (2026-11-27)

Exact `68dd143` passed 19/19 jobs and 75 importer tests on both platforms. Candidate 14C maps restricted numeric sensor and Boolean flow direct read-only bindings using frozen numericDisplay/indicator, preserves matching engineering unit and directional caption/evidence; no legacy quality/threshold/animation equivalence. Revision 0.1.4 retains prior replay. Three synthetic regression groups; local Cargo/rustfmt unavailable. Verify exact-head CI and correct any failures before next semantic slice. Keep draft PR #36 and RUST-05 claim; comprehensive review at REUSE-03B completion.

## CI-03 pilot — bootstrap (2026-11-27)

Owner authorized targeted importer validation for routine remaining REUSE-03B slices, full milestone and early risk gates retained. Current 14C head e4e53fb failed rustfmt on both importer jobs (Desktop CI 46032028963); applied the three hosted format diffs. CI-03 candidate uses shared planner, exact full checkpoint evidence, explicit allowlist and commit trailer, full fallback, and unchanged draft installer deferral. Checkpoint intentionally disabled until full bootstrap CI and focused independent control review. Next verify actual 14C tests and policy routing tests, independently review control change, then pin exact successful full head/base and demonstrate a targeted draft run. No full validation claimed on candidate.

## CI-03 focused safeguard review — correction candidate (2026-11-27)

Bootstrap e7abf9b: all 30 routing/roadmap tests passed, including five CI-03 test groups; Windows legacy importer passed 78 tests, Linux and remaining full jobs were not all complete when reviewed. Focused CI-03 safeguard review: require the actual PR #36 association, exact main base SHA, checkpoint head and repository IDs in GitHub Actions metadata, the exact workflow path, both tag-engine routing/gate jobs plus existing full jobs, and ancestry of the recorded base to the checkpoint. Manual dispatch remains a full validation option but does not establish a pilot checkpoint without PR-base association. A failed main-diff lookup cannot enable targeted mode. This corrects the name/head-only checkpoint matching gap. Targeted mode remains disabled pending corrected-head full CI and control review; no branch protection or merge authority change. Pinned legacy switch/slider/numericInput contract confirms writable inputs; 14D requires early full CI and focused review of write semantics, regardless of importer path. Next verify corrected-head full CI before pin activation and continue 14D. No local execution or independent actor review claimed.

## REUSE-03B.14D — restricted active input declarations (2026-11-27)

Exact f11b5a3914b7ff3cd14bdd35706d5f551a2fd36b passed all 21 hosted jobs (Desktop CI 46033746879, Tag engine CI 46033746870, handoff 46033746853), 30 routing/roadmap tests and 78 importer tests per platform. All three Actions runs carry matching PR #36, head, main base b9ae1d5ac102effbcf6f0e2f1cdd8d66fb7facb8, repository IDs and expected workflow paths. Bootstrap validation passed. The focused checkpoint safeguard review found no further blocking issue in the corrected checks; separate independent control review is not evidenced. Leave checkpoint disabled until that review and the new high-risk slice's full validation, to avoid a redundant targeted activation run immediately superseded by mandatory full CI.

Candidate mapping revision 0.1.5: confirmed maintained BOOL switch, bounded integer slider with identical command grid, unstepped integer numeric input with matching limits, direct screen bindings only; implicit operate security, refusal of actions/expressions/rounding/nested inputs and unsupported semantics. No runtime parity or production authority. Full CI is mandatory for this write-semantic slice; no targeted trailer. Three new regression groups, local formatting/tests not executed. Next verify exact-head full CI and review write/permission boundaries; obtain independent checkpoint-control review, pin the latest fully validated head/base, demonstrate CI-03 on an eligible low-risk slice. Draft and RUST-05 claim retained.

## CI-03 activation diagnostic and correction candidate (2026-11-27)

Exact 6f377df passed all 21 hosted jobs: [Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/46038112560), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/46038112485), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/46038112586). Both routing logs explicitly report ci03_targeted=false. Raw API evidence for all three historical 804d64a runs returns the newer 6f377df PR association head, causing the old historical-head equality check to reject. Candidate captures triggering head/base in both validation workflow run titles, verifies historical run identity plus same PR/current base, binds jobs to head/run/attempt, logs fixed rejection reasons and adds regression tests. Pin disabled pending corrected-head full CI, raw title/job evidence and focused safeguard validation. No local execution claimed. RUST-05 reservation retained; PR #36 draft; REUSE-03 remains in progress. No further semantic implementation before the current gate and targeted pilot demonstration pass. Comprehensive review at REUSE-03B closure. Reconcile structured roadmap and generated views at the next applicable reconciliation.

## CI-03 live metadata validation & run-name fix (2026-11-27)

Verified exact head `458c6b910ca8e6743d37b1bee7923d5ba1e962c3` passed all 21/21 hosted jobs: [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/46040301725) (15/15, 32 routing/roadmap tests, 81 importer tests on Ubuntu and Windows, native real-child simulation on both OSs, installers skipped per draft policy), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/46040301676) (5/5 including audit), and [Engineering handoff snapshot](https://github.com/kandyman991/HMIStudio/actions/runs/46040301761) (1/1). Both routers logged `{"ci03_reason": "checkpoint-pin-disabled-invalid-or-base-changed", "workflow": null}` and `ci03_targeted=false`.

Live GitHub Actions API verification against `458c6b9` revealed that GitHub populates both `run["name"]` and `run["display_title"]` with the evaluated `run-name` (`"PR 36 head <head> base <base>"`) on workflows declaring `run-name`, so `plan.full_checkpoint` rejected `458c6b9` with `{"ci03_reason": "checkpoint-successful-run-missing", "workflow": "Desktop CI"}`. Fixed `.github/ci/plan.py` to identify workflows by exact `path` (and `name` when no `run-name` is used) and enforce both `display_title == checkpoint_title(head, base)` and `name in (workflow_name, checkpoint_title(head, base))`, and updated `.github/ci/test_plan.py` to mirror real GitHub API metadata and test mismatched `name` and `display_title` rejection. Focused self-review of REUSE-03B.14D (`80108aa`/`804d64a`) confirmed write-safety invariants (confirmed maintained bool switch, exact float32-grid integer slider <= 201 intervals, unstepped integer numericInput, `writeConfirmed && confirmationRequired`, implicit `operate` permission, refusal of actions/expressions/nested/rounding/unconfirmed writes, unchanged quarantine and schema v2) and added `MappingRevision::active_inputs()` helper without behavioral change. Pin remains `disabled` for this control change; verify full 21/21 exact-head CI, then activate CI-03 against the verified checkpoint and demonstrate targeted CI on the remaining REUSE-03B semantic coverage and explicit refusal matrix. RUST-05 reservation retained; PR #36 remains draft.

## CI-03 activation & REUSE-03B.14E explicit refusal matrix (2026-11-27)

Verified exact head `9448aba5cc3f7180a074109216ae943578211845` passed all 21/21 hosted jobs: [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/46042131780) (15/15, zero installers per draft deferral), [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/46042131718) (5/5 including audit), and [Engineering handoff snapshot](https://github.com/kandyman991/HMIStudio/actions/runs/46042131709) (1/1). Verified live GitHub Actions API metadata for `9448aba` passes `plan.full_checkpoint` with exact workflow paths, event titles (`PR 36 head 9448aba... base b9ae1d5...`), PR #36/repo/base association, and per-job head/run/attempt evidence.

Activated `docs/CI03_CHECKPOINT.md` with `9448aba5cc3f7180a074109216ae943578211845 b9ae1d5ac102effbcf6f0e2f1cdd8d66fb7facb8` for this allowlisted routine importer-only slice (`CI-03: importer-only`). Completed the reconciled REUSE-03B semantic coverage and explicit refusal matrix in `docs/LEGACY_IMPORT.md`, made nested composite parameter forwarding always emit `reusable-binding-type-not-mapped` (refused inputs only; admitted outputs and historical `0.1.0`–`0.1.5` replay unchanged), and added four explicit negative regression groups covering all remaining unsupported B.5 contracts (85/85 local importer tests, 90/90 local `engineering-core` tests including 26 quarantine/replay tests, 104/104 local `project-model` tests, frozen schema v2 SHA-256 unchanged). Next: verify targeted CI (`ci03_targeted=true`) on this head, then disable the CI-03 pin, reconcile structured roadmap/dashboard/handoff, and run final full 21/21 exact-head CI at the REUSE-03B milestone review boundary.

## REUSE-03B milestone review boundary reconciliation (2026-11-27)

Verified CI-03 targeted pilot demonstration on exact head `f5c021be3032518a4c47ae0c3a8c16a61e381226`:
- [Desktop CI](https://github.com/kandyman991/HMIStudio/actions/runs/46043011080): `changes` (`ci03_targeted=true`, 32/32 routing/roadmap tests), `crates (ubuntu-24.04, crates/legacy-import)` (85/85 tests — 69 portable, 11 package, 5 revision — plus fmt, strict Clippy, rustdoc, Cargo.lock diff), and `Required CI` (`CI-03 targeted draft checks only; not full milestone validation.`); `frontend`, `desktop`, Windows crates, other crates and advisory gate skipped without equating skipped jobs with passes.
- [Tag engine CI](https://github.com/kandyman991/HMIStudio/actions/runs/46043011201): `Tag engine routing` (`ci03_targeted=true`) and `Tag engine gate` (`true:skipped:skipped`); `check` and `audit` skipped.
- [Engineering handoff snapshot](https://github.com/kandyman991/HMIStudio/actions/runs/46043011026): `snapshot` succeeded.

Reset `docs/CI03_CHECKPOINT.md` to `disabled`, reconciled `roadmap/milestones/REUSE-03.json`, regenerated `docs/MILESTONE_PLAN.md` and `roadmap/dashboard.html`, and verified with `node roadmap/generate.mjs --check --verify-migration` and all 32 CI/roadmap regression tests. Preserved frozen canonical schema v2 (`b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`), historical evidence replay (`0.1.0`–`0.1.5`, envelope v2/v3/v4), production quarantine, write-safety controls, retained RUST-05 reservation, draft PR #36 status and draft installer deferral.

**Next exact action:** Verify final full 21/21 exact-head CI on this reconciliation head, then perform the comprehensive independent technical review of REUSE-03B on draft PR #36 before any ready-for-review transition, merge or milestone acceptance. Do not generate installers, merge PR #36 or authorize production deployment here.




## REUSE-03B cumulative review — admission correction candidate (2026-11-27)

Verified a7cdda0 full 21/21 hosted CI ([Desktop](https://github.com/kandyman991/HMIStudio/actions/runs/46043409720), [Tag engine](https://github.com/kandyman991/HMIStudio/actions/runs/46043409677), [handoff](https://github.com/kandyman991/HMIStudio/actions/runs/46043409683)); 85 importer tests per platform, 32 routing/roadmap tests, Windows 28+2 and Linux 31+2 native/real-child tests. Cumulative review identified inconsistent portable/revision semantic refusal before destination locking, portable consent and source overlap/replacement checks. Candidate corrects these; tests added but not locally run. CI-03 disabled; full corrected-head CI required. Continue cumulative review and reconcile final roadmap evidence before integration. PR #36 draft, RUST-05 retained. No milestone acceptance or merge.


## REUSE-03B F01/F02 correction candidate (2026-11-27)

Verified predecessor `7afef8c9a4b298a01dc45439d312af291f947150` all 21 jobs (Desktop 46051484034, Tag engine 46051484040, handoff 46051484038), CI-03 disabled and installers skipped. Designated PR #36 as REUSE-03 completion proposal and regenerated roadmap outputs from the checked-in rendering logic. Candidate adds bounded redacted native refusal codes and local dialog, with core and host regressions. Local Rust execution unavailable; verify successor full CI and close cumulative independent review before ready/merge. Retain RUST-05 reservation, frozen schema and production quarantine; no installer or acceptance claimed.

## REUSE-03B integrated (2026-11-27)

[PR #36](https://github.com/kandyman991/HMIStudio/pull/36) merged at `e2b94059f815f549a1186ce565f30e08f9db96a1` after independent F01/F02 verification and full CI on `5f476d065bb09f40d060f862a64fadeaa0208e27`. The [review closure](docs/LEGACY_IMPORT.md#reuse-03b-engineering-review-closure-2026-11-27) records the 21 jobs and B5-07 disposition. REUSE-04 requires bounded full raster decoding before any renderer or runtime consumes imported image bytes.

2026-11-28: Verified the live reservation list was empty after release of the REUSE-03 claim on RUST-05. The roadmap snapshot now reflects that release.

## REUSE-04 P1 draft checkpoint — 2026-11-28

- **Base & reservation:** Branched `feat/reuse-04-p1-runtime-package` from verified `main` (`05146d7` / PR #39). Reserved `RUST-05` for `REUSE-04` (`owner: Antigravity`, `observedAt: 2026-11-28T02:59:23Z`, exact P1 path scope). Preserved frozen canonical schema v2 (`b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`) and zero diff in `crates/project-model/`.
- **Deliverables implemented & locally verified:**
  1. **B5-07 closed across every consumer boundary:** Added `crates/legacy-import/src/raster.rs` (`png = "=0.18.1"`, `jpeg-decoder = "=0.3.2"`), `QuarantinedImport::decode_verified_raster` in `crates/engineering-core/src/legacy_quarantine.rs`, native inert-IPC/B5-07 regression test in `src-tauri/src/persistence_host.rs`, and mandatory B5-07 pre-packaging gate in `crates/runtime-package/src/compiler.rs`. Raw imported raster bytes remain strictly private and inert. Local verified: `legacy-import` 88/88 tests (incl. 3 raster suites), `engineering-core` 92/92 tests (incl. 28 quarantine/replay/B5-07 tests).
  2. **Rust format-1/2 compiler & serializer (`crates/runtime-package`):** Deterministic compiler from frozen schema v2 to legacy `HmiProject` JSON (v1–v10) preserving isolated dev/simulation without production approval (D-004), unconditional quarantine refusal in `ProductionLive`, explicit feature refusal matrix, and deterministic ZIP serializer matching JDK 21 golden fixtures (`RuntimePackageFixture.java`, OpenJDK 21.0.13) byte-for-byte on `manifest.json`, `project.json`, `runtime.json`, `signature.json`, `packageId`, and entry order. Local verified: 9/9 tests + fmt + strict Clippy `-D warnings` + rustdoc `-D warnings`. Added zero-ignored `cargo audit` gate for `crates/runtime-package/Cargo.lock` in `.github/workflows/ci.yml`.
  3. **O-8 signing investigation & recommendation:** Existing HMI Forge `RT-01C.3a` uses RFC 8032 Ed25519 via Google Tink 1.23.0 (tested on JVM and Android API 26/34). Recommend RFC 8032 Ed25519 via `ed25519-dalek = "=2.2.0"` (BSD-3-Clause); official RFC 8032 TV1–TV3 vectors and format-2 signature/tamper tests pass.
- **Verified access gaps & remaining decisions (see `docs/RUNTIME_PACKAGES.md`):**
  - Private Kotlin repository (`kandyman991/hmiforge`) is inaccessible to this VM's GitHub integration, and no Android API 26 emulator/system image is installed in `/opt/android-sdk`. Live Kotlin `RuntimePackages.build` / `PackageAdmission` verification and Android API 26 instrumented tests could not be run here; no private source, customer data, credentials, or real signing keys entered the public repo or CI.
  - Owner O-8 decision remains open on REUSE-05 keystore compatibility (PBKDF2+AES-GCM migration vs. fresh keystore + re-pair) and exact signed byte slice confirmation against private `RuntimePackages.kt`.
- **Next exact action:** Verify full exact-head hosted CI (including Windows/Linux crates, native desktop tests, zero-ignored `cargo audit` on all 4 lockfiles, and expected CI-02 MSI/DEB installers triggered by `src-tauri/Cargo.lock`), then **pause for independent P1 review** before any merge or REUSE-04 P2 work. Retain `RUST-05` reservation; keep PR in draft; no merge or production deployment claimed.


Independent PR #40 review confirmed that Kotlin signs the finalized manifest bytes. Follow-up fixes bind package writing to validated compiler output, use the bounded ZIP reader for signature inputs, and enforce raster limit ceilings. Complete private Kotlin golden generation and JVM/API 26 admission verification before P1 integration. Publisher keystore migration remains a REUSE-05 decision.

## REUSE-04 P1 post-review CI verification & blocker report — 2026-11-28

- **Verified hosted CI on `2bcc3c1eb42848e3bd548952c6c9be483b88b0aa`:** **18/18 checks passed** — [Desktop CI run 46106604087](https://github.com/kandyman991/HMIStudio/actions/runs/46106604087) (17/17 incl. Windows MSI `11m53s` PASS, Ubuntu DEB `5m43s` PASS, all 6 crates on Linux & Windows, zero-ignored `cargo audit` on all audited lockfiles) and [Engineering handoff snapshot run 46106604091](https://github.com/kandyman991/HMIStudio/actions/runs/46106604091) (1/1 PASS). All local locked tests (`legacy-import`, `engineering-core`, `runtime-package`), strict Clippy, and 32/32 CI/roadmap tests passed on `2bcc3c1`; all four review fixes preserved unchanged.
- **Entry-level vs. archive-level comparison & OpenJDK 21 cross-check:** Entry-level bytes (`manifest.json`, `project.json`, `runtime.json`, `signature.json`, `packageId`, CRCs, entry order, DOS epoch `1980-01-01 00:00:00`) are 100% byte-for-byte identical against JDK 21 `RuntimePackageFixture.java`. Archive-level bytes differ only at ZIP framing (`ZipOutputStream` streaming `flag_bits=0x0808` + trailing data descriptors + native `zlib` vs. Rust seekable `flag_bits=0x0000` + header CRC/sizes + `zlib-rs`). OpenJDK 21 `ZipFile`, `ZipInputStream`, and JCA `Ed25519` verified a Rust-compiled, Rust-signed format-2 package (`packageId = bb2ed9278a7e4a7265a108059d981694e67dd113b8315eeef43b03981100a381`, archive SHA-256 `c453ae8bdccd2cb28b2a38082873399883ab599c779d92453676ebc1f3469171`).
- **Exact blockers re-verified (see `docs/RUNTIME_PACKAGES.md` §7):** Private HMI Forge repository (`92a612d104693800d7119ee4dc0114636b19002f`) is inaccessible to this VM's GitHub integration and not checked out locally, and `/opt/android-sdk` lacks `emulator/`, `system-images/`, and `platforms/android-26` (no Android device attached). Actual private Kotlin `RuntimePackages.build` golden generation and Kotlin `PackageAdmission` execution on JVM and Android API 26 must run in an environment with the authorized private checkout and API 26 emulator.
- **Next exact action:** Verify exact-head hosted CI on this documentation/roadmap reconciliation commit, keep PR #40 draft and `RUST-05` reserved, and pause for private Kotlin golden/admission validation and final P1 review before merging or starting P2.

## REUSE-04 P1 Kotlin golden, JVM & Android API 26 validation — 2026-11-28

- **Tested revisions:** Rust PR #40 predecessor `bea6ec36043c88b56db725e442187155bc4641d1` (corrected on `feat/reuse-04-p1-runtime-package`) vs. pinned private HMI Forge `92a612d104693800d7119ee4dc0114636b19002f` on OpenJDK `21.0.13.1`, Gradle `9.5.0`, and `hmistudio-api-26` emulator (`ro.build.version.sdk=26`, Android `8.0.0`, `x86_64`). Private Kotlin source and private-side harnesses remain strictly outside this public repo.
- **Discrepancies found on `bea6ec3` & corrected:**
  1. `crates/runtime-package/src/compiler.rs`: Rust emitted `"confirm": true` on `SETPOINT`/`MAINTAINED` write commands, causing Kotlin `HmiProjectValidator` (`WriteRules.kt`) to reject `industrial_live_v10` (`Setpoints are always confirmed`). Fixed to emit `"confirm": true` only for `MOMENTARY`, omit it for `MAINTAINED`/`SETPOINT` (`confirmation_required=true`), and fail closed (`unconfirmedSetpointOrMaintained`) if `confirmation_required=false`.
  2. `crates/runtime-package/src/package.rs`: Rust emitted compact `runtime.json` and `signature.json` instead of Kotlin's 4-space pretty-printed JSON and did not trim/bound `version` to `1..=40` chars. Fixed to match Kotlin `RuntimePackages.build` byte-for-byte on `runtime.json`, `manifest.json`, `signature.json`, `packageId` formula, ZIP entry order, and Tink `Ed25519Sign` signature bytes.
- **Verified test results (see `docs/RUNTIME_PACKAGES.md` §8 for full fixture hashes & `packageId`s):**
  - Kotlin JVM (`:runtime:jvmTest`, `Reuse04P1InteropTest`): **3/3 PASS** (golden differential comparison on format-1/2 `minimal` v2 & `industrial_live_v10`, positive `PackageAdmission` + sequence monotonicity/replay protection, full negative tamper/untrusted/wrong-keyId/legacy-ECDSA/malformed matrix).
  - Android API 26 (`:runtime-android:connectedDebugAndroidTest`, `hmistudio-api-26`, `tink-android` pure-Java Ed25519): **5/5 PASS** (`Reuse04P1AndroidAdmissionTest` 3/3 + `SignedPackagesOnAndroidTest` 2/2).
  - Rust: `crates/runtime-package` `cargo fmt --check`, strict Clippy (`-D warnings`), **10/10 PASS**; `crates/legacy-import` (`package` 11/11, `raster` 4/4); `crates/engineering-core` (`legacy_quarantine` 28/28). Frozen `crates/project-model/` unchanged.
- **Next exact action:** Verify exact-head hosted CI on PR #40 after pushing these corrections and sanitized evidence, then pause for independent P1 pre-merge review. Retain `RUST-05` reservation; do not merge PR #40, start P2, or generate installers.

## REUSE-04 P1 F01/F02 write-policy validation fix — 2026-11-28

- **Predecessor verified:** PR #40 predecessor `f506dfdcbeec681816e1cd4dd28a06ebcd42e6eb` passed **18/18 hosted CI checks** ([Desktop CI run 46129480588](https://github.com/kandyman991/HMIStudio/actions/runs/46129480588), [Engineering handoff snapshot run 46129480577](https://github.com/kandyman991/HMIStudio/actions/runs/46129480577)) and retained the §8 Legion interoperability evidence (Kotlin `92a612d` JVM 3/3 PASS, Android API 26 5/5 PASS).
- **F01 & F02 fail-closed compiler fixes (`crates/runtime-package/src/compiler.rs`, SHA-256 `97c1512250754fe932d77f3b8dfad46956b8ddd0706237309ccc2d0bfb486803`):**
  - Preserved frozen canonical schema v2 untouched (`crates/project-model/schema/hmi-project.v2.schema.json` SHA-256 `b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`; zero diff in `crates/project-model/`) and never silently clamped, rounded, or adjusted engineering limits.
  - **F01:** Enforced momentary pulse bounds `100..=5000` ms (`momentaryPulseOutOfRange`), disallowed pulse/limits on mismatched command kinds (`unexpectedPulseDuration` / `unexpectedWriteLimits`), required both setpoint `min` and `max` (`missingSetpointLimits`), enforced strict `min < max` (`invalidSetpointRange`), and required optional `step > 0` (`invalidSetpointStep`).
  - **F02:** Enforced exact IEEE 754 binary64 (`Double`) representability for `INT64` setpoint `min`, `max`, and `step` using integer bit-exact check `is_exact_binary64_i64` (`inexactSetpointLimit`), preventing silent rounding or endpoint collapse for values such as `9007199254740993` (`2^53 + 1`), `-9007199254740993`, `i64::MAX`, and `i64::MIN + 1`.
- **Regression tests & fixtures (`crates/runtime-package/tests/compiler.rs`, SHA-256 `f689bf37bdcb6897bb81dcb05a32bc519f600bd23404af77e6a6c52e5fa1f71b`; `emit_interop_fixtures.rs`, SHA-256 `d3164b2b7bdd0c85aad855f917479471f78297a83f93fe5648ecc7d8bf36bf80`):**
  - Local checks PASS: `crates/runtime-package` `cargo fmt --check`, strict Clippy `-D warnings`, `rustdoc -D warnings`, **13/13** tests (incl. 3 new F01/F02 suites); `crates/legacy-import` (`package` 11/11, `raster` 4/4); `crates/engineering-core` (`legacy_quarantine` 28/28).
  - All 7 existing §8 interop fixtures emit **100% byte-for-byte identical** archives and `packageId`s. Added optional `--f01-f02-boundaries` fixture `f01_f02_boundaries_v10_signed_seq1.hmipkg` (`1846 B`, `packageId = 8cf7abe0c24f1026712ca31b05ed2fee078450ebad3fd2ea28860e688a410ef9`, archive SHA-256 `30ec7b88efbc95fb781812509cc2978e8586a4b82cc6f1459b5b1c78a1a1e843`).
- **Pending Legion execution (environment gap):** Private HMI Forge (`92a612d104693800d7119ee4dc0114636b19002f`) and the `hmistudio-api-26` emulator are unavailable in this cloud VM. Focused Kotlin JVM and Android API 26 differential regression tests on the corrected commit (`--f01-f02-boundaries`) must run on the owner's Legion machine and be recorded before final P1 sign-off.
- **Next exact action:** Verify exact-head hosted CI on PR #40, run the focused Legion JVM & Android API 26 differential regression against this exact commit, and complete final independent P1 review. Retain `RUST-05` reservation; keep PR #40 draft; do not merge or start P2.

## REUSE-04 P1 Legion JVM & Android API 26 F01/F02 boundary validation — 2026-11-29

- **Tested revisions:** Rust PR #40 head `de5010ef68b94e3d15c202d4933a53010d82a7e1` vs. pinned private HMI Forge `92a612d104693800d7119ee4dc0114636b19002f` on OpenJDK `21.0.13.1`, Gradle `9.5.0`, and `hmistudio-api-26` emulator (`ro.build.version.sdk=26`, `Build.VERSION.SDK_INT=26`, Android `8.0.0`, `x86_64`). Private harness code remains strictly in the private checkout outside this public repository.
- **Boundary fixture verified identical on both platforms:** Generated via `emit_interop_fixtures --f01-f02-boundaries` -> `f01_f02_boundaries_v10_signed_seq1.hmipkg` (`1846 B`, archive SHA-256 `30ec7b88efbc95fb781812509cc2978e8586a4b82cc6f1459b5b1c78a1a1e843`, admitted `packageId = 8cf7abe0c24f1026712ca31b05ed2fee078450ebad3fd2ea28860e688a410ef9`).
- **Focused validation results (see `docs/RUNTIME_PACKAGES.md` §9):**
  - **Kotlin JVM (`:runtime:jvmTest`, `Reuse04P1InteropTest`):** **4 passed, 0 failed, 0 skipped** (`goldenDifferentialComparisonAgainstKotlinRuntimePackagesBuild`, `jvmPackageAdmissionAcceptsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`, `jvmPackageAdmissionRejectsAllTamperedAndMalformedRustPackages`, `jvmAdmitsAndDecodesF01F02WritePolicyBoundaries`).
  - **Android API 26 (`:runtime-android:connectedDebugAndroidTest`, `Reuse04P1AndroidAdmissionTest`, SDK 26):** **4 passed, 0 failed, 0 skipped** (`verifyRunningOnAndroidApi26`, `androidApi26AdmitsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`, `androidApi26RejectsAllTamperedAndMalformedRustPackages`, `androidApi26AdmitsAndDecodesF01F02WritePolicyBoundaries`).
  - **Decoded Kotlin `WriteCommand` objects asserted on both platforms** (via real `RuntimePackages.read`, `HmiProjectValidator.validate`, fresh test store, trusted synthetic TV1 publisher, and real `PackageAdmission`):
    - `tag-pulse-min`: `MOMENTARY`, `pulseMs=100`, `confirm=false`
    - `tag-pulse-max`: `MOMENTARY`, `pulseMs=5000`, `confirm=true`
    - `tag-sp-i64`: `SETPOINT`, `min=-9007199254740992`, `max=9007199254740994`, `step=2`
    - `tag-sp-f64`: `SETPOINT`, `min=-12.5`, `max=12.5`, `step=0.5`
- **Next exact action:** Verify hosted CI on the final PR #40 head and leave PR #40 in draft for independent sign-off. Retain `RUST-05` reservation; stop before merge or P2.

## REUSE-04 P2 first format-3 decoder slice — 2026-11-29

- **Reconciliation:** Verified HMIStudio `main` contains merged PR #40 (REUSE-04 P1) at `0b05bd99c0eb112f200c87d64e08c57ead8615db`. Inspected open roadmap PR #37 (`automation/roadmap-sync-45706823430`, `9eb1f3a6e032f29aada9deca42ebaf55f7910387`): stale `2026-11-25` REUSE-03 snapshot superseded by `main`; none of its changes were reused. Moved `RUST-05` reservation via `roadmap/claim.py` to `feat/reuse-04-p2-format3-decoder` with scope `["crates/runtime-package/", "docs/RUNTIME_PACKAGES.md"]`.
- **Tested revisions & environment:** HMIStudio `main` `0b05bd99c0eb112f200c87d64e08c57ead8615db` -> `feat/reuse-04-p2-format3-decoder`; private runtime development base `b812bf85d86df7edfa89b335cd00e87efe52a8e0` (P1 baseline `92a612d`) -> private draft PR #58 (`97b5888ad5dcf07795edca0f32f422009bac0cd6`); OpenJDK `21.0.13.1`, Gradle `9.5.0`, `hmistudio-api-26` emulator (`ro.build.version.sdk = 26`, Android `8.0.0`, `x86_64`).
- **Delivered slice (see `docs/RUNTIME_PACKAGES.md` §10):**
  - Public Rust `crates/runtime-package`: deterministic format-3 writer (`build_canonical_signed_package`, `build_canonical_unsigned_package`) over frozen schema v2, `--format3-nested` emitter (`format3_nested_v2_signed_seq1.hmipkg`, SHA-256 `8f2e50cac912a49014cc5a322d89564c1f3e311c49cdc09a39db044dc093aebf`, `packageId = d31b525786144389934829b4659c3412191b6ef45602921f48ab90de8aad28e0`), and `tests/format3.rs` (**15/15 PASS**, `fmt`/`clippy -D warnings`/`rustdoc -D warnings` clean).
  - Private Kotlin runtime (`hmiforge` draft PR #58): explicit format-version dispatch (`1`/`2`/`3`) in `RuntimePackages.read` + fail-closed `CanonicalProjectDecoder` preserving existing archive limits, integrity hashes, Ed25519 trust/sequence admission, and unsigned dev/sim policy.
  - Verified on identical fixture bytes: JVM `:core:jvmTest` **245/245 PASS**, `:runtime:jvmTest` **48/48 PASS** (`Format3PackageDecoderTest` 4/4 + `SignedPackageTrustTest` 15/15); Android API 26 (`hmistudio-api-26`, SDK 26) **4/4 PASS** (`Format3AndroidDecoderTest` 2/2 + `SignedPackagesOnAndroidTest` 2/2).
- **Remaining P2 work (explicitly unsupported in this slice):** Compose `hmi-ui` semantic layout rendering parity, `grid`/`scroll`/`instance` elements, format-3 `LIVE` connections/tags/write policies, bindings/expressions/actions/themes/assets/localization keys, and manual RUST-05 acceptance.
- **Next exact action:** Leave both draft PRs open for independent review and verify exact-head CI on both heads. Retain `RUST-05` reservation; do not merge before independent review.
