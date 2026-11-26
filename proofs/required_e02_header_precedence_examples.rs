// Verus-only fresh examples for the two E02 adversarial-example gaps that the
// final E02 review (reports/review-final-e02-spec-signoff.md) still records as
// pending in docs/formal-specification.md §11.3 ("Still PENDING/unrun"):
//
//   * `te` with parameters (`te: trailers;q=1`) and another non-`trailers`
//     `te` value (`te: deflate`);
//   * precedence when several independent malformations are present, split into
//     a traversal-order case (two independent per-header defects) and a
//     per-header-vs-finalization case.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in
// it is copied, redefined, or weakened. Every expected result below is derived
// from the current executable validator, whose per-header gate order in
// `validate_headers_from` is:
//
//   count -> name bytes -> value bytes -> section bytes -> lowercase name ->
//   field value -> (pseudo branch | regular branch: field name ->
//   connection-specific -> `te` equality -> `host` -> generic recurse)
//
// and which runs `finalize_headers` only after the whole field list has been
// scanned without an error. The multi-defect cases assert exactly that
// ordering; they do not invent or broaden any policy.
//
// These are concrete selected examples, not P1-P8 theorem proofs and not E02
// approval.
//
// Verify one selected function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_e02_header_precedence_examples \
//     --verify-function te_trailers_parameterized_invalid_check \
//     proofs/required_e02_header_precedence_examples.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_e02_header_precedence_examples {
use crate::reference::*;
use vstd::prelude::*;

// §8.1: `te` is allowed only with the exact value `trailers`. A parameterized
// `trailers` value (`trailers;q=1`) is a syntactically valid field value, is not
// connection-specific, and is not exactly `trailers`, so the live validator's
// `value == value_trailers()` test is false and selects `InvalidTe`.
proof fn te_trailers_parameterized_invalid_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_authority);
    reveal(is_connection_specific);

    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let auth: Seq<u8> = seq![b'a'];
    let te_value: Seq<u8> = seq![
        b't', b'r', b'a', b'i', b'l', b'e', b'r', b's',
        b';', b'q', b'=', b'1',
    ];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
        hdr(name_te(), te_value),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);

    // Shared pre-branch gates: five headers, all within the count, name/value,
    // and section-byte limits; the carried state has no earlier defects.
    assert(headers.len() == 5);
    assert(st0.count == 0);
    assert(st0.section_bytes == 0);
    assert(st0.seen_regular == false);
    assert(st0.count + 1 <= limits.max_headers);
    assert(name_method().len() <= limits.max_header_name_bytes);
    assert(name_scheme().len() <= limits.max_header_name_bytes);
    assert(name_path().len() <= limits.max_header_name_bytes);
    assert(name_authority().len() <= limits.max_header_name_bytes);
    assert(name_te().len() <= limits.max_header_name_bytes);
    assert(method.len() <= limits.max_header_value_bytes);
    assert(scheme.len() <= limits.max_header_value_bytes);
    assert(path.len() <= limits.max_header_value_bytes);
    assert(auth.len() <= limits.max_header_value_bytes);
    assert(te_value.len() <= limits.max_header_value_bytes);
    assert(st0.section_bytes
        + name_method().len() + method.len() + 32
        + name_scheme().len() + scheme.len() + 32
        + name_path().len() + path.len() + 32
        + name_authority().len() + auth.len() + 32
        + name_te().len() + te_value.len() + 32
        <= limits.max_header_section_bytes);

    // :method gates.
    assert(is_lower_name(name_method()));
    assert(field_value_ok(method));
    assert(is_pseudo(name_method()));
    assert(is_pseudo_name(name_method()));
    assert(st0.method.is_none());
    assert(method.len() <= limits.max_method_bytes);
    assert(valid_method(method));

    // :scheme gates.
    assert(is_lower_name(name_scheme()));
    assert(field_value_ok(scheme));
    assert(is_pseudo(name_scheme()));
    assert(is_pseudo_name(name_scheme()));
    assert(name_scheme() != name_method());
    assert(st1.scheme.is_none());
    assert(valid_scheme(scheme));

    // :path gates.
    assert(is_lower_name(name_path()));
    assert(field_value_ok(path));
    assert(is_pseudo(name_path()));
    assert(is_pseudo_name(name_path()));
    assert(name_path() != name_method());
    assert(name_path() != name_scheme());
    assert(st2.path.is_none());

    // :authority gates.
    assert(is_lower_name(name_authority()));
    assert(field_value_ok(auth));
    assert(is_pseudo(name_authority()));
    assert(is_pseudo_name(name_authority()));
    assert(name_authority() != name_method());
    assert(name_authority() != name_scheme());
    assert(name_authority() != name_path());
    assert(st3.authority.is_none());
    assert(auth.len() != 0);
    assert(!contains_at(auth));
    assert(valid_authority(auth));

    // Carried state into the `te` step.
    assert(st4.seen_regular == false);
    assert(st4.method == Some(method));
    assert(st4.scheme == Some(scheme));
    assert(st4.path == Some(path));
    assert(st4.authority == Some(auth));

    // `te` gates: a regular lowercase field whose value is not exactly
    // `trailers`, so the validator selects `InvalidTe`.
    assert(is_lower_name(name_te()));
    assert(field_value_ok(te_value));
    assert(!is_pseudo(name_te()));
    assert(is_field_name(name_te()));
    assert(!is_connection_specific(name_te()));
    assert(te_value != value_trailers());

    let expected = HeaderResult::Err(HeaderError::InvalidTe);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: another non-`trailers` `te` value not covered by the existing
// `gzip`/`trailers`/`trailers, deflate` examples. `deflate` is a bare token and
// a syntactically valid field value, so only the exact-equality `te` test fires
// and the result is `InvalidTe`.
proof fn te_deflate_value_invalid_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_authority);
    reveal(is_connection_specific);

    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let auth: Seq<u8> = seq![b'a'];
    let te_value: Seq<u8> = seq![b'd', b'e', b'f', b'l', b'a', b't', b'e'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
        hdr(name_te(), te_value),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);

    // Shared pre-branch gates.
    assert(headers.len() == 5);
    assert(st0.count == 0);
    assert(st0.count + 1 <= limits.max_headers);
    assert(name_method().len() <= limits.max_header_name_bytes);
    assert(name_scheme().len() <= limits.max_header_name_bytes);
    assert(name_path().len() <= limits.max_header_name_bytes);
    assert(name_authority().len() <= limits.max_header_name_bytes);
    assert(name_te().len() <= limits.max_header_name_bytes);
    assert(method.len() <= limits.max_header_value_bytes);
    assert(scheme.len() <= limits.max_header_value_bytes);
    assert(path.len() <= limits.max_header_value_bytes);
    assert(auth.len() <= limits.max_header_value_bytes);
    assert(te_value.len() <= limits.max_header_value_bytes);
    assert(st0.section_bytes
        + name_method().len() + method.len() + 32
        + name_scheme().len() + scheme.len() + 32
        + name_path().len() + path.len() + 32
        + name_authority().len() + auth.len() + 32
        + name_te().len() + te_value.len() + 32
        <= limits.max_header_section_bytes);

    // :method / :scheme / :path / :authority gates (all pass).
    assert(is_lower_name(name_method()));
    assert(field_value_ok(method));
    assert(is_pseudo_name(name_method()));
    assert(st0.method.is_none());
    assert(method.len() <= limits.max_method_bytes);
    assert(valid_method(method));

    assert(is_lower_name(name_scheme()));
    assert(field_value_ok(scheme));
    assert(is_pseudo_name(name_scheme()));
    assert(st1.scheme.is_none());
    assert(valid_scheme(scheme));

    assert(is_lower_name(name_path()));
    assert(field_value_ok(path));
    assert(is_pseudo_name(name_path()));
    assert(st2.path.is_none());

    assert(is_lower_name(name_authority()));
    assert(field_value_ok(auth));
    assert(is_pseudo_name(name_authority()));
    assert(st3.authority.is_none());
    assert(auth.len() != 0);
    assert(!contains_at(auth));
    assert(valid_authority(auth));

    assert(st4.seen_regular == false);
    assert(st4.method == Some(method));
    assert(st4.scheme == Some(scheme));
    assert(st4.path == Some(path));
    assert(st4.authority == Some(auth));

    // `te` gates.
    assert(is_lower_name(name_te()));
    assert(field_value_ok(te_value));
    assert(!is_pseudo(name_te()));
    assert(is_field_name(name_te()));
    assert(!is_connection_specific(name_te()));
    assert(te_value != value_trailers());

    let expected = HeaderResult::Err(HeaderError::InvalidTe);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// Multi-defect case A (traversal order). The field list has two independent
// per-header defects: an uppercase regular name `Host` at index 0
// (UppercaseFieldName) and a connection-specific field `connection:
// keep-alive` at index 1 (ConnectionSpecific). The validator finishes one
// header before visiting the next, so the earliest index governs: the first
// reported error is the index-0 `UppercaseFieldName`. The index-1 defect is
// asserted separately, with a fresh initial state, to show it is real and
// would fire if reached.
proof fn multi_defect_first_error_follows_traversal_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal(is_pseudo);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(is_connection_specific);

    let upper_name: Seq<u8> = seq![b'H', b'o', b's', b't'];
    let keep_alive: Seq<u8> = seq![
        b'k', b'e', b'e', b'p', b'-', b'a', b'l', b'i', b'v', b'e',
    ];
    let headers = seq![
        hdr(upper_name, seq![b'a']),
        hdr(name_connection(), keep_alive),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();

    // Both headers pass the numeric/per-header gates except their own defect.
    assert(headers.len() == 2);
    assert(st0.count + 1 <= limits.max_headers);
    assert(upper_name.len() <= limits.max_header_name_bytes);
    assert(name_connection().len() <= limits.max_header_name_bytes);
    assert((seq![b'a']).len() <= limits.max_header_value_bytes);
    assert(keep_alive.len() <= limits.max_header_value_bytes);
    assert(st0.section_bytes
        + upper_name.len() + (seq![b'a']).len() + 32
        + name_connection().len() + keep_alive.len() + 32
        <= limits.max_header_section_bytes);

    // Defect at index 0: the uppercase name fails the lowercase gate.
    assert(!is_lower_name(upper_name));
    assert(field_value_ok(seq![b'a']));
    // (Regular branch is never reached for index 0 because the lowercase gate
    // fires first.)

    // Defect at index 1 in isolation: a valid lowercase regular token whose
    // name is connection-specific, evaluated from a fresh initial state.
    assert(is_lower_name(name_connection()));
    assert(field_value_ok(keep_alive));
    assert(!is_pseudo(name_connection()));
    assert(is_field_name(name_connection()));
    assert(is_connection_specific(name_connection()));

    // The second defect is genuine but is only reached if index 0 is valid.
    assert(validate_headers_from(headers, 1, ctx, limits, st0)
        == HeaderResult::Err(HeaderError::ConnectionSpecific));

    // Traversal order: index 0 is evaluated first and reports its own error.
    assert(validate_headers_from(headers, 0, ctx, limits, st0)
        == HeaderResult::Err(HeaderError::UppercaseFieldName));
    assert(validate_headers(headers, ctx, limits)
        == HeaderResult::Err(HeaderError::UppercaseFieldName));
}

// Multi-defect case B (per-header error vs final request validation). Both
// field lists below are a single regular field with no pseudo-headers, so if
// the scan completes, `finalize_headers` reports `MissingPseudo` (no
// `:method`). With a plain valid regular field `x: y` the scan completes and
// that finalization error is the result. With `connection: keep-alive` the
// per-header connection-specific check fires during the scan, before
// `finalize_headers` ever runs, so `ConnectionSpecific` wins over the would-be
// `MissingPseudo`.
proof fn multi_defect_per_header_before_finalize_check() {
    reveal_with_fuel(validate_headers_from, 2);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal(is_pseudo);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(is_connection_specific);
    reveal(validate_headers);
    reveal(finalize_headers);

    let keep_alive: Seq<u8> = seq![
        b'k', b'e', b'e', b'p', b'-', b'a', b'l', b'i', b'v', b'e',
    ];
    // Valid regular field only: the scan completes, finalization fires.
    let headers_ok = seq![hdr(seq![b'x'], seq![b'y'])];
    // Same shape, but the single regular field is connection-specific.
    let headers_conn = seq![hdr(name_connection(), keep_alive)];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st_after_ok = with_regular(advance_header_state(st0, seq![b'x'], seq![b'y']));

    // `x: y` passes its per-header gates, so the recursion reaches the end and
    // `finalize_headers` reports the missing `:method` pseudo-header.
    assert(is_lower_name(seq![b'x']));
    assert(field_value_ok(seq![b'y']));
    assert(!is_pseudo(seq![b'x']));
    assert(is_field_name(seq![b'x']));
    assert(!is_connection_specific(seq![b'x']));
    assert(st_after_ok.method.is_none());
    assert(validate_headers_from(headers_ok, 1, ctx, limits, st_after_ok)
        == HeaderResult::Err(HeaderError::MissingPseudo));
    assert(validate_headers_from(headers_ok, 0, ctx, limits, st0)
        == HeaderResult::Err(HeaderError::MissingPseudo));
    assert(validate_headers(headers_ok, ctx, limits)
        == HeaderResult::Err(HeaderError::MissingPseudo));

    // `connection: keep-alive` fails the per-header check during the scan, so
    // traversal aborts with `ConnectionSpecific` before finalization (which
    // would otherwise also have reported `MissingPseudo`).
    assert(is_lower_name(name_connection()));
    assert(field_value_ok(keep_alive));
    assert(!is_pseudo(name_connection()));
    assert(is_field_name(name_connection()));
    assert(is_connection_specific(name_connection()));
    assert(validate_headers_from(headers_conn, 0, ctx, limits, st0)
        == HeaderResult::Err(HeaderError::ConnectionSpecific));
    assert(validate_headers(headers_conn, ctx, limits)
        == HeaderResult::Err(HeaderError::ConnectionSpecific));
}

} // mod required_e02_header_precedence_examples

} // verus!
