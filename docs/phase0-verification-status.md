# Phase 0 verification status

Status: Phase 0 (E01, US-001..US-005) acceptance evidence is complete. This page records what
that evidence covers and, just as importantly, what it does not.

Sources: [PRD](VERIFIED_HTTP3_ROUTER_PRD.md) §6 (E01), [boss plan](verus-verified-router-plan.md)
§7 (Phase 0), and the accepted Phase 0 evidence in
[`t-phase0.md`](../.herdsman/verified-http3-router-2026-11-24/reports/t-phase0.md) and
[`review-hosted-phase0-1.md`](../.herdsman/verified-http3-router-2026-11-24/reports/review-hosted-phase0-1.md).

## Acceptance summary

| Story | Requirement | Evidence |
| --- | --- | --- |
| US-001 | Rust workspace with kernel, adapter, demo | `cargo build`/`test` pass on pinned toolchain |
| US-002 | Pinned Rust/Verus/Z3/TQUIC | `rust-toolchain.toml`, `Cargo.lock`, `scripts/install-verus.sh` |
| US-003 | Verus smoke proof in CI, invalid proof rejected | Hosted run 45646863052 on `eedcc02`; annotation nonblocking |
| US-004 | TQUIC receives an HTTP/3 `Headers` event | `scripts/check-http3-demo.sh`; aioquic 1.3.0, 7 fields in byte order |
| US-005 | Phase 0 evidence and risk log | `t-phase0.md`; independent review verdict pass |

## Pinned toolchain

Rust `1.100.0`; Verus `0.2026.11.22.1ce6a59` at `1ce6a59b`; Z3 `4.16.0`; TQUIC `1.6.0`
(published from `d87a9a072475e381e64bfeb5732f2f505c2c28b7`).

## What the evidence shows

- A clean Ubuntu 24.04 container replay from commit `e757847` passed build, test, Verus
  valid/invalid checks, proof-CI, and the HTTP/3 demo.
- Hosted workflow `Verus smoke proof` succeeded on `eedcc02`, uploading version, valid, and
  invalid proof logs; an independent reviewer returned `VERDICT: pass` with no P0/P1.

## What the smoke proof does not prove

- It does **not** prove P1–P8. It verifies one bounded increment in a standalone release; all
  eight routing properties remain open for later phases (E03–E06).
- It does **not** show production readiness. There is no K1–K4 kernel, no route matching, no
  routing behavior, and no benchmark or performance gate yet.
- It does **not** verify TQUIC, the adapter, dispatch, or handlers; those stay in the TCB.
- It does **not** validate the routing specification; E02 independent sign-off is still pending.

Phase 1 (E02) gates any P1–P8 implementation claim behind independent spec review.
