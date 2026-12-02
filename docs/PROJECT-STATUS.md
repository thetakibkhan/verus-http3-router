# Project status — Verus-verified HTTP/3 router

**Current snapshot:** 2026-12-02 UTC. This is the authoritative project dashboard. The prior
2026-12-01 and 2026-11-28 snapshots are historical and superseded by the current evidence in this
file.

**Goal:** Complete every epic in the approved PRD and technical plan with local task branches,
small Conventional Commits, real verification evidence, and independent review. The reviewed
integration snapshot was published to GitHub `main` on 2026-12-02 by explicit user
authorization; no PR was opened, and incomplete task branches remain local. Do not weaken
proofs, specifications, security guarantees, or release gates.

## Delivery state

- **E01 Phase 0:** Complete; separately authorized publication remains on its task branch and the
  reviewed public baseline is now integrated locally at `2d84c54`.
- **E02 specification:** Narrow independent sign-off is granted only for the listed adversarial
  example corpus; holistic E02 remains open. User-selected proposals for Section 5 items 1–6 are
  only an implementation baseline; they are not approval. Item 7 depends on measured benchmarks.
- **E03 K2:** Open. The mandatory 24-hour differential campaign is incomplete/interrupted; no
  terminal `campaign end status=PASS` exists. Do not treat interim zero mismatches as acceptance.
- **E04/E05 K3/K4:** Open. In the dirty, uncommitted `local/t-k3k4-table-match` worktree,
  Tasks 173/175/178 closed scoped table-well-formedness and recursive API-boundary obligations;
  Task 205's bounded pattern preflight and Task 210's full successful-builder `spec::table_wf`
  proof have passing gates and recorded independent GPT-6 Luna High passes. These are task results,
  not integrated K3/E04 acceptance: the worktree contains mixed task changes and has not been
  replayed into `local/integration`. Task 210 leaves broader P8 public-wrapper, mutation, and full
  K3 acceptance open. Task 211's corrected runner records cwd, a fixed non-secret environment
  allowlist, and source hashes, and the shared wrapper is restored; independent review still
  blocks a fresh mutation-gate run because the contract's unqualified `env` requirement is not met
  by that allowlist. No mutation gate was rerun. Task 217 added both P1 proof-contract chains for
  the public `match_origin` limits path, but they are **UNVERIFIED**: a 2026-12-02 resource preflight
  on 8 cores measured load 3.67/3.10/2.45, `MemTotal=7899464kB` (~7.53 GiB), and
  `MemAvailable=1741828kB` (~1.66 GiB), against a 10 GiB gate, and Verus was not run. K4/P8/E05 stay
  open, and Task 217's worktree is mixed, dirty, uncommitted, and not integrated.
- **E06 K1:** Open. The K1/E02 implementation slice is replayed on `local/integration` through
  `21127f9`; integrated Rust tests pass. Independent review found that K1 accepts bracketed
  non-IP-literal strings unless the blocked adapter precondition is integrated, and that the K1
  Verus file proves selected reference-model examples rather than shipped-source refinement.
  Task 124's accepted-tree replay and shared-lock Verus proof run remain outstanding. This does
  not establish K1 or E06 completion.
- **E07 TQUIC:** Task 190 is an accepted adapter/demo slice, not full E07. Its local commit is
  `761f95a` on `local/t-e07-live-adapter`; it has not been merged. It must follow kernel
  acceptance/integration. Full US-035..039, response/error semantics, TCB sign-off, and applicable
  interop remain open.
- **E08 security/regression:** Partial; comparative routing, mutation, longer fuzz, and integrated
  release evidence remain open.
- **E09 performance:** Open; no reproducible integrated baseline or approved numeric p99 budget.
- **E10 TCB/release:** Open; final integrated-tree TCB scan, release evidence, and sign-off remain.

Only E01 has previously been reported as meeting its epic DoD. No other epic is complete.

## Integration branch and accepted slice

- Clean integration worktree: `/home/takib/Documents/arafat-vai-office/worktrees/integration`.
- Branch: `local/integration`; its initial GitHub `main` snapshot was `0832ab5` on 2026-12-02.
  It includes the normal Task174 merge `2d84c54` and subsequent accepted work.
- E01 Phase 0 plus the reviewed Task174 hygiene/docs baseline were merged normally from
  `local/t-repo-hygiene`. The integration worktree is clean. Internal Herdsman plans stay on the
  original worktrees; the five required Phase 0 evidence files remain tracked in integration.
- After K1/E02 replay, `CMAKE=/home/takib/Documents/arafat-vai-office/worktrees/t-phase0/.phase0-tools/cmake-wheel/cmake/data/bin/cmake CARGO_TARGET_DIR=/tmp/router-integration-target cargo test --locked --offline -j1 --workspace -- --test-threads=1` exited 0: server 1/1, K1 headers 34/34, UTF-8 boundary 2/2, all other test/doctest targets 0 failures. Verus was not run because the latest resource preflight fails.
- Independent review of `75ad11f..21127f9` is complete (GPT-6 Luna High). Findings: P1 kernel
  IP-literal precondition is not integrated; P1 acceptance blocker for shipped-source/general
  refinement proof; P2 stale TCB opening; P2 clarify narrow E02 sign-off versus holistic sign-off.
  No K1/kernel acceptance is claimed. Task 124's accepted-tree replay remains outstanding; E07
  remains outside this branch until K1–K4 dependencies are accepted.
- Phase 0's published branch `local/t-phase0-spike` remains at `05be778`, now an ancestor of
  the published `main`. The current public tree preserves required Phase 0 evidence and excludes
  internal plan files; no history was rewritten.
- Task 210 on `local/t-k3k4-table-match` has these reported passing gates: focused K3 Cargo 24/24;
  full locked/offline Cargo 147 passed across 14 targets (17 compile-fail doctests); Verus table 83
  verified; Verus matcher 172 verified; all exit 0. Its independent review passed for the scoped
  builder invariant. Tasks 173/175/178 and 205 also report scoped passing gates and independent
  passes; Task 205's latest gates are focused Cargo 25/25, full Cargo 156/156, table Verus 83/0,
  and matcher Verus 172/0. These results are from the mixed task worktree and do not establish clean
  integration or full E04/E05 acceptance.
- Task 211's r3 mutation output remains unaccepted: it predates required review and lacks the
  corrected runner metadata. The owned runner/report now capture caller cwd before changing
  directories, a fixed non-secret environment allowlist, source hashes, and exact diagnostic paths;
  the shared `evidence.sh` is restored. `bash -n` and the classifier self-test pass, but no mutation
  gate was rerun. Independent review accepts cwd/hash/path handling and keeps the task blocked on the
  contract's unqualified full-`env` requirement; the allowlist does not satisfy it.
- Task 214's K4 exact limit-outcome slice received a separate GPT-6 Luna High review PASS with no
  P0/P1 findings (Codex task `01a23255-bca8-79a3-880e-2499d3bfe969`). The reviewer confirmed the
  first-failure precedence, same-call public matcher outcome, zero-work claim, and literal-error
  tests. The reviewer ran no tests or Verus; the gate results remain those recorded in the Task 214
  report. Full P8 and the remaining Task 180 obligations stay open.
- Task 208's same-call validation-work composition received an independent GPT-6 Luna High
  **VERDICT: PASS**, no P0/P1 findings (Codex task `01a23264-491d-74a1-aedd-f166b691a9b8`). It
  confirmed validation runs once, counters flow into `MatchWork` on accept/reject, and validation
  rejection has zero matcher work. The reviewer did not run gates or independently verify Task 202's
  source hashes; Task 208's own Verus run remains held. Broader P8, Phase 3 mutation, and
  specification sign-off remain open.
- Task 204's production limits-provenance seam for `match_request_work` received an independent
  GPT-5.6 Luna **PASS**, no P0/P1 findings (Codex task `01a232b3-4162-74f0-b95e-7a6525fc9cd0`). It
  verified the later Task 210 builder/type-invariant path carries `table_wf` into the same-call
  matcher bound using `self.limits`. Review scope excluded the separate public `match_origin` path;
  full K4/P8 acceptance remains open. The task report addendum is committed as `8d1a505` on the
  local task branch. A read-only PRD/spec audit confirmed public `match_origin` is in P8 scope and
  lacks a same-call configured-limits work proof (Codex task `01a232b8-ac5b-74a1-90b1-0006035a66ba`).
  Task 217 owns that gap. On `local/t-k3k4-table-match` it has since added both P1 proof-contract
  chains: P1(1) the configured capture-segment limit, carried through validation and clamp to the
  public table witness; and P1(2) a `best_match_from` match-preservation lemma, with an index
  specialization, an explicit loop invariant, successful-match preconditions, and four resolver
  bridges. Independent GPT-6 Luna High review found no P0/P1 soundness issue in the contract design,
  and a final re-review found no P0/P1 and confirmed the status wording. These contracts are
  **UNVERIFIED**: the latest preflight on 8 cores loaded 3.67/3.10/2.45 with `MemTotal=7899464kB`
  (~7.53 GiB) and `MemAvailable=1741828kB` (~1.66 GiB) against a 10 GiB gate, so Verus was not run.
  The focused Cargo test 2/0 predates the final proof-only edits, and no Cargo rerun covers those
  proof-only edits; full suite and mutation gates remain pending. Task 217's worktree is mixed,
  dirty, uncommitted, and not integrated, so K4/P8/E05 stay open.
- Task 184's K4 division proof received an independent GPT-5.6 Luna review **PASS** with no P0/P1
  findings (Codex task `01a232ae-8ef2-7ce3-b0dc-2a5e06cc0eb0`). The reviewer confirmed the unchanged
  theorem, pinned `lemma_div_is_ordered` use, and Task 184's exact gate evidence (`7 verified, 0
  errors`, exit 0 at `target/evidence/20261130T082705Z-t184-k4-division.log`). Limitation: the
  pre-task snapshot in `/tmp` was unavailable for byte comparison. The proof was already committed
  at `a8a2494`; its review report is now committed separately as `7edc49e` on the same local task
  branch. Task 216 is redundant; the GPT-5.6 Luna fallback prepared a report-only patch in `/tmp`,
  not applied. No fresh Verus run occurred because the current preflight fails. The division proof
  closes only the spec-level arithmetic envelope, not executable P8 or full K4 acceptance.
- **K3 implementation attempt:** CommandCode DeepSeek V4.1 Flash High was stopped after over ten
  minutes of analysis with no source edits. The current spec audit found no normative
  `parse_pattern` definition and leaves lexical marker/percent behavior unspecified. A safe restart
  must preserve existing runtime behavior and report any unresolved semantics; Verus remains
  prohibited while the resource preflight fails.
- **Task 211:** the runner corrections have independent review, with scope/cwd fixes in progress.
  Full environment capture remains unresolved; no mutation gate rerun is permitted before a reviewed
  runner and fresh resource preflight.
- Task 124's contracted K1 accepted-tree replay report is absent at its recorded path, so that
  replay gate is not yet evidenced. The K3/K4 shared worktree remains mixed and uncommitted; do not
  cherry-pick its branch wholesale.
- Task 190 commit `761f95a` is independently reviewed on both standards and spec axes. Its local
  verification was: demo Cargo tests 5/0; adapter Cargo tests 10/0; full workspace tests 15/0;
  locked/offline server build exit 0; clippy with `-D warnings` exit 0; `cargo fmt --check` exit 0;
  aioquic pin self-check exit 0; local aioquic 1.3.0 loopback HTTP/3 probe exit 0. The probe
  observed exact order, duplicate headers, and non-UTF8 `0xff`, plus typed `InvalidAuthority`
  rejection and an H3 stream reset. This is adapter/demo evidence only, with no Verus proof or
  kernel routing integration. See `worktrees/t-e07-live-adapter/reports/task190-e07-live-adapter.md`.

## Current K2 campaign and Verus gate (2026-12-01 evidence)

- Campaign artifact: `worktrees/t-k2/crates/verified-router/fuzz-artifacts/k2-campaign-20261201T101623Z`.
- Seed `424242`, required duration `86400s`. PID `227301` is absent. The log has no terminal
  campaign end/PASS. Its last recorded line is `elapsed=4980.227811125s`, `iters=14928630000`,
  `mismatches=0` (log UTC `1796126629`). The cause of termination is unknown. Status is
  **INCOMPLETE / INTERRUPTED; 24-hour acceptance NOT MET**. All campaign artifacts are preserved;
  do not restart until the reviewed resource preflight passes.
- Latest resource preflight (2026-12-01, K2 evidence; no fresh K2 preflight was taken for this
  snapshot): `MemAvailable=2302412kB` (about `2248MiB`, required at least `4096MiB`),
  `SwapFree=816760kB` (about `797MiB`, required at least `2048MiB`), and
  `Committed_AS=34361084kB` against `CommitLimit=8144032kB`. All three resource gates fail. The
  process list visible in this sandbox contained no verifier. **Do not run shared-lock Verus or
  restart K2** until a fresh preflight passes. The separate 2026-12-02 preflight recorded under
  E04/E05 and K4 is a Task 217 Verus-gate measurement, not K2 campaign evidence.
- The previous official K2 verifier attempt ended in global OOM/SIGKILL after 43m36s with no VC
  summary; it is incomplete evidence, not a proof failure. Its reviewed resource plan remains
  **not ready** until all thresholds pass.

## Remaining kernel proof obligations

- **K1:** Integrate and independently accept a live adapter path satisfying the bracketed
  IP-literal precondition; prove shipped-source refinement rather than only selected reference-model
  examples; complete Task 124's accepted-tree replay and the required P1/P7/P8 proof gates. The
  `TCB.md` opening still describes a Phase-0 skeleton and needs a scoped documentation correction.
- **K2:** Complete shipped-source normalization/canonicalization correspondence, error and
  segment-boundary refinement, and wrapper/API invariant proofs; separately obtain one continuous
  24-hour campaign terminal PASS. The verifier is resource-blocked by the failed preflight above.
- **K3:** The `local/t-k3k4-table-match` task reports include an independently reviewed successful-
  builder `spec::table_wf` proof (Task 210), verified checks on the exact parsed `Pattern`/`Route`
  values (Task 173), recursive API visibility closure (Tasks 175/178), and bounded pattern
  preflight before parsing (Task 205). Their reported Cargo and Verus gates pass. The work remains
  unintegrated because its worktree is mixed and uncommitted. Broader P8 public-wrapper obligations,
  mutation evidence, full E04 acceptance, and independent review of the combined integration tree
  remain open; these scoped task passes do not close K3/E04.
- **K4:** The spec-level `k4_spec_bounds` division lemma is closed by Task 184 (7 verified, 0
  errors; independent review pass). Task 204's production `match_request_work` limits-provenance
  seam and Task 214's exact public limit outcomes also have independent passes. Task 217 has since
  written the P1 proof-contract chains for the public `match_origin` path: P1(1) the configured
  capture-segment limit through validation/clamp to the public table witness, and P1(2) the
  `best_match_from` match-preservation lemma with index specialization, explicit loop invariant,
  successful-match preconditions, and four resolver bridges. Design review is clean
  (GPT-6 Luna High: no P0/P1; final re-review no P0/P1, wording confirmed). Remaining obligations:
  run the Verus proofs for both chains and record exact pinned command, exit code, and VC summary;
  close any VCs the resolver bridges or loop invariant leave unproved; then the executed byte-visit
  and capture-copy accounting across every public path (including the separate `match_origin` path
  outside Task 204 review), Task 208's own validation-work Verus run, the mutation/E05 gate, full P8
  proof on shipped paths, and final specification sign-off. These contracts are unverified: the
  2026-12-02 preflight (8 cores, load 3.67/3.10/2.45, `MemTotal=7899464kB`, `MemAvailable=1741828kB`
  against a 10 GiB gate) blocks Verus. Task 217's worktree is mixed, dirty, uncommitted, and not
  integrated; its focused Cargo 2/0 predates the final proof-only edits with no rerun, and full
  suite/mutation gates are pending. These narrow passes do not establish full K4/E05 acceptance.

Do not report a kernel proof closed from a narrow passing task. Run only one shared-lock Verus
command at a time and retain exact pinned commands, exit codes, and VC summaries.

## Specification decisions

### Determined by the approved PRD

Path-only routing; one decode pass; reject malformed encodings, encoded slash, NUL, and root escape;
case-sensitive matching and strict trailing-slash behavior; nonzero unique route IDs; higher
priority wins and equal-priority same-method overlap fails; valid CONNECT is unsupported and is
never ordinarily routed; limits are immutable after startup; set the p99 budget after measuring a
baseline.

### User decisions for implementation (not Section 5 sign-off)

- Derive `uri_has_authority` from `:authority` presence; `host` alone does not establish URI
  authority.
- Enforce the raw-target byte cap including query bytes and report `TargetBytes`.
- Perform bounded pattern preflight before parsing; limit errors take precedence when the cap is
  exceeded.
- Use the current Section 5 proposals for items 1–6 as a working baseline only. Item 7 remains
  open until benchmark evidence supports a numeric p99 budget.

### Still undefined and blocking holistic E02 sign-off

- Residual-percent handling and exact interactions among doubled separators, encoded backslash,
  query bytes, and dot-segment/slash cases.
- Route ID/priority numeric types and HEAD tie behavior.
- OPTIONS/Allow precedence and ordering, including unknown-path behavior.
- The numeric resource envelope/default justification for all configured limits.
- Numeric p99 target after an integrated baseline is measured.

Do not mark any of these approved without the required specification owner and independent review.

## Shortest critical path and final acceptance

**Working HTTP/3 demonstration:** close K1–K4 kernel proof and replay gates → merge reviewed kernel
changes incrementally into `local/integration`, running integration checks after each merge →
connect the TQUIC event path to kernel routing and handler dispatch → exercise required valid and
invalid requests with the pinned client and retain exact evidence.

**Final PRD acceptance additionally requires:** all P1–P8 proofs on shipped code paths; E02
Section 5 decisions and holistic spec sign-off; K2's uninterrupted 24-hour PASS; required fuzz,
differential, mutation, and interoperability evidence; integrated E09 benchmarks and approved
numeric p99 budget; E10 TCB/security/release evidence on the final tree; reproducible setup/docs;
and independent final review. A local demo alone does not satisfy these gates.

## Historical snapshots

The previous 2026-11-28 contents recorded K2 as live, K3/K4 at Amendment 3, K1 replay pending, and
Task 125 active for the TCB P1. The 2026-12-01 snapshot recorded the interrupted K2 campaign and its
then-current preflight, and still described Task 217 as an in-progress `/tmp`-only patch. Those
statements are historical and must not be used as current status. This dashboard supersedes them;
retain prior detailed task/review reports as immutable evidence and update this dashboard only from
newer verified results.
