# Trusted computing base (TCB) — skeleton, Phase 0 baseline

Status: draft. Phase 0 contains only workspace scaffolds, a standalone Verus smoke proof, and a
loopback TQUIC header demo; no kernel logic or P1–P8 proof exists yet. The exemption tables are
empty because no trusted declaration has been added, not because an audit has passed. Every
`external_body`, `assume_specification`, and explicit `assume` added later must be recorded here
with rationale, owner, and review record, or CI fails the change.

## Trusted components (unverified by this project)
- TQUIC, including QUIC, TLS, QPACK decoding, and HTTP/3 stream handling (Ivy-tested, not
  proved for our use).
- The thin TQUIC adapter between TQUIC header events and the kernel input type. It is also
  required to validate full RFC 3986 IPv6/IPvFuture grammar for bracketed IP-literal
  `:authority`/`host` values, because the kernel's `valid_ip_literal` does not. That requirement is
  an **unverified assumption in BLOCKED state** (assumptions log). A typed adapter-boundary
  implementation and its tests now exist on branch `local/t-adapter-evidence` (worktree
  `worktrees/t-adapter-evidence`, not this branch): `crates/tquic-adapter/src/lib.rs` performs an
  owned, order/duplicate/byte-preserving projection, sets `uri_has_authority` true iff an exact
  `:authority` field is present (`host` alone leaves it false), and validates bracketed
  IPv6/IPvFuture grammar with typed `InvalidAuthority`/`InvalidHost` errors, pinned to
  `tquic = "=1.6.0"`. `crates/tquic-adapter/tests/ip_literal.rs` provides 9 adapter-boundary
  integration tests; one offline run
  (`CMAKE=…/cmake cargo test -p tquic-adapter --offline -- --test-threads=1`) passed
  `9 passed; 0 failed`, exit 0, and GPT-6 Luna High reviewed the fix with VERDICT: pass and no
  P0/P1 (`reports/review-task-67-adapter-fix-3.md`). This is adapter-boundary evidence only: no
  real HTTP/3 event/list decode, live pre-kernel path, end-to-end request handling, E07, or kernel
  behavior was exercised, and the kernel does not guarantee the full grammar either. The assumption
  therefore stays BLOCKED pending live-path evidence and the review required by Section 5 item 5.
- Async route-ID-to-handler dispatch and all application handlers and responses.
- Toolchain: Rust compiler, Verus verifier, Z3 solver, pinned per Phase 0.
- Rust standard-library UTF-8 validator: the trusted executable counterpart of the
  `is_valid_utf8` spec predicate; equivalence to the library implementation is not proved.
  Selected RFC 3629 boundary vectors only: `crates/verified-router/tests/utf8_validator_boundary.rs`
  asserts 35 explicit expected-result vectors across nine classes (ASCII; valid 2-/3-/4-byte;
  overlong; surrogate; above U+10FFFF; invalid continuation; truncated) against
  `std::str::from_utf8` on the pinned Rust 1.100.0. One offline run
  (`cargo test -p verified-router --test utf8_validator_boundary --offline -- --test-threads=1`)
  exited 0 with `2 passed; 0 failed`; independently reviewed by GPT-6 Luna High
  (`reports/review-utf8-validator-boundary-evidence-1.md`, which records no date; no P0/P1; the
  reviewer did not rerun it). Coverage
  is not exhaustive (no valid `F1..F3` vector and no valid `E1..EC` sample), general equivalence
  between `std::str::from_utf8` and `is_valid_utf8` remains unproved, and the standard library
  remains trusted.
- The specifications themselves: a proved wrong spec still yields a wrong router, which is
  why E02 requires independent spec sign-off plus adversarial examples.

## Verified boundary
- Synchronous kernel only: K1 header validation, K2 canonicalization, K3 table validation,
  K4 linear matching. In V1, proofs are to cover P1–P8 on the shipped code path under
  documented assumptions. No full-server verification is claimed, and Phase 0 makes no
  P1–P8 claim.

## Proof exemptions (none yet — no trusted declarations added)
| Location | Kind | Rationale | Owner | Review |
|---|---|---|---|---|
| — | — | — | — | — |

Rules: no undocumented `assume`/`external_body`/`assume_specification`; no silent additions;
each entry needs owner plus review record; CI detects unregistered exemptions and blocks.
The count below is a tripwire, not evidence: exemptions: 0, all recorded: yes (vacuous).

## Assumptions log
Status values: `open` = recorded but unclosed; `BLOCKED` = cannot be signed off yet, with the
missing evidence named; `superseded` = retained for history only. A `closed` status is limited to
the cited evidence and review scope; BLOCKED assumptions remain unapproved.

| Date | Assumption | Scope | Owner | Missing validation evidence | Status |
|---|---|---|---|---|---|
| 2026-11-24 | Launch-time shell constraint; no build/test/Verus claim at that moment | whole route | — (not recorded) | — | superseded by the Phase 0 evidence in `.herdsman/verified-http3-router-2026-11-24/reports/t-phase0.md` |
| 2026-11-24 | Phase 0 local checks ran with repo-pinned tools; a clean Ubuntu 24.04 replay from a `git archive` of `e757847dfced9dab426e13f39d25d2a766033b16` passed with canonical sanitized-tree manifest `87721388b91464a82b4ef117ddf9a84935c09c18098d1d2498631015e2ebba70`; hosted workflow run 45646863052 on eedcc026b4b3c450fe247df95e812e620473ee82 succeeded and uploaded proof logs; independent GPT-6 Luna High `review-hosted-phase0-1.md` returned pass with no P0/P1 | whole route | Phase 0 local/hosted verification artifacts are present under `.herdsman/verified-http3-router-2026-11-24/reports/` | Phase 0 evidence closed for its scoped acceptance; this does not close E02 or P1–P8 |
| 2026-11-24 | Executable UTF-8 validation uses the pinned Rust standard-library validator; `is_valid_utf8` models strict RFC 3629 well-formedness but is not proved equivalent to the library implementation | K2 canonicalization; Phase-1 reference spec | K2 implementer | Selected-vector validator test evidence now recorded: `crates/verified-router/tests/utf8_validator_boundary.rs` asserts 35 explicit expected-result vectors across nine RFC 3629 classes against `std::str::from_utf8` on pinned Rust 1.100.0; one offline run exited 0 (`2 passed; 0 failed`); independently reviewed by GPT-6 Luna High (`reports/review-utf8-validator-boundary-evidence-1.md`, which records no date; no P0/P1, no independent rerun). Still missing: an equivalence argument for `std::str::from_utf8` vs `is_valid_utf8`, and any evidence beyond these selected vectors (no valid `F1..F3` vector, no valid `E1..EC` sample; not exhaustive) | **BLOCKED** — selected-vector test evidence and its scoped review exist, but general equivalence is unproved and the standard library remains trusted; sign-off not granted |
| 2026-11-25 | Bracketed IP-literal `:authority`/`host` full RFC 3986 IPv6/IPvFuture grammar is validated by the TQUIC adapter before kernel input; kernel `valid_ip_literal` checks only bracket framing, nonempty interior, and character set (unreserved / sub-delims / `:` / `.`, admitting IPvFuture text such as `[v1.foo]`). Adapter also supplies `uri_has_authority`, true iff an exact `:authority` field is present (`host` alone is false) | K1 header validation; Phase-1 reference spec; PRD Section 5 item 5 | K1 implementer + adapter implementer | Typed-boundary evidence exists on `local/t-adapter-evidence` with 9 integration tests and independent pass review; Task190 E07 separately has reviewed live TQUIC Headers-event projection evidence on `local/t-e07-live-adapter` (`761f95a`), including typed invalid-authority rejection before any kernel call. Neither branch is integrated here. Still missing: integrated live-path proof that the adapter precondition holds for all accepted event/list decode paths, and independent acceptance of that assumption in this TCB | **BLOCKED** — available adapter tests/reviews and separate live event evidence do not yet establish or sign off the integrated kernel precondition. Section 5 item 5 in `docs/formal-specification.md` §12 remains blocked |
