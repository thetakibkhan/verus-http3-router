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
  an **unverified, unreviewed assumption in BLOCKED state** (assumptions log): the adapter does
  not exist yet, no adapter validation evidence is recorded, and no reviewer has confirmed it.
  The kernel does not guarantee the full grammar, and the adapter does not yet guarantee it either.
- Async route-ID-to-handler dispatch and all application handlers and responses.
- Toolchain: Rust compiler, Verus verifier, Z3 solver, pinned per Phase 0.
- Rust standard-library UTF-8 validator: the trusted executable counterpart of the
  `is_valid_utf8` spec predicate; equivalence to the library implementation is not proved.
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
| 2026-11-24 | Executable UTF-8 validation uses the pinned Rust standard-library validator; `is_valid_utf8` models strict RFC 3629 well-formedness but is not proved equivalent to the library implementation | K2 canonicalization; Phase-1 reference spec | K2 implementer | No record of the equivalence argument or of the validator test evidence for the RFC 3629 boundary cases (overlong forms, surrogates, above U+10FFFF) | **BLOCKED** — independent review not performed and not scheduled; sign-off not granted |
| 2026-11-25 | Bracketed IP-literal `:authority`/`host` full RFC 3986 IPv6/IPvFuture grammar is validated by the TQUIC adapter before kernel input; kernel `valid_ip_literal` checks only bracket framing, nonempty interior, and character set (unreserved / sub-delims / `:` / `.`, admitting IPvFuture text such as `[v1.foo]`) | K1 header validation; Phase-1 reference spec; PRD Section 5 item 5 | K1 implementer + adapter implementer | The adapter does not yet exist, so there is no adapter test or conformance evidence showing that grammatically invalid values (e.g. a character-valid but structurally invalid IPv6 literal) are rejected before the kernel sees them; no record shows the adapter preserves this precondition under the pinned TQUIC decode path | **BLOCKED** — sign-off withheld; the assumption has not been reviewed and has not been accepted. Section 5 item 5 in `docs/formal-specification.md` §12 cannot unblock until this evidence exists and an independent reviewer confirms it |
