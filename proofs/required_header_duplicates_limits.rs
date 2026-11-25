// Verus-only examples for the remaining pending §11.3 duplicate-field and
// header-limit rows that t-spec-header-examples.md reports as unrun:
//   - duplicate `host`            -> DuplicateHost
//   - empty `host`                -> EmptyAuthority
//   - duplicate `:protocol`       -> DuplicatePseudo
//   - over-limit header name      -> Limit(HeaderNameBytes)
//   - over-limit header value     -> Limit(HeaderValueBytes)
//
// The live reference model is imported from proofs/routing-spec.rs. Nothing is
// copied, redefined, or weakened. Every input below has exactly one defect, so
// no cross-defect precedence is inferred. These are spec examples, not P1-P8
// theorem proofs.
//
// Verify one function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_header_duplicates_limits \
//     --verify-function duplicate_host_check proofs/required_header_duplicates_limits.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_header_duplicates_limits {
use crate::reference::*;
use vstd::prelude::*;

// §8.2: `host` at most once. The first lowercase host is valid and recorded;
// the second is a duplicate. `http`/`https` need authority or host, so `host`
// alone is the framing here.
proof fn duplicate_host_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_host(), seq![b'a']),
        hdr(name_host(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(
        advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']),
        seq![b'G', b'E', b'T'],
    );
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/']),
        seq![b'/'],
    );
    let st4 = with_regular(with_host(
        advance_header_state(st3, name_host(), seq![b'a']),
        seq![b'a'],
    ));
    let expected = HeaderResult::Err(HeaderError::DuplicateHost);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: an empty `host` is malformed with EmptyAuthority. The value is empty,
// so the earlier value-bytes and value-content checks pass vacuously.
proof fn empty_host_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_host(), Seq::<u8>::empty()),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(
        advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']),
        seq![b'G', b'E', b'T'],
    );
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/']),
        seq![b'/'],
    );
    let expected = HeaderResult::Err(HeaderError::EmptyAuthority);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: `:protocol` at most once. The first is valid and recorded; the second
// is a duplicate. Used with CONNECT so the pseudo-header is otherwise defined.
proof fn duplicate_protocol_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_protocol(
        advance_header_state(st1, name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'],
    );
    let expected = HeaderResult::Err(HeaderError::DuplicatePseudo);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: a field name longer than max_header_name_bytes is rejected before any
// other per-field check. Limit is set to 0 against a one-byte name.
proof fn header_name_bytes_limit_check() {
    reveal_with_fuel(validate_headers_from, 1);

    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 128,
        max_header_name_bytes: 0,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let headers = seq![hdr(seq![b'x'], seq![b'y'])];
    let ctx = HeaderContext { uri_has_authority: true };
    let st0 = initial_header_state();
    let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderNameBytes));
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: a field value longer than max_header_value_bytes is rejected after the
// name-bytes check but before the section-size and content checks. Limit is set
// to 0 against a one-byte value.
proof fn header_value_bytes_limit_check() {
    reveal_with_fuel(validate_headers_from, 1);

    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 128,
        max_header_name_bytes: 256,
        max_header_value_bytes: 0,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let headers = seq![hdr(seq![b'x'], seq![b'y'])];
    let ctx = HeaderContext { uri_has_authority: true };
    let st0 = initial_header_state();
    let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderValueBytes));
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

} // mod required_header_duplicates_limits

} // verus!
