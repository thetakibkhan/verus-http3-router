# Architecture overview

Status: Phase 0 baseline. This page summarizes the target architecture defined by the
[PRD](VERIFIED_HTTP3_ROUTER_PRD.md) and the [boss plan](verus-verified-router-plan.md). It does
not claim that the verified kernel exists yet.

## Trust boundary

```text
UDP
  -> TQUIC: QUIC + TLS + QPACK + HTTP/3 events        [unverified by this project]
  -> Thin adapter: ordered (name bytes, value bytes)  [unverified; typed boundary fuzzed, audit pending]
  -> Verus-verified, synchronous kernel:
       K1  HTTP/3 request pseudo-header validation
       K2  percent-decode, canonicalize, validate path
       K3  compile/validate frozen route table
       K4  select highest-priority route, capture params
  -> Typed decision: Route(id, params) | Reject(reason)
  -> Immutable route-ID-to-handler dispatch            [unverified]
  -> Async application handler / HTTP/3 response       [unverified]
```

Everything above the kernel is trusted-but-unverified and is recorded in [TCB.md](../TCB.md).
Only the synchronous kernel is in scope for the P1–P8 proofs (PRD §4).

## Components

- **Kernel** (`crates/verified-router`): synchronous, pure K1–K4 logic. Returns a typed
  decision, never a handler, so no async enters the verified boundary. Target of P1–P8.
- **Adapter** (`crates/tquic-adapter`): lossless translation from TQUIC `Headers` events to
  the kernel's ordered name/value input. Must not decode, reorder, or drop duplicates (PRD Q12).
  The typed boundary has been fuzzed and targeted review/fix rounds have been performed;
  independent US-039 adapter audit and assumption sign-off are still pending, so the adapter
  remains trusted-but-unverified.
- **Demo server** (`examples/http3-server`): loopback TQUIC server plus async dispatch, used to
  demonstrate real HTTP/3 header reception (Phase 0).

## Key invariants (PRD §3)

- K1 sees enough original ordered header data to detect duplicate and misplaced pseudo-headers.
- Path decoding and routing are not duplicated in the adapter or handlers.
- Startup guarantees a well-formed immutable table and a handler for every route ID.
- A verified decision does not by itself prove networking, the adapter, or handlers are correct.

## Phase 0 state

Phase 0 ships workspace scaffolds, a standalone Verus smoke proof, and the loopback HTTP/3
demo. No K1–K4 logic or P1–P8 proof exists yet. See
[Phase 0 verification status](phase0-verification-status.md) for the evidence boundary.
