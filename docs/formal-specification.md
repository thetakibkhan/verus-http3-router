# Phase-1 formal specification — REVIEW-READY PROPOSAL

**Status:** E02 specification sign-off **GRANTED** by independent review (GPT-6 Luna High,
2026-11-26) for a **narrowed example corpus only** — five exact `te` examples, two exact
multi-defect precedence examples, and the one concrete P5 segment-prefix negative. That approval
is limited to the specification and those exact examples: it does **not** establish exhaustive
`te` or defect-precedence coverage, a general P5 theorem, any P1–P8 implementation/theorem claim,
or release readiness, and it does **not** resolve Section 5 items 1–7 or the adapter/UTF-8 TCB
assumptions, which all stay **BLOCKED**. Nothing here is approved evidence of P1–P8, and no
executable kernel is claimed. This document is the behavior contract later phases code and prove
against.

**Task:** t-spec, E02 US-006..US-010 only. The Phase-0 TCB and all prior Herdsman artifacts are
preserved.

**Reference source:** `proofs/routing-spec.rs` contains Verus-only `spec fn` definitions for
`validate_headers`, canonicalization, `to_wire`, segment/pattern matching, captures,
overlap/table validity, allowed-method ordering, `match_spec` over `RequestTarget`, and the
P4/P5/P8 obligation predicates; it contains no executable kernel.

**Verus evidence status (honest):** current-snapshot completed checks are
`serialization_check`, `connect_dispatch_check`, `header_limit_check`, and
`p8_default_envelope_check` (each `1 verified, 0 errors`, exit 0), plus the fresh proof shapes
`diagnostic_match_segments_direct_proof`, `diagnostic_match_segments_reveal_fuel_proof`,
`diagnostic_struct_fields_only_proof`, `ordinary_route_direct_proof`,
`ordinary_valid_header_direct_proof`, `empty_table_origin_not_found_proof`, and the Amendment 21
authority/Host functions `authority_validator_examples`, `malformed_host_header_reject_proof`,
`malformed_authority_header_reject_proof`, `connect_missing_port_reject_proof`, and
`extended_malformed_authority_reject_proof`, plus the Amendment 23 functions
`extended_connect_authority_host_mismatch_proof`,
`extended_connect_authority_host_match_proof`, `ipvfuture_validator_examples`, and the
Amendment 24 exact-snapshot rows `ordinary_https_authority_host_mismatch_proof` and
`ordinary_connect_valid_authority_proof` (each `1 verified, 0 errors`, exit 0). The fresh
ordinary route/header shapes supersede the earlier timed-out ordinary literal-route and
valid-header attempts
(`literal_route_match_check`, `minimal_literal_route_check`,
`decomposed_literal_route_check`, `isolated_literal_route_steps_proof`,
`ordinary_valid_header_check`, `minimal_valid_header_check`,
`decomposed_valid_header_check`, `isolated_valid_header_steps_proof`); those attempts were not
rerun, and their exit-124/600s entries in §14 remain historical failure records. The earlier
empty-table-404 helper-fact attempt (`empty_table_404_check`) remains unverified (exit 124 at
90s), while the fresh empty-table ordinary-origin 404 shape
(`empty_table_origin_not_found_proof`) passes; every adversarial row not individually asserted
in §11 remains **PENDING**/unverified.
`header_check` exited 1 on a compute-recursion error. The earlier canonicalization-only revision
returned `10 verified, 0 errors`, but that is historical. No P1–P8 theorem is proved and no broader
executable example is claimed verified. The separate E02 **specification** sign-off recorded in §15
does not change any Verus evidence status.

---

## 1. Sources and RFC basis

| Source | Used for |
|---|---|
| [RFC 9114](https://www.rfc-editor.org/rfc/rfc9114) §4.1.2 | malformed request definition; H3_MESSAGE_ERROR |
| RFC 9114 §4.2 | HTTP/3 field names MUST be lowercase; uppercase names are malformed; connection-specific fields; TE exception |
| RFC 9114 §4.2.2 | field-section size is uncompressed name + value + 32 bytes per field |
| RFC 9114 §4.3, §4.3.1 | pseudo-headers before regular fields; defined request pseudo-headers; exactly one `:method`, `:scheme`, `:path` (except CONNECT); `:authority`/Host rules |
| RFC 9114 §4.4 | CONNECT form: `:method=CONNECT`; `:scheme` and `:path` omitted; `:authority` host:port |
| [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) §7.1 | request-target forms; CONNECT authority-form; OPTIONS asterisk-form; special forms MUST NOT be used with other methods |
| RFC 9110 §7.2 | Host / `:authority`; Host = uri-host [ ":" port ] |
| RFC 9110 §9.3.2 | HEAD is GET without response content |
| RFC 9110 §9.3.6 | CONNECT authority-form; port required; empty/invalid port rejected |
| RFC 9110 §9.3.7 | OPTIONS `*` applies to the server in general; otherwise to the target resource |
| RFC 9110 §15.5.5 | 404 Not Found |
| RFC 9110 §15.5.6 | 405 Method Not Allowed; Allow field required |
| [RFC 9220](https://www.rfc-editor.org/rfc/rfc9220) §3 | HTTP/3 extended CONNECT adopts RFC 8441 semantics; `:protocol` |
| [RFC 8441](https://www.rfc-editor.org/rfc/rfc8441) §4 | extended CONNECT: `:protocol` single-valued; `:scheme` and `:path` MUST also be present; `:authority` present |
| [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986) §3.2–§3.4 | authority and path/query syntax |
| [RFC 3629](https://www.rfc-editor.org/rfc/rfc3629) | strict UTF-8 well-formedness |

`AGENTS.md` was not present in the t-spec worktree or the searched repository parent; the
contract files above were used instead.

---

## 2. Route grammar (US-006)

### 2.1 Byte-oriented domains

All matching is on byte strings. No Unicode normalization (NFC/NFD) is applied (PRD Q18).
Canonical path segments and route literal segments are `Seq<u8>`. A canonical path is

```text
CanonicalPath { segments: Seq<Seq<u8>>, trailing_slash: bool }
```

with these invariants (P4): every segment is nonempty; no segment equals `.` or `..`; no
segment contains `/`, NUL, CR, LF, or residual `%HH` text; the root is `segments = []`,
`trailing_slash = true`.
`/users` and `/users/` are distinct: the former is `(["users"], false)`, the latter
`(["users"], true)` (PRD Q4).

### 2.2 Patterns

```text
Segment  ::= Literal(bytes) | Param(name) | CatchAll(name)
Pattern  ::= Segment* with an explicit trailing_slash flag
```

- A route pattern contains literal segments, `:param` segments, and at most one terminal
  `*catchall` (PRD Q3, Q19).
- A catch-all MUST be the last segment. It matches zero or more remaining segments.
- Parameter names are unique within a pattern and must be nonempty; names are a leading letter
  or `_`, then token characters.
- Literal segments are nonempty, are valid UTF-8, contain no `/` or NUL, and are not `.` or `..`.
- The trailing-slash flag is explicit; `Pattern { segments: ["users"], trailing_slash: false }`
  is the textual `/users`, and `trailing_slash: true` is `/users/`.
- Matching is case-sensitive (PRD Q4). `/Users` and `/users` are different.

### 2.3 Disallowed patterns (startup errors)

| Pattern | Reason |
|---|---|
| `//a` | empty interior segment |
| `/a/` as a literal without the explicit trailing flag | use the flag; a literal empty segment is invalid |
| `/a/*x/b` | catch-all is not terminal |
| `/*a/*b` | more than one catch-all |
| `/:x/:x` | duplicate parameter name |
| `/:` | empty parameter name |
| `/:9x` | parameter name does not start with a letter or `_` |
| `/%2F` | encoded slash in a pattern literal |
| `/a/../b` | dot segment in a pattern literal |
| any literal containing NUL | forbidden |

### 2.4 Concrete grammar examples

| Pattern | Meaning |
|---|---|
| `/` | root; zero segments; trailing slash true |
| `/users` | literal `users`; no trailing slash |
| `/users/` | literal `users`; trailing slash |
| `/users/:id` | one parameter; `id` captures exactly one nonempty segment |
| `/files/*rest` | terminal catch-all; captures zero or more remaining segments |
| `/files/*rest/` | terminal catch-all with trailing slash; captures zero or more segments and the path has a trailing slash |

---

## 3. Methods, IDs, priorities (US-006; PRD §5 item 3)

### 3.1 Methods

- A method is a nonempty HTTP token, byte-for-byte case-sensitive (RFC 9110 §9.1). Standard
  methods are GET, HEAD, POST, PUT, DELETE, CONNECT, OPTIONS, TRACE, PATCH; other valid tokens
  are accepted as route methods and compared exactly, **except CONNECT**.
- `HEAD` and `OPTIONS` have the special behavior in §7.4; `CONNECT` is never path-routed, and
  `route_wf` rejects a CONNECT route method at startup so no unreachable CONNECT route exists.

### 3.2 Route IDs

- `id: u32`, **nonzero**, unique across the table.
- Duplicate or zero IDs are startup errors (`DuplicateId`, `InvalidId`). No automatic
  reassignment and no silent acceptance (PRD Q14).

### 3.3 Priorities

- `priority: u32`, full range `0..=2^32-1`; higher wins (PRD Q6).
- Two routes with the **same method** and **same priority** whose patterns overlap are a
  startup conflict naming both routes. Equal priority across different methods is allowed.
- Explicit `HEAD` routes take precedence over GET fallback **independent of priority** (PRD
  Q16). Two explicit HEAD matches at equal priority are a conflict; GET is consulted only when
  no explicit HEAD route matches. See §7.4.
- Higher-priority overlaps are allowed and produce exactly one winner under the priority order.
- Status: **BLOCKED** — unresolved; the behavior above is proposed only, not approved. Accountable
  owner and per-item rationale in §12 item 3.

---

## 4. Typed decisions (US-006)

```text
Decision ::=
  Route { route_id: u32, captures: Seq<Capture>, effective_method: Method }
| Options { allowed: Seq<Method> }          // path-specific OPTIONS discovery
| OptionsStar { allowed: Seq<Method> }      // OPTIONS * server-wide discovery
| NotFound                                   // 404
| MethodNotAllowed { allowed: Seq<Method> }  // 405; Allow field required
| MalformedHeader { malformed: HeaderError }
| UnsafePath { unsafe_path: PathError }
| LimitViolation { limit: LimitKind }
| UnsupportedConnect                        // valid CONNECT/extended CONNECT, no tunnel
```

`Capture { name: Seq<u8>, values: Seq<Seq<u8>> }`: a parameter has exactly one value; a catch-all
has zero or more values. `effective_method` is `HEAD` for an explicit HEAD route and `GET` for a
HEAD fallback (§7.4).

Mapping (outside the kernel): 404 → `NotFound`; 405 → `MethodNotAllowed` with `Allow`;
malformed request → HTTP/3 stream error H3_MESSAGE_ERROR (RFC 9114 §4.1.2), optionally after an
HTTP error response; valid CONNECT/extended CONNECT → `UnsupportedConnect`, never a path route;
limit violation → the adapter's documented limit response. The kernel never writes a universal
HTTP 400 body (PRD US-031).

---

## 5. Canonicalization policy (US-007, US-012, US-013; PRD §5 items 1–2)

Reference functions: `split_query`, `decode_once`, `contains_nul`, `has_residual_escape`,
`is_valid_utf8`, `split_on_slash`, `filter_nonempty`, `normalize_from`,
`canonicalize_path_part`, `canonicalize` in `proofs/routing-spec.rs`.

### 5.1 Input and query split

- Input is the raw `:path` value bytes. RFC 9114 §4.3.1 defines `:path` as the path-absolute
  plus an optional `?` query. The router splits at the **first literal `?` (0x3f) before
  decoding**; only the path part is decoded and routed. The query is not decoded, normalized, or
  used for routing. A percent-encoded `?` (`%3F`) is part of the path and becomes a literal `?`
  in a canonical segment.
- For `http`/`https`, `:path` MUST NOT be empty; an empty path is malformed (RFC 9114 §4.3.1).
- `*` is not a path. It is accepted only as `:path` for OPTIONS (RFC 9110 §7.1, §9.3.7); other
  methods with `*` are malformed.
- A literal `#` (0x23) in the raw `:path` value is rejected with `NotOriginForm` before decoding, so a
  fragment delimiter is never routed as path or query data. The check runs on the raw target bytes,
  so a percent-encoded `%23` contains no literal `#` and is not rejected by it; `%23` decodes to a `#`
  byte that remains path data. Verified raw-`#` cases are `/a#fragment` and `/a?x=1#fragment`
  (Amendment 34; §11.1). The concrete `/a%23b` case is **verified as one example** (Amendment 35;
  §11.1): it canonicalizes to one `a#b` segment with `trailing_slash: false`. Its independent review
  (task 47) passed with no P0/P1 (`reports/review-encoded-hash-assembly-1.md`); the six earlier
  failed attempts are retained as history, and no universal `%23` preservation claim or broader
  query/canonicalization theorem is asserted here.

### 5.2 One decoding pass

- Before any decoding, reject the path part when its encoded length exceeds `max_path_bytes`
  (`Limit(PathBytes)`); `decode_once` is therefore bounded by that limit.
- Decode `%HH` exactly once; both hex cases are accepted.
- Reject malformed/truncated escapes → `MalformedEscape`.
- Reject encoded `/` (`%2F`, `%2f`) → `EncodedSlash`.
- Reject encoded `\` (`%5C`, `%5c`) → `EncodedBackslash`.
- Reject encoded NUL (`%00`) and any literal NUL → `Nul`.
- Validate the decoded bytes as strict UTF-8 (no overlong forms, surrogates, or values above
  U+10FFFF) → `InvalidUtf8`. The executable uses the pinned standard-library validator; this is
  an interface assumption recorded in §13/TCB.
- No Unicode normalization.

### 5.3 Residual percent text (PRD §5 item 1) — BLOCKED (unresolved; see §12)

After one decode, if the path contains `%` followed by two hex digits, reject
`ResidualEscape` (a downstream second decode could change meaning). A literal `%` not followed
by two hex digits is data and is allowed. Canonical serialization percent-encodes `%` as `%25`,
`?` as `%3F`, `#` as `%23`, and control bytes, so the canonical wire form is unambiguous.
Canonical segments therefore exclude residual `%HH` text: a segment such as `%2F` is not
canonical because `to_wire` emits `%252F` and one decode leaves the residual `%2F`, which
`canonicalize` rejects. A bare `%` not followed by two hex digits remains allowed and
round-trips through `%25`.

### 5.4 Separators, dot segments, trailing slash (PRD §5 item 2) — BLOCKED (unresolved; see §12)

- Require a leading `/`; otherwise `NotOriginForm` (empty input is `Empty`).
- Collapse repeated `/`: empty interior segments are removed (`//x` → `/x`; `/a//b` → `/a/b`).
- Remove `.` segments.
- Remove `..` by popping the previous segment. If there is no previous segment, reject
  `RootEscape` (`/..`, `/%2e%2e/`).
- Preserve the trailing slash when the raw path ends with `/`, or when the last non-empty
  segment is `.` or `..`. Examples: `/a/.` → `/a/`; `/a/..` → `/`; `/a/../b/` → `/b/`.
- The canonical segment list contains no empty, `.` or `..` segments, no decoded `/`, and no
  residual `%HH` text (the domain in §5.3).
- P4 idempotence: `to_wire` is defined in the reference source, and
  `p4_idempotence_obligation(c, limits)` states
  `canonicalize(to_wire(c), limits) == Ok(c)` under canonical and limit preconditions. The
  residual-escape exclusion is part of `canonical_is_well_formed`, so the former `%2F`
  counterexample is outside the precondition. The theorem is a later-phase obligation; the
  concrete cases in §11 are unverified on this snapshot.

---

## 6. Route-table validity (K3)

`table_wf(t)` (proposed formal predicate in `proofs/routing-spec.rs`) requires:

1. `t.routes.len() <= max_routes`.
2. Every route: nonzero unique ID; valid method token; `pattern_wf`.
3. `pattern_wf`: segment count and byte length within limits; literal segments valid; parameter
   names valid and unique; catch-all terminal and at most one.
4. **No equal-priority conflict**: no pair of routes with the same method and same priority has
   overlapping patterns (`no_conflicts`).
5. Handler completeness is **not** a kernel-table predicate: startup must map every route ID to
   exactly one handler (PRD US-020). The kernel table can be well-formed while the server is
   not; the server must enforce completeness before serving. This is an interface assumption.

**Overlap** is defined structurally: patterns overlap only when their trailing-slash flags
match; a catch-all overlaps any pattern at the same position; two literals overlap only when
byte-equal; a literal overlaps a parameter only when the literal is nonempty; parameters overlap
each other. Higher-priority overlaps are allowed; equal-priority overlaps are rejected.

---

## 7. Linear reference matcher and decisions (US-007, US-022–US-026)

### 7.1 Linear scan

`match_spec(t, method, path)` is a conceptual linear scan over `t.routes`; `best_match` returns
the matching route with the highest priority (first in table order only as a total fallback for
non-well-formed tables; well-formed tables have no equal-priority match). No trie or other
optimized structure is part of the reference semantics.

### 7.2 Capture semantics (P6)

`match_segments` walks the pattern and path in order. A literal consumes one equal segment; a
parameter consumes exactly one nonempty segment and records `(name, [segment])`; a terminal
catch-all records `(name, remaining_segments)` (zero or more) and requires the pattern/path
trailing-slash flags to match. `fill_segments`/`reconstruct` rebuild the path from pattern +
captures: literal values are inserted; a parameter contributes its one value; the catch-all
contributes all remaining values. P6 is the theorem that a successful match reconstructs exactly
the matched canonical path (including trailing-slash semantics).

### 7.3 Ordinary methods

- Highest-priority matching route for the method → `Route` with `effective_method = method`.
- Path matches a route but no route for the method → `MethodNotAllowed { allowed }`.
- No route whose pattern matches the path → `NotFound`.

### 7.4 HEAD (RFC 9110 §9.3.2; PRD Q16)

- If an explicit HEAD route matches, it wins; `effective_method = HEAD`.
- Otherwise, if a GET route matches, reuse it; `effective_method = GET`; the response layer
  suppresses content. Explicit HEAD precedence is independent of priority.
- Otherwise, if the path matches some non-GET route, `MethodNotAllowed`; else `NotFound`.

### 7.5 OPTIONS (RFC 9110 §9.3.7; PRD §5 item 4) — BLOCKED (unresolved; see §12)

- An explicit OPTIONS route matching the path wins (highest priority among OPTIONS routes).
- Otherwise, a known path yields `Options { allowed }`; an unknown path yields `NotFound` (404).
- `allowed` is the deduplicated, **lexicographically byte-sorted** list of methods of routes
  whose patterns match the path, with HEAD added when GET is present. OPTIONS itself is added
  only when an explicit OPTIONS route exists.
- `:path == "*"` yields `OptionsStar { allowed }`, where `allowed` is the deduplicated,
  lexicographically sorted set of methods of all routes, with HEAD added when GET is present.
  An empty table yields `OptionsStar { allowed: [] }`.
- A `*` path for any method other than OPTIONS is malformed (RFC 9110 §7.1).

### 7.6 404 and 405

`NotFound` maps to 404 (RFC 9110 §15.5.5). A known path with no allowed method maps to 405 and
the adapter MUST send an `Allow` field (RFC 9110 §15.5.6) containing `allowed` in the same
deterministic order. Allowed lists contain no duplicates.

---

## 8. Header contract and P7 (K1; RFC 9114/9110)

Input is the ordered decoded field list `Seq<Header { name: Seq<u8>, value: Seq<u8> }>`.
Order and duplicates are preserved; the adapter must not reorder, deduplicate, re-decode, or
select handlers (PRD Q12, US-034). TQUIC owns QUIC/TLS/QPACK and framing; K1 validates the
request-header semantics below and does not claim full HTTP/3 conformance.

### 8.1 Field names and values

- Field names MUST be lowercase; uppercase characters are malformed (RFC 9114 §4.2). The
  HTTP/1.1 spelling `Host` is therefore malformed in HTTP/3; the lowercase field is `host`.
- Field names are tokens (RFC 9110 §5.6.2); pseudo-header names start with `:`.
- Field values use the RFC 9110 §5.5 field-content character set; NUL, CR and LF are malformed
  (RFC 9114 §10.3).
- Connection-specific fields are malformed (RFC 9114 §4.2). `transfer-encoding` MUST NOT be
  used (RFC 9114 §4.1). `te` is allowed only with the value `trailers`.
- Header count and size limits are enforced using the uncompressed size formula
  name + value + 32 bytes per field (RFC 9114 §4.2.2).

Example evidence (Amendments 30–31, 33): `header_count_limit`, `header_section_size_limit`,
`header_name_bytes_limit_check`, and `header_value_bytes_limit_check` verify the concrete
count/name/value/section limit outcomes; `method_bytes_limit_check` in
`proofs/required_method_limit_followup.rs` verifies the concrete over-limit `:method` case
(`:method: GET` with `max_method_bytes: 2` → `Limit(MethodBytes)`; `1 verified, 0 errors`, exit 0,
no timeout); and Amendment 33's `protocol_method_bytes_limit_check` in
`proofs/required_protocol_limit_followup.rs` verifies the concrete over-limit `:protocol` case on an
extended CONNECT (extended CONNECT prefix, `max_method_bytes: 7`, `:protocol: websocket` of length 9
→ `Limit(MethodBytes)`; one run, `1 verified, 0 errors`, exit 0, no timeout). Both limit examples are
concrete single-defect cases, not a universal claim over all over-limit values.

### 8.2 Ordering and uniqueness

- All pseudo-headers MUST appear before regular fields; a pseudo-header after a regular field is
  malformed (RFC 9114 §4.3).
- Only defined request pseudo-headers are allowed: `:method`, `:scheme`, `:path`, `:authority`,
  and `:protocol` only for extended CONNECT. `:status` is response-only; undefined `:` names are
  malformed (RFC 9114 §4.3, §4.3.1).
- Exactly one `:method`, `:scheme`, and `:path` for ordinary requests; `:authority` at most
  once; `host` at most once; `:protocol` at most once.

Example evidence (Amendment 29): `pseudo_missing_method`, `pseudo_missing_path`,
`pseudo_missing_scheme`, `pseudo_duplicate_method`, `pseudo_duplicate_path`,
`pseudo_duplicate_authority`, `pseudo_after_regular`, `pseudo_status_undefined`, and
`pseudo_undefined_name` verify the concrete malformed cases in §11.3. Amendment 30 verifies
duplicate `host` (`duplicate_host_check`) and duplicate `:protocol` (`duplicate_protocol_check`).
Amendment 31's earlier non-http `:authority=a` / `host=b` mismatch result (`AuthorityNotAllowed`,
`non_http_mismatch_not_allowed`) is **superseded** by the Task 110 derived-presence rule: that
conflict is now `AuthorityHostMismatch` (§8.3, §11.3).

### 8.3 Ordinary requests (RFC 9114 §4.3.1)

- `:method` nonempty valid token; `:scheme` nonempty valid scheme; `:path` nonempty and either
  an origin-form path or `*` for OPTIONS.
- If the scheme has a mandatory authority component (`http`/`https`, case-insensitive per
  RFC 3986 scheme rules), the request MUST contain `:authority` or `host`; if present it MUST be
  nonempty; if both are present they MUST have the same value. `:authority` MUST NOT contain
  userinfo for `http`/`https` (RFC 9114 §4.3.1).
- `:authority` and `host` use `uri-host [ ":" port ]` (RFC 9110 §7.2). The model splits the value
  at the first colon outside a bracketed literal: the host is either a nonempty `reg-name`
  (unreserved / sub-delims / valid `%HH`) or a bracketed IP-literal (subject to the adapter
  precondition below); a present port MUST be nonempty digits. Empty host, empty port, non-digit
  port, whitespace, `/`, `@`, and other non-host bytes are malformed. Malformed `:authority`
  yields `MalformedHeader(InvalidAuthority)`; malformed `host` yields
  `MalformedHeader(InvalidHost)`. Empty values keep `EmptyAuthority`; userinfo keeps
  `AuthorityUserinfo`.
- Bracketed IP-literals: the kernel checks bracket framing, a nonempty interior, and the character
  set (unreserved / sub-delims / `:` / `.`, which admits both IPv6 and IPvFuture octets) only; for
  example `[v1.foo]` passes the kernel predicate. The full RFC 3986 IPv6/IPvFuture grammar is an
  explicit adapter precondition, **not** a kernel guarantee (§13 and `TCB.md` assumptions log).
- For a scheme without mandatory authority, `HeaderContext.uri_has_authority` is derived from the
  ordered field list: it is true iff an exact `:authority` field is present in the bounded prefix,
  and `host` alone never sets it (user decision, Task 110). The shipped `validate_headers` derives
  the fact itself via `effective_context`/`derive_header_context` rather than accepting a caller
  bit; the Verus reference model takes the already-derived value as its explicit `HeaderContext`
  parameter, and `p7_derived_context_authority_present_check`/`p7_derived_context_host_only_check`
  connect the two. When the fact is true, a present `:authority` is validated against
  `uri-host [ ":" port ]` and **accepted when valid**; when it is false, a lone `host` is rejected
  with `AuthorityNotAllowed` (RFC 9114 §4.3.1). Only the bracketed IP-literal grammar precondition
  (§13) is an interface assumption; presence derivation and the accept/reject rules are encoded in
  `validate_headers`.
- `:protocol` is absent for ordinary requests; its presence with a non-CONNECT method is
  malformed (RFC 9220 §3).

Example evidence (Amendment 29): `authority_empty`, `authority_userinfo`, `uppercase_field_name`,
`connection_specific_field`, `transfer_encoding_field`, `te_invalid_value`, `te_trailers_valid`,
`field_value_nul`/`field_value_cr`/`field_value_lf`, and `protocol_non_connect` verify the
concrete cases in §11.3. Amendment 30 verifies empty `host` (`empty_host_check`) and
`MissingAuthority` (`http_missing_authority_reject`); its earlier `non_http_authority_not_allowed`
row has been **superseded** by the derived-presence rule in Task 110 (a present non-HTTP
`:authority` is now accepted when valid; see §11.3), while `non_http_host_not_allowed` (host alone)
remains current. Amendment 31 verifies the over-limit `:method` `Limit(MethodBytes)` case
(`method_bytes_limit_check` in `proofs/required_method_limit_followup.rs`); its
`non_http_mismatch_not_allowed` row is likewise **superseded** by Task 110 (a non-HTTP
`:authority=a` / `host=b` conflict is now `AuthorityHostMismatch`). Amendment 33 verifies the
`te` list `trailers, deflate` as `InvalidTe` (`te_list_stepwise_invalid_check` in
`proofs/required_te_list_stepwise.rs`) and the over-limit `:protocol` `Limit(MethodBytes)` case
(`protocol_method_bytes_limit_check` in `proofs/required_protocol_limit_followup.rs`). Task 110 adds
the derived-presence authority-present case (`p7_non_http_authority_present_check`,
`p7_derived_context_authority_present_check`, `p7_derived_context_host_only_check`) and the runtime
regressions `non_http_present_authority_is_validated_and_accepted` and
`non_http_authority_is_derived_from_headers_not_caller`. The earlier TE-list helper
`te_comma_list_invalid_check` remains a historical failed attempt only; its failure is not the
current TE result.

### 8.4 CONNECT (RFC 9114 §4.4; RFC 9110 §9.3.6; RFC 8441 §4)

- Ordinary CONNECT: `:method = CONNECT`; `:scheme` and `:path` omitted; `:authority` present with
  host and nonempty numeric port. Malformed authority syntax is rejected at ingress with
  `InvalidAuthority`; a syntactically valid authority missing its port is `InvalidConnect`. If both
  `:authority` and `host` are present they MUST match (the same `authority_host_compatible` rule as
  ordinary requests); a conflict is `AuthorityHostMismatch`. A valid form yields
  `UnsupportedConnect`; it is never path-routed.
- Extended CONNECT: `:method = CONNECT`; `:protocol` present and single-valued; `:scheme` and
  `:path` also present; `:authority` present and syntactically valid (optional port). Malformed
  authority syntax is rejected at ingress with `InvalidAuthority`; missing required fields or an
  invalid path form is `InvalidExtendedConnect`. If both `:authority` and `host` are present they
  MUST match; a mismatch is `AuthorityHostMismatch` (the same compatibility rule as ordinary
  requests). A valid form yields `UnsupportedConnect`. `:protocol` on a non-CONNECT method is
  malformed.
- The SETTINGS_ENABLE_CONNECT_PROTOCOL negotiation (RFC 9220 §3) is outside the kernel; the
  server's advertisement state is an interface assumption. The kernel rejects all CONNECT
  forms regardless of negotiation.
- CONNECT is not a route method: `route_wf` rejects it, so `match_spec`'s
  `UnsupportedConnect` cannot mask an unreachable table entry.

Example evidence (Amendment 29): `connect_with_scheme`, `connect_with_path`,
`connect_missing_authority`, `extended_connect_valid`, `extended_missing_scheme`, and
`extended_missing_path` verify the concrete cases in §11.3. Amendment 30 verifies the extended
invalid path form (`extended_connect_asterisk_path_reject`) and extended bracketed IP-literal
authority (`extended_connect_ip_literal_authority_valid`).

---

## 9. P1–P8 traceability (US-008)

Statuses are **PENDING** unless noted. Phase 1 supplies statements, not proofs.

| Property | Formal statement (spec functions/theorem) | Implementation target | Planned evidence | Status |
|---|---|---|---|---|
| P1 totality / panic-freedom | `decode_from`, `canonicalize_path_part`, `match_segments`, `match_spec`, and K1 header traversal terminate and return a typed result on represented inputs; no panics/overflow | K1/K2/K3/K4 exec fns | Verus totality proofs; boundary tests | PENDING |
| P2 refinement | `match_exec(t, m, p) == match_spec(t, m, p)` for `table_wf(t)` and canonical `p` | K4 | Verus refinement proof; differential tests | PENDING |
| P3 determinism | `table_wf` includes `no_conflicts`; `best_match` returns a unique maximum for well-formed tables; equal-priority overlap is rejected | K3/K4 | Verus table-invariant/unique-winner proof; startup conflict tests | PENDING |
| P4 canonical containment + idempotence | `canonical_is_well_formed`; `to_wire`; `p4_idempotence_obligation(c, limits)` states `canonicalize(to_wire(c), limits) == Ok(c)` under canonical/limit preconditions | K2 | Verus refinement/idempotence proof; fuzz corpus | Definitions added; no current-snapshot verification; PENDING |
| P5 prefix confinement | `seg_prefix`, `pattern_prefix`, and `p5_confinement_obligation(prefix, pat, path)` state that a prefixed pattern's match implies the path segment prefix | K4 | Verus segment-prefix proof; adversarial tests | Definitions added; verification PENDING |
| P6 parameter soundness | `match_pattern` captures exactly the wildcard positions; `reconstruct(pattern, captures) == path` for every successful match | K4 | Verus capture/reconstruction proof; regression corpus | PENDING |
| P7 header well-formedness | `validate_headers` over ordered `Header` fields with `HeaderContext`; encodes ordering, uniqueness, lowercase names, authority/Host, CONNECT/extended CONNECT, and typed failures | K1 | Verus K1 soundness/completeness proof; header corpus | Defined; verification PENDING |
| P8 bounded work | encoded length checked before decode; `max_method_bytes`; `total_match_ops` includes 4 scans, method collection/insertion-sort with two comparisons per insertion position, `contains_method`/`insert_method` lookup, and up to two per-route method-equality scans under `max_method_bytes`; `work_bound_holds` states the envelope | K1–K4 | Verus loop/arithmetic bounds; limit-edge tests | Predicates added; verification PENDING |

**Boundary:** P1–P8 are statements about the synchronous kernel only. TQUIC, QPACK, TLS, the
adapter, dispatch, handlers, and response/stream-error mapping are outside the proof boundary
(§13).

---

## 10. Numeric bounded-work model (US-008; PRD §5 items 6–7)

### 10.1 Proposed limits (BLOCKED — not approved; see §12 item 6)

| Limit | Proposed default |
|---|---|
| `max_path_bytes` (encoded and decoded) | 8192 |
| `max_path_segments` | 256 |
| `max_segment_bytes` | 2048 |
| `max_headers` | 128 |
| `max_header_name_bytes` | 256 |
| `max_header_value_bytes` | 8192 |
| `max_method_bytes` | 64 |
| `max_header_section_bytes` (uncompressed, name + value + 32/field) | 65536 |
| `max_routes` | 4096 |
| `max_pattern_segments` | 256 |
| `max_pattern_bytes` | 8192 |

These are conservative defaults, validated at startup and immutable at runtime; they are
proposed only. Item 6 in §12 stays **BLOCKED** — no figure is approved, and no value becomes
approved merely because other Section 5 items remain blocked or because E02 specification
sign-off was granted.

### 10.2 Work bounds

- Header traversal: at most `max_headers + 1` fields; total uncompressed size at most
  `max_header_section_bytes`.
- Encoded-path rejection happens before `decode_once`, so decoding is bounded by
  `max_path_bytes`; segment split/normalization is bounded by
  `max_path_bytes + max_path_segments + 1`.
- Linear matcher: one scan is at most `(routes + 1) * (segments + 1)` segment comparisons.
  HEAD may use two best-match scans; OPTIONS/405 may scan for allowed methods. The total
  predicate is
  `total_match_ops = 4 * match_scan_ops + method_sort_ops + method_lookup_ops + method_route_scan_ops`.
- Method collection and insertion-sort ordering are bounded by
  `2 * (max_routes * (max_routes + 1) / 2) * max_method_bytes`, charging both sequence equality
  and lexicographic comparison at each insertion position; both `route_wf` and header validation
  enforce the method-length bound.
- `allowed_methods` then performs two `contains_method` scans and may perform one
  `insert_method` scan; each scanned list element costs up to `max_method_bytes` byte
  comparisons. `method_lookup_ops = 4 * max_routes * max_method_bytes` covers both membership
  scans plus the equality and ordering comparisons of the conditional insertion.
- `best_match_from` performs per-route method equality, and the HEAD fallback can run it twice;
  `method_route_scan_ops = 2 * max_routes * max_method_bytes` charges both scans.
- Default envelope:
  `4*(4096+1)*(256+1) + 2*(4096*4097/2)*64 + 4*4096*64 + 2*4096*64 = 1,079,788,548`
  comparison units.
  `work_bound_holds(t, path)` states the per-table obligation; the arithmetic proof is
  later-phase.
- Table validation: at most `max_routes * (max_routes - 1) / 2` pair checks at startup.

### 10.3 p99 budget (PRD §5 item 7) — BLOCKED

No numeric p99 overhead budget is approved. **Owner:** project owner + independent reviewer.
**Rationale:** US-047 requires reproducible baseline measurements in Phase 5 before a budget can
be agreed; inventing a figure now would violate PRD Q22 and the no-silent-assumption rule.
**Status:** blocked until benchmark evidence exists.

---

## 11. Adversarial and boundary examples (US-009)

Six adversarial classes have fresh current-snapshot proof shapes: an ordinary one-route
literal GET decision (`ordinary_route_direct_proof`, Amendment 17), an ordinary valid
pseudo-header request (`ordinary_valid_header_direct_proof`, Amendment 18), an empty-table
ordinary-origin 404 (`empty_table_origin_not_found_proof`, Amendment 20), authority/Host
syntax outcomes (`authority_validator_examples`, `malformed_host_header_reject_proof`,
`malformed_authority_header_reject_proof`, `connect_missing_port_reject_proof`,
`extended_malformed_authority_reject_proof`, Amendment 21), and extended-CONNECT
authority/Host compatibility plus IPvFuture character-set boundaries
(`extended_connect_authority_host_mismatch_proof`,
`extended_connect_authority_host_match_proof`, `ipvfuture_validator_examples`, Amendment 23),
and exact-snapshot ordinary HTTPS mismatch / ordinary CONNECT header outcomes
(`ordinary_https_authority_host_mismatch_proof`, `ordinary_connect_valid_authority_proof`,
Amendment 24). Their row-level
statuses below are qualified because the proved literals differ slightly from the table inputs.
The empty-table ordinary-origin 404 case has a fresh passing shape (Amendment 20), but the
earlier `empty_table_404_check` helper-fact attempt remains unverified, and every other row that
was not individually asserted remains **PENDING**/unverified on this snapshot; §14 records each
bounded run. The
earlier canonicalization-only revision reported `10 verified, 0 errors`, but that result is
historical and is not claimed for this snapshot.

### 11.1 Path canonicalization

Rows marked Amendment 25 were checked by small-input `by (compute)` example proofs in
`proofs/required_canonicalization_examples.rs`; they are example evidence, not P1–P8 theorem
proofs. Raw-fragment rows are marked Amendment 34 and carry their own evidence note below the
table; the encoded-`%23` row is now a verified concrete example (Amendment 35), with independent
review passed with no P0/P1 (`reports/review-encoded-hash-assembly-1.md`), not a universal result.
Rows marked Amendment 36 were checked by 15 fresh example proofs in
`proofs/required_canonicalization_deferred_examples.rs`, independently accepted by review 53
(`reports/review-e02-canonical-boundary-examples-1.md`); they are concrete examples of the
currently proposed behavior only, not a universal result and not P1/P4 theorem proofs.

| Input `:path` | Expected outcome | Rule | Status |
|---|---|---|---|
| `/a/../b` | `Ok((["b"], false))` | dot-segment removal | Verified (Amendment 25; `c_dotdot_pop_ab`) |
| `/%2e%2e/` | `Err(RootEscape)` | decoded `..` escapes root | Verified (Amendment 25; `c_encoded_dotdot_root_escape`) |
| `//x` | `Ok((["x"], false))` | collapse repeated separators | Verified (Amendment 25; `c_repeated_sep_leading`) |
| `/a//b` | `Ok((["a","b"], false))` | collapse repeated separators | Verified (Amendment 25; `c_repeated_sep_interior`) |
| `/` | `Ok(([], true))` | root | Verified (Amendment 36; `d_root`) |
| `/%2F`, `/%2f` | `Err(EncodedSlash)` | encoded slash | Verified (Amendment 25; `c_encoded_slash_upper`, `c_encoded_slash_lower`) |
| `/%5C`, `/%5c` | `Err(EncodedBackslash)` | encoded backslash | Verified (Amendment 25; `c_encoded_backslash_upper`, `c_encoded_backslash_lower`) |
| `/%` , `/%2`, `/%zz` | `Err(MalformedEscape)` | malformed escape | Verified (Amendment 25; `c_invalid_percent_truncated_1`, `c_invalid_percent_truncated_2`, `c_invalid_percent_nonhex`) |
| `/A/B` | `Ok((["A","B"], false))` | case preserved, not folded | Verified (Amendment 25; `c_mixed_case_preserved`) |
| `/a/b`, `/a/b/` | `Ok((["a","b"], false))`, `Ok((["a","b"], true))` | strict trailing slash | Verified (Amendment 25; `c_strict_trailing_slash`) |
| `/x/../y?/../z` | `Ok((["y"], false))` | query split before decode; dot handling applies to the path only | Verified (Amendment 25; `c_query_dot_interaction`) |
| `/..` | `Err(RootEscape)` | bare root escape | Verified (Amendment 25; `c_root_escape_bare_dotdot`) |
| `/%FF` | `Err(InvalidUtf8)` | invalid UTF-8 | Verified (Amendment 36; `d_invalid_utf8_ff`) |
| `/%C0%AF` | `Err(InvalidUtf8)` | overlong UTF-8 | Verified (Amendment 36; `d_overlong_utf8_c0af`) |
| `/%00` | `Err(Nul)` | NUL | Verified (Amendment 36; `d_nul_escape`) |
| `/%252F` | `Err(ResidualEscape)` | double-encoding safety | Verified (Amendment 25; `c_residual_escape`) |
| `/%25` | `Ok((["%"], false))` | literal percent allowed | Verified (Amendment 36; `d_literal_percent`) |
| `/a?x=1` | `Ok((["a"], false))`; query ignored | query split before decode | Verified (Amendment 36; `d_query_ignored`) |
| `/a%3Fb` | `Ok((["a?b"], false))` | encoded `?` stays in path | Verified (Amendment 36; `d_encoded_question`) |
| `/a/.` | `Ok((["a"], true))` | dot + trailing slash | Verified (Amendment 36; `d_dot_trailing`) |
| `/a/..` | `Ok(([], true))` | dotdot + trailing slash | Verified (Amendment 36; `d_dotdot_trailing`) |
| `/a/../` | `Ok(([], true))` | dotdot + explicit slash | Verified (Amendment 36; `d_dotdot_explicit_slash`) |
| `/a/../b/` | `Ok((["b"], true))` | dotdot + trailing slash | Verified (Amendment 36; `d_dotdot_trailing_segment`) |
| `/a/./b` | `Ok((["a","b"], false))` | dot removal | Verified (Amendment 36; `d_dot_removal`) |
| `/a/%2e%2e/b` | `Ok((["b"], false))` | encoded dotdot | Verified (Amendment 36; `d_encoded_dotdot`) |
| `` (empty) | `Err(Empty)` | empty path | Verified (Amendment 36; `d_empty`) |
| `a` | `Err(NotOriginForm)` | no leading slash | Verified (Amendment 36; `d_non_origin_form`) |
| `/a#fragment` | `Err(NotOriginForm)` | raw `#` fragment delimiter rejected before decode | Verified (Amendment 34; `proofs/required_raw_fragment_followup.rs::raw_fragment_rejected_check`, GREEN: `1 verified, 0 errors`, exit 0, no timeout) |
| `/a?x=1#fragment` | `Err(NotOriginForm)` | raw `#` after `?` also rejected before decode | Verified (Amendment 34; `raw_fragment_rejected_check`, same run: `1 verified, 0 errors`, exit 0, no timeout) |
| `/a%23b` | `Ok((["a#b"], false))` | encoded `%23` is path data, `#` preserved | Verified (Amendment 35; `proofs/required_encoded_hash_assembly.rs::encoded_hash_assembly_check`, one run: `1 verified, 0 errors`, exit 0, 3 s, no timeout; independent review passed: `reports/review-encoded-hash-assembly-1.md`, no P0/P1) |
| oversized path/segment/count | `Err(Limit(...))` | numeric limits | PENDING |

Amendment 34 raw-`#` and Amendment 35 encoded-`%23` evidence — read the two kinds separately:

- **Raw `#` rejection (verified).** `proofs/required_raw_fragment_followup.rs::raw_fragment_rejected_check`
  asserts both `/a#fragment` and `/a?x=1#fragment` canonicalize to `Err(PathError::NotOriginForm)`
  on the raw-before-decode check. One selected run: RED on the unchanged model was exit 1,
  `0 verified, 1 errors` (both assertions failed); after the single model branch was added, GREEN on
  the same function was `1 verified, 0 errors`, exit **0**, 2 s, no timeout. Supporting facts in the
  same function: `find_q("/a#fragment", 0) == 11`, `find_q("/a?x=1#fragment", 0) == 2`, and
  `contains_byte(raw, b'#')` for both. This covers only these two inputs; no universal claim.
- **Encoded `%23` preservation (verified as one concrete example; Amendment 35).**
  `proofs/required_encoded_hash_assembly.rs::encoded_hash_assembly_check` proves
  `canonicalize("/a%23b", default_limits()) == Ok(CanonicalPath { segments: seq![b"a#b"], trailing_slash: false })`.
  One selected run with the pinned Phase-0 toolchain, one thread, and a 90s cap returned
  `1 verified, 0 errors`, exit **0**, 3 s, no timeout, and no retry
  (`reports/encoded-hash-assembly.md`). This is one concrete input only; it is not a universal
  `%23` preservation claim or a canonicalization theorem. Independent review (task 47,
  `reports/review-encoded-hash-assembly-1.md`) returned **pass** with no P0/P1.
- **Historical `%23` attempts (not current failures; not retried; retained for provenance).**
  Six earlier selected attempts failed without a passing verdict, all on the pinned Phase-0
  toolchain with a 90s cap and no timeout:
  `proofs/required_raw_fragment_followup.rs::encoded_hash_preserved_check` (`resource limit (rlimit)
  exceeded`, exit 1, `0 verified, 1 errors`, 22 s); `proofs/required_encoded_hash_followup.rs::encoded_hash_path_data_check`
  (`assert_by_compute` exceeded maximum recursion depth, exit 1); `proofs/required_encoded_hash_stepwise.rs::encoded_hash_path_data_stepwise_check`
  (two stage assertions failed, exit 1, `0 verified, 1 errors`); `proofs/required_encoded_hash_facts.rs::encoded_hash_facts_check`
  (illegal `reveal_with_fuel` on the non-recursive `utf8_len_at`, exit 1); `proofs/required_encoded_hash_valid_fuel.rs::encoded_hash_valid_fuel_check`
  (two `by (compute)` subrange facts failed, exit 1, `0 verified, 1 errors`); and
  `proofs/required_encoded_hash_split_facts.rs::encoded_hash_split_facts_check` (the
  `canonicalize_path_part` assembly failed, exit 1, `0 verified, 1 errors`). These are superseded
  as evidence by the passing assembly example above and must not be read as current failures or
  retries.

### 11.2 Matching, methods, and table validity

Rows marked Amendment 26 are fresh selected example proofs in
`proofs/required_routing_examples.rs`; they are example evidence, not P1–P8 theorem proofs. P5 is
not proven as a general theorem. Amendment 27's two failed method/OPTIONS first attempts are
preserved as history; Amendment 28's fresh stepwise follow-up verifies the method-independence and
explicit-OPTIONS rows. Amendment 37 marks only the five Task 52 route-table boundary examples (zero
and duplicate IDs, priority endpoints, equal-priority explicit-HEAD conflict, and 405 `Allow`
ordering) as concrete example-verified; they are example evidence from
`proofs/required_table_decision_deferred_examples.rs`, not P2/P3 theorem proofs and not a general
table/priority/405 result.

| Request / table | Expected outcome | Rule | Status |
|---|---|---|---|
| `GET /users` vs route `GET /users` | `Route`, empty captures, effective GET | literal match | Fresh shape verified (Amendment 17; literal segment `a`, not `/users`) |
| `GET /users` vs route `GET /Users` | `NotFound` | case-sensitive | Verified (Amendment 26; `literal_case_sensitivity_check`; request `/Users` vs literal `/users`) |
| `GET /users` vs route `GET /users/` | `NotFound` | strict trailing slash | Verified (Amendment 26; `strict_trailing_slash_check`) |
| `GET /users/` vs route `GET /users/` | `Route` | strict trailing slash | Verified (Amendment 26; `strict_trailing_slash_check`) |
| `GET /a/b` vs route `GET /a/:x` | `Route`, capture `x=b` | one nonempty segment | Verified (Amendment 26; `param_catchall_decision_check`, `capture_reconstruction_check`, `higher_priority_winner_check`) |
| `GET /a` vs route `GET /a/:x` | `NotFound` | parameter needs one segment | Verified (Amendment 26; `param_catchall_decision_check`, `capture_reconstruction_check`) |
| `GET /files` vs route `GET /files/*rest` (trailing false) | `Route`, capture `rest=[]`; reconstructs `/files` | empty catch-all | Verified (Amendment 26; `param_catchall_decision_check`, `capture_reconstruction_check`) |
| `GET /files/` vs route `GET /files/*rest` (trailing false) | `NotFound` | trailing flag differs | Verified at full `match_spec` (Amendment 27; `catchall_trailing_flag_mismatch_check`: `match_pattern` returns `None` and `match_spec` returns `Decision::NotFound`). One concrete example, not a general trailing-mismatch theorem. |
| `GET /files/a` vs the same route | `Route`, capture `rest=["a"]`; reconstructs `/files/a` | catch-all tail | Verified (Amendment 26; `catchall_tail_decision_reconstruct_check`; full decision plus reconstruction) |
| `GET /api/users2` vs route `GET /api/users` | `NotFound` | segment prefix, not string prefix (P5) | Concrete negative verified (Amendment 26; `segment_prefix_not_string_prefix_check`); P5 is not proven as a general theorem. |
| `GET /a/b` with `GET /a/:x` p10 and `GET /a/b` p5 | route with p10 wins | higher priority | Verified (Amendment 26; `higher_priority_winner_check`) |
| `GET /a/b` with `GET /a/:x` p10 and `GET /a/b` p10 | startup conflict, both named | equal-priority overlap | Verified (Amendment 26; `overlap_and_conflict_check`; `patterns_overlap`/`conflict`/`!no_conflicts`/`!table_wf`) |
| `GET /a/b` with `GET /a/:x` p0 and `GET /a/b` p4294967295 | max-`u32`-priority route wins | higher priority over the full `u32` range | Verified as one example (Amendment 37; `max_priority_ordering_check`: routes at priorities `0` and `4294967295`, lowest listed first; `best_match` and `match_spec` select the max-priority route). Endpoints only, not a proof over every priority value. |
| `HEAD /a` with two explicit `HEAD /a` routes at equal priority | startup conflict; table not well formed | equal-priority explicit-HEAD conflict | Verified as one example (Amendment 37; `equal_priority_explicit_head_conflict_check`: `patterns_overlap`, `conflict`, `!no_conflicts`, `!table_wf`). |
| one route with `id = 0` | startup error; route/table not well formed | nonzero ID (§3.2) | Verified as one example (Amendment 37; `zero_route_id_rejected_check`: `!route_wf`, `!table_wf`). |
| two routes sharing `id = 7` with different patterns | startup error; table not well formed | unique ID (§3.2) | Verified as one example (Amendment 37; `duplicate_route_id_rejected_check`: `!table_wf`; patterns differ so overlap is not the rejection reason). |
| `GET /a` and `POST /a` p10 | `no_conflicts`; each method selects its own route | different-method conflict freedom and selection (example only; `route_wf`/`table_wf` not asserted) | Verified (Amendment 28; `method_pair_conflict_freedom_check`, `method_pair_selection_check`: `no_conflicts`, per-method `best_match`, exact GET/POST `Decision::Route` outcomes). Examples only. |
| `HEAD /a` with only `GET /a` | `Route`, effective GET | HEAD fallback | Verified (Amendment 26; `head_get_fallback_check`) |
| `HEAD /a` with `HEAD /a` p1 and `GET /a` p100 | explicit HEAD route wins | explicit HEAD precedence | Verified (Amendment 26; `explicit_head_precedence_check`) |
| `POST /a` only; `HEAD /a` | `MethodNotAllowed { allowed: ["POST"] }` | 405 + Allow | Verified (Amendment 26; `method_not_allowed_405_check`) |
| `GET /a` only; `POST /a` | `MethodNotAllowed { allowed: ["GET","HEAD"] }` | 405; HEAD implied | Verified (Amendment 26; `method_not_allowed_405_check`) |
| `PUT /a` with `POST /a`, `GET /a`, `DELETE /a` (table order POST, GET, DELETE) | `MethodNotAllowed { allowed: ["DELETE","GET","HEAD","POST"] }` | 405 `Allow` is lexicographically byte-sorted with HEAD implied by GET | Verified as one example (Amendment 37; `method_not_allowed_ordering_check`). Demonstrates ordering and HEAD insertion; duplicate-route-method deduplication is not exercised. |
| `GET /a` only; `OPTIONS /a` | `Options { allowed: ["GET","HEAD"] }` | discovery | Verified (Amendment 26; `options_discovery_order_check`; discovery contrast re-verified by Amendment 28 `options_discovery_contrast_check`) |
| explicit `OPTIONS /a` + `GET /a` | explicit OPTIONS `Route` | explicit precedence | Verified (Amendment 28; `explicit_options_route_win_check`: explicit OPTIONS route wins over the higher-priority GET route; `Decision::Route` route 1, empty captures, effective OPTIONS). Examples only. |
| `OPTIONS /unknown` | `NotFound` (404) | unknown path | Verified (Amendment 26; `unknown_path_404_check`) |
| `OPTIONS *` | `OptionsStar { allowed: all methods, HEAD if GET }` | server-wide | Verified (Amendment 26; `options_star_server_wide_check`) |
| `GET *` | `MalformedHeader(InvalidPath)` | asterisk only for OPTIONS | Verified (Amendment 26; `star_target_boundary_check`) |
| unknown path | `NotFound` (404) | no path match | Verified (Amendment 26; `unknown_path_404_check`) |
| empty table, ordinary request | `NotFound` | no routes | Fresh shape verified (Amendment 20; empty `Table`, ordinary GET `/a` origin path); also `unknown_path_404_check` |
| empty table, `OPTIONS *` | `OptionsStar { allowed: [] }` | proposed empty-table policy | Verified (Amendment 26; `star_target_boundary_check`) |

### 11.3 Headers and CONNECT

| Header list / request | Expected outcome | Rule | Status |
|---|---|---|---|
| ordinary `:method=GET`, `:scheme=https`, `:path=/a`, `:authority=example.com` | valid; then route | RFC 9114 §4.3.1 | Fresh shape verified (Amendment 18; path `/`, authority `a`, not `/a`/`example.com`) |
| missing `:method` | `MalformedHeader(MissingPseudo)` | mandatory pseudo | Verified (Amendment 29; `pseudo_missing_method`) |
| missing `:path` | `MalformedHeader(MissingPseudo)` | mandatory pseudo | Verified (Amendment 29; `pseudo_missing_path`) |
| missing `:scheme` | `MalformedHeader(MissingPseudo)` | mandatory pseudo | Verified (Amendment 29; `pseudo_missing_scheme`) |
| duplicate `:method` | `MalformedHeader(DuplicatePseudo)` | uniqueness | Verified (Amendment 29; `pseudo_duplicate_method`) |
| duplicate `:path` | `MalformedHeader(DuplicatePseudo)` | uniqueness | Verified (Amendment 29; `pseudo_duplicate_path`) |
| duplicate `:authority` | `MalformedHeader(DuplicatePseudo)` | uniqueness | Verified (Amendment 29; `pseudo_duplicate_authority`) |
| duplicate `:protocol` | `MalformedHeader(DuplicatePseudo)` | uniqueness | Verified (Amendment 30; `duplicate_protocol_check`) |
| `:path` after a regular field | `MalformedHeader(PseudoAfterRegular)` | pseudo before regular | Verified (Amendment 29; `pseudo_after_regular`) |
| uppercase field name (`Host`) | `MalformedHeader(UppercaseFieldName)` | RFC 9114 §4.2 | Verified (Amendment 29; `uppercase_field_name`) |
| `:authority` empty | `MalformedHeader(EmptyAuthority)` | nonempty | Verified (Amendment 29; `authority_empty`) |
| `:authority=bad host` | `MalformedHeader(InvalidAuthority)` | no whitespace in uri-host | Fresh shape verified (Amendment 21; `malformed_authority_header_reject_proof`) |
| `:authority=:443` | `MalformedHeader(InvalidAuthority)` | nonempty host required | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| `:authority=a:` | `MalformedHeader(InvalidAuthority)` | present port must be nonempty digits | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| `:authority=a:4x` | `MalformedHeader(InvalidAuthority)` | port digits only | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| `:authority=a:443` | valid authority | uri-host + numeric port boundary | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| `:authority=[::1]:443` | valid authority | bracketed IP-literal + numeric port boundary | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| `host=bad host` | `MalformedHeader(InvalidHost)` | no whitespace in uri-host | Fresh shape verified (Amendment 21; `malformed_host_header_reject_proof`) |
| `host=a:` / `host=a:4x` | `MalformedHeader(InvalidHost)` | present port must be nonempty digits | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| duplicate `host` | `MalformedHeader(DuplicateHost)` | at most one `host` | Verified (Amendment 30; `duplicate_host_check`) |
| empty `host` | `MalformedHeader(EmptyAuthority)` | nonempty | Verified (Amendment 30; `empty_host_check`) |
| `:authority` and lowercase `host` differ | `MalformedHeader(AuthorityHostMismatch)` | same value | Fresh exact-snapshot shape verified (Amendment 24; ordinary HTTPS `:authority=good.example` vs `host=evil.example`, `ordinary_https_authority_host_mismatch_proof`) |
| `:authority=user@example.com` | `MalformedHeader(AuthorityUserinfo)` | no userinfo for http/https | Verified (Amendment 29; `authority_userinfo`) |
| `ftp` with an exact `:authority` present and valid (`:authority=a`) | `HeaderResult::Ok(ValidRequest { scheme: ftp, authority: Some(a) })` | `uri_has_authority` derives true from presence, so a present `:authority` is validated and accepted when valid | Verified (Task 110; `p7_non_http_authority_present_check`, `p7_derived_context_authority_present_check`; runtime `non_http_present_authority_is_validated_and_accepted`, `non_http_authority_is_derived_from_headers_not_caller`) |
| `ftp` with an exact `:authority` present but malformed (`:authority=bad host`) | `MalformedHeader(InvalidAuthority)` | derived presence establishes validation, and uri-host syntax is still enforced | Verified (Task 110; runtime `non_http_present_authority_is_validated_and_accepted`) |
| `ftp` with no `:authority` (host alone) | `MalformedHeader(AuthorityNotAllowed)` | `host` alone never derives authority, so the target disclaims one | Verified (Amendment 30; `non_http_host_not_allowed`; Task 110 `p7_non_http_host_alone_check`, `p7_derived_context_host_only_check`) |
| `ftp` with an exact `:authority=a` and `host=b` (conflict) | `MalformedHeader(AuthorityHostMismatch)` | derived presence makes the ordinary authority/Host compatibility rule apply, so differing values are a mismatch | Supersedes the earlier `non_http_mismatch_not_allowed` row under the Task 110 derived-presence rule; runtime `non_http_scheme_rejects_authority_and_host` |
| ordinary `http`/`https` with neither `:authority` nor `host` | `MalformedHeader(MissingAuthority)` | mandatory authority | Verified (Amendment 30; `http_missing_authority_reject`) |
| `:status` in a request | `MalformedHeader(UndefinedPseudo)` | response pseudo in request | Verified (Amendment 29; `pseudo_status_undefined`) |
| undefined `:foo` | `MalformedHeader(UndefinedPseudo)` | undefined pseudo | Verified (Amendment 29; `pseudo_undefined_name`) |
| `connection: keep-alive` | `MalformedHeader(ConnectionSpecific)` | RFC 9114 §4.2 | Verified (Amendment 29; `connection_specific_field`) |
| `transfer-encoding: chunked` | `MalformedHeader(ConnectionSpecific)` | RFC 9114 §4.1 | Verified (Amendment 29; `transfer_encoding_field`) |
| `te: gzip` | `MalformedHeader(InvalidTe)` | only `trailers` | Verified (Amendment 29; `te_invalid_value`) |
| `te: trailers` | valid | RFC 9114 §4.2 | Verified (Amendment 29; `te_trailers_valid`) |
| `te: trailers, deflate` (list) | `MalformedHeader(InvalidTe)` | value must be exactly `trailers`; a comma list is a syntactically valid field value but not the literal `trailers` | Verified (Amendment 33; `proofs/required_te_list_stepwise.rs::te_list_stepwise_invalid_check`; five-header ordinary request; `1 verified, 0 errors`, exit 0, no timeout). Example evidence only; single-defect input, no multi-defect precedence claimed. |
| `te: trailers;q=1` (parameterized value) | `MalformedHeader(InvalidTe)` | value must be exactly `trailers`; `trailers;q=1` is a syntactically valid field value but not the literal `trailers` | Verified as one concrete example (Amendment 38; `proofs/required_e02_header_precedence_examples.rs::te_trailers_parameterized_invalid_check`; five-header ordinary request; Task 58 report `reports/e02-header-precedence-examples.md`; one selected run, `1 verified, 0 errors`, exit 0, no timeout, no retry; independent review `reports/review-e02-header-precedence-examples-1.md` pass, no P0/P1). Example only; other parameterized `te` values are not exhaustively verified and no universal `te` claim is made. |
| `te: deflate` (other non-`trailers` token) | `MalformedHeader(InvalidTe)` | value must be exactly `trailers`; bare `deflate` is a syntactically valid field value but not the literal `trailers` | Verified as one concrete example (Amendment 38; `proofs/required_e02_header_precedence_examples.rs::te_deflate_value_invalid_check`; five-header ordinary request; Task 58 report; one selected run, `1 verified, 0 errors`, exit 0, no timeout, no retry; independent review `reports/review-e02-header-precedence-examples-1.md` pass, no P0/P1). Example only; other non-`trailers` `te` values are not exhaustively verified and no universal `te` claim is made. |
| field value containing NUL/CR/LF | `MalformedHeader(InvalidFieldValue)` | RFC 9114 §10.3 | Verified (Amendment 29; `field_value_nul`, `field_value_cr`, `field_value_lf`) |
| ordinary CONNECT: `:method=CONNECT`, `:authority=example.com:443`, no `:scheme`/`:path` | `HeaderResult::Ok(ValidRequest { method: CONNECT, scheme: None, path: Connect, authority: Some(example.com:443), protocol: None })`; match dispatch separate | RFC 9114 §4.4 | Fresh exact-snapshot header shape verified (Amendment 24; `ordinary_connect_valid_authority_proof`); dispatch not claimed here |
| CONNECT with `:scheme` or `:path` | `MalformedHeader(InvalidConnect)` | CONNECT form | Verified (Amendment 29; `connect_with_scheme`, `connect_with_path`) |
| CONNECT missing `:authority` | `MalformedHeader(InvalidConnect)` | CONNECT form | Verified (Amendment 29; `connect_missing_authority`) |
| CONNECT authority missing port (`a`) | `MalformedHeader(InvalidConnect)` | port required | Fresh shape verified (Amendment 21; `connect_missing_port_reject_proof`) |
| ordinary CONNECT `:authority=a:443`, `host=b` | `MalformedHeader(AuthorityHostMismatch)` | ordinary CONNECT applies the same authority/Host compatibility rule | Verified (Task 110 amendment; `p7_connect_authority_host_conflict_check`; runtime `ordinary_connect_authority_and_host_must_match`) |
| ordinary CONNECT `:authority=a:443`, `host=a:443` | `HeaderResult::Ok(ValidRequest { PathForm::Connect })` | matching `host` does not over-reject | Verified (Task 110 amendment; `p7_connect_authority_host_match_check`; runtime `ordinary_connect_authority_and_host_must_match`) |
| CONNECT authority with empty/non-digit port (`a:`, `a:4x`) | `MalformedHeader(InvalidAuthority)` | malformed port syntax | Fresh validator verified (Amendment 21; `authority_validator_examples`) |
| extended CONNECT: `:method=CONNECT`, `:protocol=websocket`, `:scheme=https`, `:path=/chat`, `:authority=server.example.com` | `HeaderResult::Ok(ValidRequest { PathForm::Origin, protocol: Some(websocket) })`; match dispatch separate | RFC 9220 §3 / RFC 8441 §4 | Verified header shape (Amendment 29; `extended_connect_valid`); dispatch not claimed here |
| extended CONNECT missing `:scheme` or `:path` | `MalformedHeader(InvalidExtendedConnect)` | RFC 8441 §4 | Verified (Amendment 29; `extended_missing_scheme`, `extended_missing_path`) |
| extended CONNECT invalid path form (`:path=*`) | `MalformedHeader(InvalidExtendedConnect)` | invalid extended path form | Verified (Amendment 30; `extended_connect_asterisk_path_reject`) |
| extended CONNECT `:authority=[::1]:443` | `HeaderResult::Ok(ValidRequest { PathForm::Origin, protocol: Some(websocket) })`; match dispatch separate | bracketed IP-literal authority | Verified header shape (Amendment 30; `extended_connect_ip_literal_authority_valid`); dispatch not claimed here |
| extended CONNECT with `:authority=bad host` | `MalformedHeader(InvalidAuthority)` | authority syntax | Fresh shape verified (Amendment 21; `extended_malformed_authority_reject_proof`) |
| extended CONNECT `:authority=good.example`, `host=evil.example` | `MalformedHeader(AuthorityHostMismatch)` | authority/Host compatibility | Fresh shape verified (Amendment 23; `extended_connect_authority_host_mismatch_proof`) |
| extended CONNECT `:authority=good.example`, `host=good.example` | valid form; `UnsupportedConnect` | matched boundary | Fresh shape verified (Amendment 23; `extended_connect_authority_host_match_proof`) |
| `:authority=[v1.foo]` / `[v1.foo]:443` | valid authority | IPvFuture character-set boundary | Fresh shape verified (Amendment 23; `ipvfuture_validator_examples`) |
| `:protocol` with a non-CONNECT method | `MalformedHeader(InvalidProtocol)` | RFC 9220 §3 | Verified (Amendment 29; `protocol_non_connect`) |
| over `max_headers` or section size | `MalformedHeader(Limit(...))` | numeric limits | Verified (Amendment 29; `header_count_limit`, `header_section_size_limit`) |
| over `max_header_name_bytes` | `MalformedHeader(Limit(HeaderNameBytes))` | numeric limits | Verified (Amendment 30; `header_name_bytes_limit_check`) |
| over `max_header_value_bytes` | `MalformedHeader(Limit(HeaderValueBytes))` | numeric limits | Verified (Amendment 30; `header_value_bytes_limit_check`) |
| over `max_method_bytes` for `:method` | `MalformedHeader(Limit(MethodBytes))` | numeric limits | Verified (Amendment 31; `proofs/required_method_limit_followup.rs::method_bytes_limit_check`; concrete `:method: GET` with `max_method_bytes: 2`; `1 verified, 0 errors`, exit 0, no timeout). Example evidence only. |
| over `max_method_bytes` for `:protocol` (extended CONNECT) | `MalformedHeader(Limit(MethodBytes))` | numeric limits | Verified (Amendment 33; `proofs/required_protocol_limit_followup.rs::protocol_method_bytes_limit_check`; extended CONNECT with `max_method_bytes: 7`, `:protocol: websocket` (length 9) → `Limit(MethodBytes)`; one run, `1 verified, 0 errors`, exit 0, no timeout). Example evidence only; single-defect input, no multi-defect precedence claimed. |
| two independent per-header defects: uppercase `Host` at index 0, `connection: keep-alive` at index 1 | `MalformedHeader(UppercaseFieldName)` — the index-0 lowercase gate fires first; the index-1 `ConnectionSpecific` is reached only from a fresh state | earliest field index in the traversal order governs among per-header defects (`validate_headers_from` finishes one header before visiting the next) | Verified as one concrete example (Amendment 38; `proofs/required_e02_header_precedence_examples.rs::multi_defect_first_error_follows_traversal_check`; Task 58 report; one selected run, `1 verified, 0 errors`, exit 0, no timeout, no retry; independent review `reports/review-e02-header-precedence-examples-1.md` pass, no P0/P1). One defect-pair instance only; other pairings and orderings are not exhaustively verified and no universal precedence claim is made. |
| per-header defect vs final request validation: `x: y` only, and `connection: keep-alive` only | list A `x: y` → `MalformedHeader(MissingPseudo)`; list B `connection: keep-alive` → `MalformedHeader(ConnectionSpecific)` | any per-header scan error aborts before `finalize_headers`, so a scan-time defect precedes a finalization outcome | Verified as one concrete example (Amendment 38; `proofs/required_e02_header_precedence_examples.rs::multi_defect_per_header_before_finalize_check`; Task 58 report; one selected run, `1 verified, 0 errors`, exit 0, no timeout, no retry; independent review `reports/review-e02-header-precedence-examples-1.md` pass, no P0/P1). One concrete instance of each rule only; other defect combinations and other finalization outcomes are not exhaustively verified and no universal precedence claim is made. |

Still PENDING/unverified (must not be read as checked):

- `te` values other than the concrete `te: gzip`, `te: trailers`, `te: trailers, deflate`,
  `te: trailers;q=1`, and `te: deflate` examples are not individually asserted, and no general
  rule over all `te` values is verified;
- defect pairings and orderings other than the two concrete precedence examples above — the
  uppercase-name-then-connection-specific traversal case and the per-header-versus-finalization
  case — are not individually asserted, and no general precedence rule is verified.

The concrete `te` parameterized value (`te: trailers;q=1`), the alternative non-`trailers` `te` value
(`te: deflate`), and the two concrete multi-defect precedence cases are now **verified examples**
(Amendment 38), not pending. Those four examples are not exhaustive: they do not verify other `te`
values or other defect-pair combinations, and they are not universal claims.

Rows marked Amendment 29, Amendment 30, Amendment 31, Amendment 33, or Amendment 38 are concrete selected example
proofs, not P1–P8 theorems. Unmarked or listed-pending cases remain unverified; the independent
reviewer must confirm the full set.

---

## 12. PRD Section 5 decisions — resolution table (US-010)

All seven Section 5 items are **blocked and unresolved**. A blocked item is not a decision: the
proposed behavior below stays unapproved, no item may be treated as settled for implementation,
and none may be cited as evidence toward E02. Unblocking any item requires an independent reviewer
(other than the author) to record a per-item name, date, comments, and revisions in §15. The §15
record grants E02 **specification** sign-off for the narrowed example corpus only; it is not a
per-item Section 5 record and resolves no item. An owner named below is the party that must supply
the missing input or the sign-off — an owner assignment is not an approval and not a review.

| Item | Proposed decision (unapproved) | Disposition | Accountable owner | Why approval cannot be claimed yet |
|---|---|---|---|---|
| 1. Literal/residual `%` after one decode | Reject `%HH` residual text; allow a literal `%` not followed by two hex digits; serialization encodes `%` as `%25` | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; K2 implementer for P4 idempotence in later phases | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence. Every §11.1 row that pinned this policy is now example-verified on this snapshot (`/%25` → literal `%` by `d_literal_percent`; `/%FF` → `InvalidUtf8` by `d_invalid_utf8_ff`; `/%C0%AF` → `InvalidUtf8` by `d_overlong_utf8_c0af`; `/%00` → `Nul` by `d_nul_escape`; Amendment 36, review 53 passed). Still unverified: P4 idempotence (`p4_idempotence_obligation`), a later-phase obligation with no current-snapshot verdict, and the independent reviewer sign-off recorded in §15. No universal residual-`%` theorem is claimed. |
| 2. Doubled separators, root-escaping `..`, encoded backslash, query, dot+trailing | Collapse repeated separators; reject root escape; reject `%5C`/`%5c`; split query before decode and exclude it from routing; preserve trailing slash per §5.4 | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; K2 implementer for P4 containment/idempotence in later phases | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence. Every concrete §11.1 row that pinned this behavior is now example-verified on this snapshot (`/a/.` by `d_dot_trailing`; `/a/..` by `d_dotdot_trailing`; `/a?x=1` by `d_query_ignored`; `/a%3Fb` by `d_encoded_question`; `/` by `d_root`; `/a/../` by `d_dotdot_explicit_slash`; `/a/../b/` by `d_dotdot_trailing_segment`; `/a/./b` by `d_dot_removal`; `/a/%2e%2e/b` by `d_encoded_dotdot`; empty by `d_empty`; `a` by `d_non_origin_form`; Amendment 36, review 53 passed), with the repeated-separator, encoded-slash, and encoded-backslash rows already verified under Amendment 25. Still unverified: the oversized path/segment/count `Err(Limit(...))` row (numeric limits, item 6 territory) and the P4 containment/idempotence and separator/dot/query universal claims, none of which this example set proves. No approved normative list yet; the independent reviewer sign-off recorded in §15 is still outstanding. |
| 3. IDs, duplicates, priority range/ties | `u32` nonzero unique ID; duplicate/zero rejected; `u32` priority; higher wins; equal-priority same-method overlap rejected; different methods independent; explicit HEAD precedence | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; K3 implementer for the missing positive/table cases | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence. Task 52 adds four concrete table/ID/priority examples in `proofs/required_table_decision_deferred_examples.rs`, each one run (`1 verified, 0 errors`, exit 0) and independently reviewed pass (`review-e02-routing-boundary-examples-1.md`, no P0/P1): `zero_route_id_rejected_check` (`id = 0` → `!route_wf`, `!table_wf`), `duplicate_route_id_rejected_check` (shared `id = 7`, different patterns → `!table_wf`), `max_priority_ordering_check` (priorities `0` and `4294967295`; max wins), and `equal_priority_explicit_head_conflict_check` (two equal-priority explicit HEAD routes → `!no_conflicts`, `!table_wf`). Also retained: the GET/POST `no_conflicts`/selection examples, which assert neither `route_wf` nor `table_wf`. Still unverified: a positive accepted `route_wf`/`table_wf` proof, priorities other than the two endpoints, the general ID domain, a generalized HEAD-precedence result, and the §15 reviewer sign-off. These are examples only; no general ID/priority/table theorem is claimed. |
| 4. OPTIONS precedence/ordering/unknown path | Explicit OPTIONS wins; discovery for known path; unknown path 404; `*` server-wide; lexicographic sorted/deduped allowed list; HEAD implied by GET | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; K1/K4 implementers for the missing cases | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence. Task 52 adds one concrete 405 `Allow` ordering example, `method_not_allowed_ordering_check` (table POST/GET/DELETE, `PUT` request → `[DELETE, GET, HEAD, POST]`; `1 verified, 0 errors`, exit 0; independently reviewed, `review-e02-routing-boundary-examples-1.md` pass), which exercises lexicographic sorting and GET-implies-HEAD insertion. Still unverified or unapproved: a general ordering/deduplication result (the example has no duplicate route methods), the explicit-OPTIONS precedence and discovery rows beyond their single concrete examples (`explicit_options_route_win_check`, `options_discovery_contrast_check`), the empty-table `OptionsStar { allowed: [] }` outcome (still an unapproved proposed policy), and the §15 reviewer sign-off. Examples only; no general OPTIONS/405 theorem is claimed. |
| 5. Authority/Host and CONNECT scope | RFC 9114 §4.3.1 authority/Host rules; lowercase HTTP/3 field names; scheme-appropriate `valid_authority`/`valid_host`/`valid_authority_port_required` for reg-name and port syntax; bracketed IP-literals validated by the kernel only for framing, nonempty interior, and an unreserved/sub-delims/`:`/`.` character set (admits IPvFuture text), with full IPv6/IPvFuture grammar an explicit adapter precondition; malformed syntax yields `InvalidAuthority`/`InvalidHost`; CONNECT requires a nonempty numeric port; ordinary and extended CONNECT apply `authority_host_compatible` so a present `host` must match `:authority` (`AuthorityHostMismatch`); ordinary and extended CONNECT forms validated and rejected as `UnsupportedConnect`; SETTINGS negotiation outside kernel | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; K1 implementer for the kernel cases; adapter implementer for the bracketed IP-literal precondition recorded in `TCB.md` | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence. Approval still cannot be claimed, because the item depends on an open adapter assumption. The kernel validates bracketed IP-literals only for bracket framing, nonempty interior, and character set; full RFC 3986 IPv6/IPvFuture grammar is delegated to the TQUIC adapter. Typed adapter-boundary evidence for that assumption and a scoped independent review of it now exist (Task 67; `crates/tquic-adapter/src/lib.rs` and `crates/tquic-adapter/tests/ip_literal.rs`, 9 integration tests, one passing run `9 passed; 0 failed`, exit 0, on `tquic = "=1.6.0"`; reviewed by GPT-6 Luna High in `reports/review-task-67-adapter-fix-3.md`, VERDICT: pass, no P0/P1, that review file records no date). In `TCB.md` the assumption nevertheless stays **BLOCKED**, because that evidence is typed-boundary only: no real HTTP/3 event/list decode, live pre-kernel path, end-to-end request handling, E07, or kernel behavior was exercised, and no reviewer has accepted the premise for the integrated path. The adapter-supplied `uri_has_authority` bit (true iff an exact `:authority` field is present) is likewise covered only at the typed boundary, which the fix review did not separately accept. Task 110 reconciles the specification with the decided derived-presence rule (§8.3): a present non-HTTP `:authority` is validated and accepted when valid, host-alone stays `AuthorityNotAllowed`, and ordinary CONNECT applies the authority/Host compatibility rule (§8.4), each with concrete Verus and runtime regressions. That resolves documentation drift and adds example evidence only; it is **not** independent review, does **not** unblock this item, and does **not** accept the adapter boundary. Item 5 cannot unblock until live HTTP/3 event-path evidence shows grammatically invalid bracketed values are rejected before kernel input, that assumption review is closed in `TCB.md` with an independent reviewer record, and the §15 sign-off is recorded. No universal authority/IP-literal theorem is claimed. |
| 6. Numeric safe defaults/envelope | Proposed table in §10.1; startup-validated and immutable; independent sign-off required | **BLOCKED** — owner-approved working baseline; independent spec sign-off pending | Independent reviewer for sign-off; project owner for resource-policy justification | The project owner accepted this proposal as a working baseline for implementation (2026-11-25), but that is not independent spec approval and not E02 evidence, and no figure is approved. There is still no resource-policy or benchmark evidence for any default. `p8_default_envelope_check` verifies only that the proposed values produce the stated arithmetic envelope (`1,079,788,548` comparison units); it proves only arithmetic for the proposed values, not that the values are appropriate, and §10.1 already labels every figure as proposed for sign-off. Item 6 cannot unblock until each default (including `max_method_bytes`) is justified against resource policy and test/benchmark evidence and the §15 sign-off is recorded. |
| 7. p99 overhead budget | No numeric budget; requires Phase-5 reproducible baseline and US-047 sign-off | **BLOCKED** — unresolved | Project owner + independent reviewer | No p99 budget can be agreed before Phase-5 reproducible baseline evidence (PRD Q22/US-047). |

Blocked items remain unresolved: they are not approvals, not accepted behavior, and not evidence
for E02. Changing any blocked item to resolved requires an independent reviewer to record a
per-item decision; the §15 record grants E02 specification sign-off for the narrowed example
corpus only and does not resolve any Section 5 item. §12 therefore stays blocked.

---

## 13. Interface assumptions and unverified boundary

**Assumed interfaces (outside the kernel proof):**
- TQUIC/QUIC/TLS/QPACK and HTTP/3 framing decode the field section and deliver ordered decoded
  name/value bytes; TQUIC is Ivy-tested, not proved for this use.
- The thin adapter preserves order, duplicates, and exact bytes; performs no second URL decode;
  does not reorder, deduplicate, or select handlers (PRD Q12, US-034).
- The executable UTF-8 validator is the pinned standard library; the spec predicate
  `is_valid_utf8` models strict RFC 3629 well-formedness, but the validator's implementation is
  trusted/tested, not proved here. Selected-vector evidence only:
  `crates/verified-router/tests/utf8_validator_boundary.rs` asserts 35 explicit expected-result
  vectors across nine RFC 3629 classes (ASCII; valid 2-/3-/4-byte; overlong; surrogate; above
  U+10FFFF; invalid continuation; truncated) against `std::str::from_utf8` on the pinned Rust
  1.100.0; one offline run exited 0 (`2 passed; 0 failed`), independently reviewed by GPT-6 Luna
  High (`reports/review-utf8-validator-boundary-evidence-1.md`, which records no date; no P0/P1,
  and no independent rerun). Coverage is not exhaustive (no valid
  `F1..F3` vector, no valid `E1..EC` sample), general equivalence between `std::str::from_utf8`
  and `is_valid_utf8` remains unproved, and the standard library remains trusted. This is
  recorded in TCB.md, where the assumption stays **BLOCKED**.
- The server enforces handler-map completeness and immutability before serving; the kernel only
  returns route IDs (PRD Q27, US-020).
- Authority is validated but never used to select a route (PRD Q2).
- **Adapter precondition — bracketed IP-literal grammar.** Before delivering the field section to
  the kernel, the TQUIC adapter MUST validate the full RFC 3986 IPv6/IPvFuture grammar for any
  bracketed `:authority`/`host` value. The kernel's `valid_ip_literal` checks only bracket
  framing, a nonempty interior, and the character set (unreserved / sub-delims / `:` / `.`); it
  therefore admits valid IPvFuture text such as `[v1.foo]`, but a value that is character-valid
  yet grammatically invalid is not rejected by the kernel and is outside the kernel guarantee. This precondition, not a broadened kernel claim, preserves the RFC-visible
  requirement. Owner: K1 implementer + adapter implementer. Review: independent reviewer must
  confirm the precondition and its adapter test evidence. Recorded in `TCB.md` assumptions log,
  where the assumption is **BLOCKED**. A typed adapter-boundary implementation and its tests now
  exist on branch `local/t-adapter-evidence` (worktree `worktrees/t-adapter-evidence`):
  `crates/tquic-adapter/src/lib.rs` validates the bracketed IPv6/IPvFuture grammar with typed
  `InvalidAuthority`/`InvalidHost` errors and preserves order/duplicates/bytes, and
  `crates/tquic-adapter/tests/ip_literal.rs` supplies 9 adapter-boundary integration tests
  (`9 passed; 0 failed`, exit 0; independent fix review GPT-6 Luna High VERDICT: pass, no P0/P1,
  `reports/review-task-67-adapter-fix-3.md`). That is typed-boundary evidence only: no real HTTP/3
  event/list decode, live pre-kernel path, end-to-end request handling, E07, or kernel behavior was
  exercised, so the assumption stays BLOCKED. PRD Section 5 item 5 (§12) cannot unblock until
  live-path evidence exists and the review closes. Reg-name and port syntax are modeled directly in
  the kernel.
- The route table is built at startup and frozen; no hot reload (PRD Q5).
- The adapter maps typed kernel outcomes to HTTP responses or HTTP/3 stream errors; the kernel
  does not write network bytes (US-031).
- The pinned toolchain (Rust 1.100.0, Verus 0.2026.11.22.1ce6a59, Z3 4.16.0) and the
  specification itself are trusted.

**Unverified surroundings:** UDP, QUIC, TLS, QPACK, TQUIC event handling, adapter, dispatch,
handlers, response bodies, stream-error mapping, and the application's authorization policy.
No full-server verification is claimed.

---

## 14. Verus reference source and exact check evidence

Source: `proofs/routing-spec.rs` (Verus-only; no `exec fn`). It defines `validate_headers` over
ordered fields, `RequestTarget`/`match_spec`, the canonicalizer, `to_wire`, the P4/P5 obligation
predicates, UTF-8, segment/pattern matching, captures/reconstruction, authority/Host syntax
validators, overlap/table predicates, allowed-method ordering, the pre-decode byte limit, and the
P8 work bound.

The historical canonicalization-only revision returned `verification results:: 10 verified, 0
errors`; it is not a current-snapshot result.

Current-snapshot bounded runs (pinned Phase-0 toolchain, normal sandbox, 90s cap,
`--verify-only-module <fresh module>`, verifier exit captured):

- `serialization_check`: `verification results:: 1 verified, 0 errors (partial verification
  with --verify-*)`, exit **0**. One of the current-snapshot completed checks.
- `matcher_check` (literal route): exit **124** at 90s, no verdict/count.
- `matcher_table_check` (empty table, `table_wf`, 404): exit **124** at 90s, no verdict/count.
- `empty_table_404_check` (helper-fact proof, empty table 404): exit **124** at 90s, no
  verdict/count.
- `header_limit_check` (header-count-limit proof): `1 verified, 0 errors`, exit **0**.
- `connect_dispatch_check` (CONNECT on empty table): `1 verified, 0 errors`, exit **0**. This
  covers CONNECT dispatch only, not literal route matching.
- `p8_default_envelope_check` (default P8 arithmetic): `1 verified, 0 errors`, exit **0**;
  `max_total_ops(default_limits()) == 1,079,788,548`.
- `literal_route_match_check` (ordinary literal route): exit **124** at 90s, no verdict/count.
- `ordinary_valid_header_check` (ordinary `https` valid request): exit **124** at 90s, no
  verdict/count.
- `minimal_literal_route_check` (fresh one-segment literal route): exit **124** at 90s, no
  verdict/count.
- `minimal_valid_header_check` (fresh three-field valid request): exit **124** at 90s, no
  verdict/count.
- `decomposed_literal_route_check` (local matcher-stage facts): exit **124** at 240s, no
  verdict/count.
- `decomposed_valid_header_check` (ordered header-transition facts): added executable;
  no verdict (the earlier round stopped before running it).
- `isolated_literal_route_steps_proof` (fresh function selected by `--verify-function`):
  hard-stopped by the harness at 600s, no verifier verdict/count, no exit line captured.
- `isolated_valid_header_steps_proof` (fresh function selected by `--verify-function`):
  hard-stopped by the harness at 600s, no verifier verdict/count, no exit line captured.
- `diagnostic_match_segments_leaf_proof` (constructor-built single literal `match_segments`
  assertion): exit **124** at 90s, no verdict/count.
- `diagnostic_match_segments_direct_proof` (direct `Seq` and `Segment::Literal` values, no
  `pattern`/`lit`/`cp` or higher matcher): `1 verified, 0 errors`, exit **0**. The primitive
  `match_segments` is tractable; the earlier bottleneck is above the direct leaf.
- `diagnostic_match_pattern_direct_proof` (direct `Pattern` and `CanonicalPath` struct literals,
  no `lit`/`pattern`/`cp`, no `best_match*`/`match_spec`): exit **124** at 90s, no
  verdict/count. The bottleneck is in the wrapper/struct layer.
- `diagnostic_match_segments_fields_proof` (direct struct locals, then `match_segments` via
  `pat`/`path` field projections): exit **124** at 90s, no verdict/count. Inline literal
  arguments to `match_segments` pass, so the projected-locals path is implicated.
- `diagnostic_struct_fields_only_proof` (direct `Pattern`/`CanonicalPath` construction and
  field equality only, no matcher): `1 verified, 0 errors`, exit **0**. Struct construction and
  field equality are tractable; the failure appears when the matcher consumes the projected
  locals.
- `diagnostic_match_segments_reveal_fuel_proof` (direct `Pattern`/`CanonicalPath` literals,
  assert-by with `reveal_with_fuel(match_segments, 2)`, no `by (compute)`, helpers, or
  `match_pattern`): `1 verified, 0 errors`, exit **0**. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module diagnostic_match_segments_reveal_fuel --verify-function diagnostic_match_segments_reveal_fuel_proof proofs/routing-spec.rs`
  with `T=/home/takib/Documents/arafat-vai-office/worktrees/t-phase0/.phase0-tools`,
  `RUSTUP_HOME="$T/rustup"`, toolchain `1.100.0-x86_64-unknown-linux-gnu` on `PATH`, and
  `VERUS_Z3_PATH="$T/verus-x86-linux/z3"`.
- `ordinary_route_direct_proof` (direct `Pattern`/`CanonicalPath`/`Route`/`Table` values,
  stepwise assertions and targeted reveals; final `match_spec` is `Decision::Route` with route
  id 1, empty captures, effective GET): `1 verified, 0 errors`, exit **0**. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module ordinary_route_direct_check --verify-function ordinary_route_direct_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `ordinary_valid_header_direct_proof` (stepwise `validate_headers_from` facts with targeted
  `reveal_with_fuel`; final `HeaderResult::Ok(ValidRequest)` for method GET, scheme `https`,
  path `/`, authority `a`): `1 verified, 0 errors`, exit **0**. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module ordinary_valid_header_direct_check --verify-function ordinary_valid_header_direct_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `empty_table_origin_not_found_proof` (empty `Table`, concrete ordinary origin path `/a`,
  stepwise `best_match_from`, `path_matches_any_from`, `match_origin`, and `match_spec` asserts;
  final `Decision::NotFound`): `1 verified, 0 errors`, exit **0**. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module empty_table_origin_not_found_check --verify-function empty_table_origin_not_found_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `authority_validator_examples` (fresh predicate examples for `valid_authority`, `valid_host`,
  `valid_authority_port_required`; covers `a`, `a:443`, `[::1]:443`, `[::1]`, `bad host`, `:443`,
  `a:`, `a:4x`, and CONNECT port-required boundaries): `1 verified, 0 errors`, exit **0**.
  Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function authority_validator_examples proofs/routing-spec.rs`
  under the same pinned environment.
- `malformed_host_header_reject_proof` (single `host: bad host` header):
  `1 verified, 0 errors`, exit **0**; outcome `MalformedHeader(InvalidHost)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function malformed_host_header_reject_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `malformed_authority_header_reject_proof` (ordinary `:method GET`, `:scheme http`, `:path /`,
  `:authority bad host`): `1 verified, 0 errors`, exit **0**; outcome
  `MalformedHeader(InvalidAuthority)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function malformed_authority_header_reject_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `connect_missing_port_reject_proof` (`:method CONNECT`, `:authority a`):
  `1 verified, 0 errors`, exit **0**; outcome `MalformedHeader(InvalidConnect)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function connect_missing_port_reject_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `extended_malformed_authority_reject_proof` (`:method CONNECT`, `:protocol websocket`,
  `:scheme https`, `:path /chat`, `:authority bad host`): `1 verified, 0 errors`, exit **0**;
  outcome `MalformedHeader(InvalidAuthority)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function extended_malformed_authority_reject_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `extended_connect_authority_host_mismatch_proof` (extended CONNECT, `:authority=good.example`,
  `host=evil.example`): `1 verified, 0 errors`, exit **0**; outcome
  `MalformedHeader(AuthorityHostMismatch)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function extended_connect_authority_host_mismatch_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `extended_connect_authority_host_match_proof` (extended CONNECT matched
  `:authority=good.example`, `host=good.example`): `1 verified, 0 errors`, exit **0**; valid
  `ValidRequest` outcome. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function extended_connect_authority_host_match_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `ipvfuture_validator_examples` (IPvFuture character-set boundary, e.g. `[v1.foo]` and
  `[v1.foo]:443` valid; `[bad host]`, missing bracket, and `bad host` invalid):
  `1 verified, 0 errors`, exit **0**. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module authority_syntax_check --verify-function ipvfuture_validator_examples proofs/routing-spec.rs`
  under the same pinned environment.
- `ordinary_https_authority_host_mismatch_proof` (ordinary HTTPS, `:authority=good.example`,
  `host=evil.example`): `1 verified, 0 errors`, exit **0**; outcome
  `MalformedHeader(AuthorityHostMismatch)`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_header_examples_check --verify-function ordinary_https_authority_host_mismatch_proof proofs/routing-spec.rs`
  under the same pinned environment.
- `ordinary_connect_valid_authority_proof` (ordinary CONNECT, `:authority=example.com:443`, no
  `:scheme`/`:path`): `1 verified, 0 errors`, exit **0**; exact
  `HeaderResult::Ok(ValidRequest)` with `PathForm::Connect` and `scheme: None`. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_header_examples_check --verify-function ordinary_connect_valid_authority_proof proofs/routing-spec.rs`
  under the same pinned environment.
- Canonicalization helper `proofs/required_canonicalization_examples.rs` (w2:p8-owned; imports the
  live model through `#[path = "routing-spec.rs"]`; 16 fresh selected functions; small-input
  `by (compute)` example proofs, **not** P1–P8 theorem proofs). Each function ran once against the
  current final file/routing-spec snapshot with the pinned Phase-0 toolchain, normal sandbox, and a
  90s cap; every result was `1 verified, 0 errors`, exit **0**. The helper reports no uncovered
  case and no timeout. Command pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_canonicalization_examples --verify-function <fn> proofs/required_canonicalization_examples.rs`
  with `T=/home/takib/Documents/arafat-vai-office/worktrees/t-phase0/.phase0-tools`, pinned Rust
  `1.100.0`, and Verus `0.2026.11.22.1ce6a59`.
- Canonicalization function/case mapping: `c_dotdot_pop_ab` (`/a/../b`);
  `c_encoded_dotdot_root_escape` (`/%2e%2e/`); `c_repeated_sep_leading` (`//x`);
  `c_repeated_sep_interior` (`/a//b`); `c_encoded_slash_upper` / `c_encoded_slash_lower`
  (`/%2F`, `/%2f`); `c_encoded_backslash_upper` / `c_encoded_backslash_lower` (`/%5C`, `/%5c`);
  `c_invalid_percent_truncated_1` / `c_invalid_percent_truncated_2` / `c_invalid_percent_nonhex`
  (`/%`, `/%2`, `/%zz`); `c_mixed_case_preserved` (`/A/B`); `c_strict_trailing_slash`
  (`/a/b`, `/a/b/`); `c_query_dot_interaction` (`/x/../y?/../z`);
  `c_root_escape_bare_dotdot` (`/..`); `c_residual_escape` (`/%252F`).
- This canonicalization evidence does not include or claim the routing helper, any unrelated
  matcher/header row, or any P1–P8 theorem proof. At that point Finding 6 and E02 were open; the
  independent §15 review now closes the E02 example-scope gate for the narrowed corpus.
- Routing helper `proofs/required_routing_examples.rs` (w2:p9-owned; imports the live model with
  `include!("routing-spec.rs")`; 15 fresh selected functions; example proofs, **not** P1–P8
  theorem proofs). Each ran once in normal sandbox with the pinned Phase-0 toolchain and a
  `<=90s` timeout; every result was `1 verified, 0 errors`, exit **0**. The three follow-up
  functions passed on the first run with no retry. Command pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_routing_examples --verify-function <fn> proofs/required_routing_examples.rs`
  with `T=/home/takib/Documents/arafat-vai-office/worktrees/t-phase0/.phase0-tools`, pinned Rust
  `1.100.0`, and Verus `0.2026.11.22.1ce6a59`.
- Routing function/case mapping: `overlap_and_conflict_check` (literal/parameter/catch-all
  overlaps and same-method equal-priority conflict rejected by `no_conflicts`/`table_wf`);
  `higher_priority_winner_check` (p10 wins over p5); `capture_reconstruction_check` (parameter
  capture, empty catch-all, catch-all tail, reconstruction, and only the concrete `/files/`
  trailing-flag `match_pattern` negative); `head_get_fallback_check`;
  `explicit_head_precedence_check`; `options_discovery_order_check`;
  `options_star_server_wide_check`; `star_target_boundary_check`; `unknown_path_404_check`;
  `method_not_allowed_405_check`; `strict_trailing_slash_check`;
  `param_catchall_decision_check`; `literal_case_sensitivity_check`;
  `segment_prefix_not_string_prefix_check` (concrete negative only; P5 is not a general theorem);
  `catchall_tail_decision_reconstruct_check`.
- The routing helper itself does not prove GET/POST method independence, explicit OPTIONS route
  precedence, or the full `match_spec` catch-all trailing-flag mismatch; the catch-all row was
  later verified by Amendment 27 and the method/OPTIONS rows by Amendment 28. It claims no header
  case; `proofs/required_header_examples.rs` remains with w2:pA. At that point Finding 6 and E02
  were open; the independent §15 review now closes the E02 example-scope gate for the narrowed
  corpus.
- Historical failed method/OPTIONS first attempt (preserved as history; **not current evidence**):
  `proofs/required_method_options_examples.rs` no longer exists in the worktree. Both functions ran
  exactly once with the pinned Phase-0 toolchain, normal sandbox, and a 90s cap, and both
  **failed**: `get_post_method_independence_proof` exited **1** with `0 verified, 1 error` at
  `assert(no_conflicts(t.routes) == true)` (line 63); `explicit_options_route_precedence_proof`
  exited **1** with `0 verified, 1 error` at the `Decision::Options { allowed: [GET, HEAD] }`
  contrast assertion (line 183). No timeout and no retry. Its removal was performed by another
  owner; the deleted source is not cited as current proof evidence.
- Method/OPTIONS stepwise follow-up `proofs/required_method_options_followup.rs` (four fresh
  selected functions; spec examples, not P1–P8 theorems). Each ran once with the pinned Phase-0
  toolchain (Rust `1.100.0`, Verus `0.2026.11.22.1ce6a59`), normal sandbox, and a 90s cap:
  `method_pair_conflict_freedom_check`, `method_pair_selection_check`,
  `explicit_options_route_win_check`, and `options_discovery_contrast_check` each returned
  `1 verified, 0 errors`, exit **0**; no timeout, no retry, no broad/unselected run. Command
  pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_method_options_followup --verify-function <fn> proofs/required_method_options_followup.rs`.
  The GET/POST row verifies only `no_conflicts` and per-method selection (not `route_wf` or
  `table_wf`); `explicit_options_route_win_check` supports the explicit-precedence row and
  `options_discovery_contrast_check` supports the discovery row. Example evidence only, not a
  universal theorem.
- Catch-all trailing helper `proofs/required_catchall_trailing_example.rs` (one fresh function,
  `catchall_trailing_flag_mismatch_check`; concrete example, not a general theorem). It ran once
  with the pinned Phase-0 toolchain (Rust `1.100.0`, Verus `0.2026.11.22.1ce6a59`), normal
  sandbox, and a 90s cap: `1 verified, 0 errors`, exit **0**; no timeout, no retry. It asserts
  `match_pattern` returns `None` and the full `match_spec` returns `Decision::NotFound` for
  `GET /files/` against `GET /files/*rest` with trailing false. This verifies only the concrete
  §11.2 row, not a universal trailing-mismatch claim. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_catchall_trailing_examples --verify-function catchall_trailing_flag_mismatch_check proofs/required_catchall_trailing_example.rs`.
- Header/CONNECT helper `proofs/required_header_examples.rs` (w2:pA-owned; imports the live model
  via `#[path = "routing-spec.rs"]`; 28 fresh selected functions; example proofs, **not** P1–P8
  theorems). Each ran once with the pinned Phase-0 toolchain (Rust `1.100.0`, Verus
  `0.2026.11.22.1ce6a59`), normal sandbox, and a 90s cap: every function exited **0** with
  `1 verified, 0 errors`; 0 timeouts, 0 retries. Command pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_header_examples --verify-function <fn> proofs/required_header_examples.rs`.
- Header function/case mapping: `pseudo_missing_path`, `pseudo_missing_method`,
  `pseudo_missing_scheme`; `pseudo_duplicate_method`, `pseudo_duplicate_path`,
  `pseudo_duplicate_authority`; `pseudo_after_regular`; `uppercase_field_name`;
  `authority_empty`, `authority_userinfo`; `pseudo_status_undefined`, `pseudo_undefined_name`;
  `connection_specific_field`, `transfer_encoding_field`; `te_invalid_value`, `te_trailers_valid`;
  `field_value_nul`, `field_value_cr`, `field_value_lf`; `connect_with_scheme`,
  `connect_with_path`, `connect_missing_authority`; `extended_connect_valid`,
  `extended_missing_scheme`, `extended_missing_path`; `protocol_non_connect`;
  `header_count_limit`, `header_section_size_limit`.
- All 28 map to the §11.3 rows marked Amendment 29. The report's still-unrun gaps are listed
  under §11.3 and remain PENDING. At that point header evidence still required independent review,
  and these examples alone did not close Finding 6 or E02.
- Header authority/CONNECT follow-up `proofs/required_header_authority_connect.rs` (5 fresh
  functions; imports the live model via `#[path = "routing-spec.rs"]`; example proofs, **not**
  P1–P8 theorems). Each ran once with the pinned Phase-0 toolchain (Rust `1.100.0`, Verus
  `0.2026.11.22.1ce6a59`), normal sandbox, 90s cap: `extended_connect_asterisk_path_reject`,
  `extended_connect_ip_literal_authority_valid`, `non_http_authority_not_allowed`,
  `non_http_host_not_allowed`, and `http_missing_authority_reject` each exited **0** with
  `1 verified, 0 errors`; 0 timeouts, 0 retries. GPT-6 Luna High's task-level review
  `review-header-authority-connect-1.md` returned **pass** with no P0/P1. Command pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_header_authority_connect --verify-function <fn> proofs/required_header_authority_connect.rs`.
  **Historical/superseded (Task 110 amendment 2):** `non_http_authority_not_allowed` is a
  historical *model* example only, not current shipped-validator evidence. It relies on the model's
  explicit caller-supplied `HeaderContext { uri_has_authority: false }` combined with a present
  `:authority`, an input the shipped `validate_headers` can no longer produce because it derives the
  fact from exact `:authority` presence (true here). Under derived presence a valid present
  non-HTTP `:authority` is accepted; the current result is evidenced by the Task 110 proofs and
  runtime regressions in §8.3/§11.3, not by this row.
- Header duplicates/limits follow-up `proofs/required_header_duplicates_limits.rs` (6 fresh
  functions; imports the live model). Five passed once with the pinned toolchain, normal sandbox,
  90s cap: `duplicate_host_check`, `empty_host_check`, `duplicate_protocol_check`,
  `header_name_bytes_limit_check`, and `header_value_bytes_limit_check` each exited **0** with
  `1 verified, 0 errors`; 0 timeouts. `method_bytes_limit_check` **failed**: exit **1**,
  `0 verified, 1 error` at line 223; `Limit(MethodBytes)` remained unverified by that attempt
  (closed later by the Amendment 31 follow-up below). It was not retried
  for passing; a disclosed extra diagnostic invocation at a 20s cap reproduced the identical
  failure and source line. The failed function was removed from source; no successful result is
  claimed. Command pattern:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_header_duplicates_limits --verify-function <fn> proofs/required_header_duplicates_limits.rs`.
- Header follow-up examples (Amendment 31; each selected function ran exactly once with the pinned
  Phase-0 toolchain, normal sandbox, and a 90s cap, with no retry): in
  `proofs/required_method_limit_followup.rs`, `method_bytes_limit_check` (one `:method: GET` value
  of length 3 with `max_method_bytes: 2`) returned `1 verified, 0 errors`, exit **0**, no timeout,
  and asserts `HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes))`; in
  `proofs/required_non_http_mismatch_followup.rs`, `non_http_mismatch_not_allowed`
  (`:scheme=ftp`, `uri_has_authority=false`, differing `:authority=a` and `host=b`) returned
  `1 verified, 0 errors`, exit **0**, no timeout, and asserts
  `HeaderResult::Err(HeaderError::AuthorityNotAllowed)`. These are concrete examples, not P1–P8
  theorems. **Historical/superseded (Task 110 amendment 2):** the `non_http_mismatch_not_allowed`
  row is a historical *model* example only, not current shipped-validator evidence. Like the row
  above it relies on the model's caller-supplied `HeaderContext { uri_has_authority: false }`
  together with a present `:authority`, an input the shipped `validate_headers` cannot produce
  because it derives presence from the exact `:authority` field (true here). With derived presence
  true, the ordinary authority/Host compatibility rule applies, so `:authority=a` + `host=b` is now
  `AuthorityHostMismatch`, not `AuthorityNotAllowed`; the current result is evidenced by the runtime
  regression `non_http_scheme_rejects_authority_and_host` (with presence derivation established by
  `p7_derived_context_authority_present_check`) and the ordinary-CONNECT analogue
  `p7_connect_authority_host_conflict_check` in §8.3/§11.3, not by this historical row.
- **Historical failure (not current evidence):** `proofs/required_te_list_followup.rs`,
  `te_comma_list_invalid_check` (`te: trailers, deflate`) **failed** with exit **1**,
  `0 verified, 1 error` at helper line 76, no timeout, and was not retried. It is preserved only as
  the record of that failed attempt; it is not the current TE-list result and is superseded as
  evidence by Amendment 33 below.
- TE-list stepwise follow-up (Amendment 33): `proofs/required_te_list_stepwise.rs`, a fresh module
  and function `te_list_stepwise_invalid_check` (imports the live model with
  `include!("routing-spec.rs")`; no model text copied or redefined; the historical
  `te_comma_list_invalid_check` was neither run nor reused). Input is the five-header ordinary
  request `:method: GET`, `:scheme: https`, `:path: /`, `:authority: a`, `te: trailers, deflate`;
  the `te` value is a syntactically valid field value and not exactly `trailers`, so the single
  defect yields `Err(HeaderError::InvalidTe)`. It discharges each shared gate as a separate asserted
  fact before the recursion assertions, with targeted `reveal_with_fuel` on the recursive helpers
  only. Ran exactly once with the pinned Phase-0 toolchain (Rust `1.100.0`, Verus
  `0.2026.11.22.1ce6a59`, Z3 `4.16.0`), normal sandbox, 90s cap:
  `1 verified, 0 errors`, exit **0**, no timeout, no retry. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_te_list_stepwise --verify-function te_list_stepwise_invalid_check proofs/required_te_list_stepwise.rs`
  with `T=/home/takib/Documents/arafat-vai-office/worktrees/t-phase0/.phase0-tools`. This is one
  concrete example, not a universal claim over all non-`trailers` `te` values, and no multi-defect
  precedence is claimed.
- Protocol-limit follow-up (Amendment 33): `proofs/required_protocol_limit_followup.rs`, a fresh
  module and function `protocol_method_bytes_limit_check` (imports the live model with
  `include!("routing-spec.rs")`). Input is an extended CONNECT prefix with `max_method_bytes: 7`:
  `:method: CONNECT` (length 7, at the limit so the method gate passes), `:scheme: https`,
  `:path: /chat`, `:protocol: websocket` (length 9, over the limit), `:authority: good.example`
  (valid but never reached). The single defect fires in the `:protocol` branch before
  `valid_method`, yielding `Err(HeaderError::Limit(LimitKind::MethodBytes))`. Ran exactly once with
  the pinned Phase-0 toolchain (Rust `1.100.0`, Verus `0.2026.11.22.1ce6a59`, Z3 `4.16.0`), normal
  sandbox, 90s cap: `1 verified, 0 errors`, exit **0**, no timeout, no retry. Command:
  `timeout 90s "$T/verus-x86-linux/verus" --crate-type lib --num-threads 1 --verify-only-module required_protocol_limit_followup --verify-function protocol_method_bytes_limit_check proofs/required_protocol_limit_followup.rs`
  with the same pinned environment. This is one concrete example, not a universal claim over all
  over-limit protocol values; headers after `:protocol` are not evaluated and no multi-defect
  precedence is claimed.
- The remaining still-pending header cases are listed under §11.3. Header evidence still required
  holistic independent review at that point; Finding 6 and E02 were open then, and the independent
  §15 review now closes the E02 example-scope gate for the narrowed corpus.
- **Superseded:** the three fresh passing shapes above replace the earlier timed-out ordinary
  route/header attempts (`literal_route_match_check`, `minimal_literal_route_check`,
  `decomposed_literal_route_check`, `isolated_literal_route_steps_proof`,
  `ordinary_valid_header_check`, `minimal_valid_header_check`,
  `decomposed_valid_header_check`, `isolated_valid_header_steps_proof`). None was rerun; their
  exit-124/600s entries remain historical records, not current failures. The earlier
  `empty_table_404_check` helper-fact attempt remains unverified; the fresh
  `empty_table_origin_not_found_proof` empty-table origin 404 shape above passes.
- `header_check`: exit **1**, `assert_by_compute` exceeded maximum recursion depth at
  `is_lower_name_from` for the valid, uppercase, and zero-header-limit attempts; an SMT-only
  variant exited **1** with `0 verified, 1 errors`. After the semantics-preserving structural
  `is_lower_name` rewrite, the header run was aborted by the orchestrator with no verdict; that
  attempt is not evidence of success.
- Prior timed-out functions (`canonicalize_examples`, `serialization_examples`,
  `match_examples_basic`, `wire_root_example`, `wire_literal_example`, `match_literal_example`,
  `header_valid_example`) were not rerun.
- A malformed shell invocation exited 2 and is not evidence.

All examples remain executable inside `pub mod examples` in `proofs/routing-spec.rs`; no example
is left in a comment. The ordinary literal-route, ordinary valid-header, empty-table
ordinary-origin 404, authority/Host syntax, extended-CONNECT/IPvFuture, the two exact-snapshot
header rows, the `te` list case, and the `:protocol` over-limit case now have the fresh passing
shapes listed above; the earlier `empty_table_404_check` helper-fact attempt, the historical
`te_comma_list_invalid_check` failure, and every adversarial assertion not individually asserted
remain **PENDING**/unverified. At that point Finding 6 was open; the independent §15 review now
closes the E02 example-scope gate for the narrowed corpus, and cases outside it remain
unasserted/unverified. No P1–P8 theorem is claimed.

---

## 15. Sign-off (US-010)

| Field | Value |
|---|---|
| Reviewer | GPT-6 Luna High (independent; not the author) |
| Date | 2026-11-26 |
| Comments | Independent E02 specification sign-off **GRANTED** for the specification and the narrowed adversarial-example corpus in `reports/review-e02-example-corpus-narrowing.md` only. Approval covers exactly five `te` examples (`gzip` → `InvalidTe`; `trailers` → valid; `trailers, deflate` → `InvalidTe`; `trailers;q=1` → `InvalidTe`; `deflate` → `InvalidTe`), two multi-defect precedence examples (uppercase `Host` at index 0 precedes `connection: keep-alive` at index 1; a per-header `ConnectionSpecific` error precedes finalization's `MissingPseudo`), and the one concrete P5 segment-prefix negative (`GET /api/users2` vs `GET /api/users` → `NotFound`). Section 5 items 1–7 and the adapter/UTF-8 TCB assumptions remain **BLOCKED**; no P1–P8 implementation/theorem claim or V1 release readiness is approved. |
| Revisions | Treat the listed cases as approved examples only; do not imply exhaustive `te` or defect-precedence coverage or a general P5 theorem. Preserve all Section 5/TCB blockers, later-phase proof obligations, and PRD §9 release gates. Reviewer could not quote Task 57 check 3 verbatim (contract absent from its checkout) and relied on available prior-review artifacts for that criterion. |
| E02 gate | **PASSED — specification sign-off only** |

This grant is scoped to the specification and the exact examples named above. It does not
establish exhaustive `te` or precedence coverage, a general P5 theorem, any P1–P8
implementation/theorem claim, release readiness, or resolution of Section 5 items 1–7 or the
adapter/UTF-8 TCB assumptions; those stay **BLOCKED** and P1–P8 proofs remain **PENDING** as
later-phase work.

No story is Done on the basis of this proposal. US-003 and US-005 are not marked complete in
the Phase-0 report. Hosted CI remains open in Phase 0; this task does not change that.
