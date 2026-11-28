// K1 Task 15 subset proofs against the committed Phase-1 specification.
//
// P7: ordered header-list validity (ordering, uniqueness, presence, field
//     names/values, authority/Host compatibility, CONNECT/extended CONNECT,
//     numeric bounds) as concrete example obligations over the live reference
//     model imported from proofs/routing-spec.rs.
// P1/P8: traversal termination (machine-checked decreases on the recursive
//     validator plus an explicit measure lemma) and per-field work accounting
//     (count and RFC 9114 §4.2.2 section bytes).
//
// These are selected example proofs and structural lemmas, not a general P1-P8
// theorem and not full HTTP/3 conformance. Section 5 items 1-6 stay open.
// Nothing here is copied or redefined from the reference model; every expected
// outcome is read directly from the live spec functions.
//
// Verify one selected function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module k1_headers_p7 \
//     --verify-function p7_valid_ordinary_check proofs/k1_headers_p7.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod k1_headers_p7 {
use crate::reference::*;
use vstd::prelude::*;

// P7: an ordinary `https` request with one of each mandatory pseudo-header is
// a valid interpretation.
proof fn p7_valid_ordinary_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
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
    let st4 = with_authority(
        advance_header_state(st3, name_authority(), seq![b'a']),
        seq![b'a'],
    );
    let expected = HeaderResult::Ok(ValidRequest {
        method: seq![b'G', b'E', b'T'],
        scheme: Some(seq![b'h', b't', b't', b'p', b's']),
        path: PathForm::Origin(seq![b'/']),
        authority: Some(seq![b'a']),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 presence: a missing `:method` (the last scan state has no method) is
// rejected at finalization with MissingPseudo.
proof fn p7_missing_pseudo_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_scheme(advance_header_state(st0, name_scheme(), scheme), scheme);
    let st2 = with_path(advance_header_state(st1, name_path(), path), path);
    let st3 = with_authority(advance_header_state(st2, name_authority(), auth), auth);
    let expected = HeaderResult::Err(HeaderError::MissingPseudo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 uniqueness: a second `:method` is a duplicate.
proof fn p7_duplicate_pseudo_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let headers = seq![hdr(name_method(), method), hdr(name_method(), method)];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let expected = HeaderResult::Err(HeaderError::DuplicatePseudo);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 ordering: a pseudo-header after a regular field is rejected.
proof fn p7_pseudo_after_regular_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(seq![b'x'], seq![b'y']),
        hdr(name_path(), path),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_regular(advance_header_state(st2, seq![b'x'], seq![b'y']));
    let expected = HeaderResult::Err(HeaderError::PseudoAfterRegular);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 field-name rule: an uppercase name (`Host`) is malformed in HTTP/3.
proof fn p7_uppercase_name_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let bad_name: Seq<u8> = seq![b'H', b'o', b's', b't'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(bad_name, seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let expected = HeaderResult::Err(HeaderError::UppercaseFieldName);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 authority/Host compatibility: differing `:authority` and `host` values
// for an ordinary `https` request are rejected.
proof fn p7_authority_conflict_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/'];
    let auth: Seq<u8> = seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'];
    let evil: Seq<u8> = seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
        hdr(name_host(), evil),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);
    let st5 = with_regular(with_host(advance_header_state(st4, name_host(), evil), evil));
    let expected = HeaderResult::Err(HeaderError::AuthorityHostMismatch);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 non-HTTP authority rule (user decision): with no `:authority` in the
// target, a lone `host` is rejected with AuthorityNotAllowed.
proof fn p7_non_http_host_alone_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let hostv: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_host(), hostv),
    ];
    let ctx = HeaderContext { uri_has_authority: false };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_regular(with_host(advance_header_state(st3, name_host(), hostv), hostv));
    let expected = HeaderResult::Err(HeaderError::AuthorityNotAllowed);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 non-HTTP authority presence (user decision, Task 110): with an exact
// `:authority` field present, the derived target fact is true, so a present
// `:authority` is validated against uri-host syntax and ACCEPTED when valid
// instead of being rejected with AuthorityNotAllowed. This is the concrete
// authority-present counterpart to p7_non_http_host_alone_check.
proof fn p7_non_http_authority_present_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    // Derived presence is true because an exact `:authority` is present.
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method,
        scheme: Some(scheme),
        path: PathForm::Origin(path),
        authority: Some(auth),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 refinement link (Task 110): the model's authority-presence derivation is
// exactly exact bounded `:authority` presence, and invoking the validator with
// that derived fact accepts a present `:authority` (non-HTTP) while a host-only
// list derives no authority and stays rejected. This ties the shipped
// `derive_header_context` (presence of an exact `:authority` in the bounded
// prefix) to the model finalisation fact. Concrete instances only; the general
// equality is p82_authority_presence_equality below.
proof fn p7_derived_context_authority_present_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal(validate_headers);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let limits = default_limits();
    let limit = limits.max_headers;
    // Exact bounded presence witnesses the `:authority` at index 3.
    assert(k1_authority_present(headers, limit)) by {
        assert(headers[3].name == name_authority());
    }
    // The model finalisation fact equals that presence (Task 82 equality).
    p82_authority_presence_equality(headers, limit);
    assert(k1_effective_authority(headers, limit));
    // Invoking with the derived fact accepts the present `:authority`.
    let ctx = HeaderContext { uri_has_authority: k1_effective_authority(headers, limit) };
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method,
        scheme: Some(scheme),
        path: PathForm::Origin(path),
        authority: Some(auth),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 refinement link, rejection side (Task 110): `host` alone derives no
// authority, so the same derived fact rejects it as AuthorityNotAllowed.
proof fn p7_derived_context_host_only_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal(validate_headers);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let hostv: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_host(), hostv),
    ];
    let limits = default_limits();
    let limit = limits.max_headers;
    // No exact `:authority` anywhere in the bounded prefix.
    assert(!k1_authority_present(headers, limit)) by {
        assert(headers[0].name != name_authority());
        assert(headers[1].name != name_authority());
        assert(headers[2].name != name_authority());
        assert(headers[3].name != name_authority());
    }
    p82_authority_presence_equality(headers, limit);
    assert(!k1_effective_authority(headers, limit));
    let ctx = HeaderContext { uri_has_authority: k1_effective_authority(headers, limit) };
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_regular(with_host(advance_header_state(st3, name_host(), hostv), hostv));
    let expected = HeaderResult::Err(HeaderError::AuthorityNotAllowed);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 ordinary CONNECT authority/Host compatibility (Task 110 amendment): a
// syntactically valid ordinary CONNECT whose `host` conflicts with `:authority`
// is rejected with AuthorityHostMismatch, mirroring the ordinary request rule.
proof fn p7_connect_authority_host_conflict_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    reveal(authority_host_compatible);
    reveal(finalize_connect);
    let auth: Seq<u8> = seq![b'a', b':', b'4', b'4', b'3'];
    let hostv: Seq<u8> = seq![b'b'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), auth),
        hdr(name_host(), hostv),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_authority(advance_header_state(st1, name_authority(), auth), auth);
    let st3 = with_regular(with_host(advance_header_state(st2, name_host(), hostv), hostv));
    let expected = HeaderResult::Err(HeaderError::AuthorityHostMismatch);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 ordinary CONNECT matched `:authority`/`host` is still a valid
// interpretation: the conflict clause does not over-reject.
proof fn p7_connect_authority_host_match_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    reveal(authority_host_compatible);
    reveal(finalize_connect);
    let auth: Seq<u8> = seq![b'a', b':', b'4', b'4', b'3'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), auth),
        hdr(name_host(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_authority(advance_header_state(st1, name_authority(), auth), auth);
    let st3 = with_regular(with_host(advance_header_state(st2, name_host(), auth), auth));
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: None::<Seq<u8>>,
        path: PathForm::Connect,
        authority: Some(auth),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 CONNECT: a well-formed authority-form CONNECT is a valid interpretation
// (routing/`UnsupportedConnect` is a later stage, not claimed here).
proof fn p7_connect_valid_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let auth: Seq<u8> = seq![
        b'e', b'x', b'a', b'm', b'p', b'l', b'e', b'.', b'c', b'o', b'm',
        b':', b'4', b'4', b'3',
    ];
    let headers = seq![hdr(name_method(), m_connect()), hdr(name_authority(), auth)];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_authority(advance_header_state(st1, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: None::<Seq<u8>>,
        path: PathForm::Connect,
        authority: Some(auth),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 CONNECT malformed forms stay distinguishable: a syntactically valid
// authority missing its port is InvalidConnect, and a present `:scheme` is
// InvalidConnect.
proof fn p7_connect_malformed_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let missing_port = seq![hdr(name_method(), m_connect()), hdr(name_authority(), seq![b'a'])];
    let st1 = with_method(
        advance_header_state(initial_header_state(), name_method(), m_connect()),
        m_connect(),
    );
    let expected_form = HeaderResult::Err(HeaderError::InvalidConnect);
    assert(validate_headers_from(missing_port, 2, ctx, limits,
        with_authority(advance_header_state(st1, name_authority(), seq![b'a']), seq![b'a']))
        == expected_form);
    assert(validate_headers_from(missing_port, 1, ctx, limits, st1) == expected_form);
    assert(validate_headers_from(missing_port, 0, ctx, limits, initial_header_state())
        == expected_form);
    assert(validate_headers(missing_port, ctx, limits) == expected_form);

    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let auth: Seq<u8> = seq![b'a'];
    let connect_with_scheme = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), scheme),
        hdr(name_authority(), auth),
    ];
    let s1 = with_method(
        advance_header_state(initial_header_state(), name_method(), m_connect()),
        m_connect(),
    );
    let s2 = with_scheme(advance_header_state(s1, name_scheme(), scheme), scheme);
    let s3 = with_authority(advance_header_state(s2, name_authority(), auth), auth);
    assert(validate_headers_from(connect_with_scheme, 3, ctx, limits, s3) == expected_form);
    assert(validate_headers_from(connect_with_scheme, 2, ctx, limits, s2) == expected_form);
    assert(validate_headers_from(connect_with_scheme, 1, ctx, limits, s1) == expected_form);
    assert(validate_headers_from(connect_with_scheme, 0, ctx, limits, initial_header_state())
        == expected_form);
    assert(validate_headers(connect_with_scheme, ctx, limits) == expected_form);
}

// P7 extended CONNECT: `:protocol` with `:scheme`, `:path`, and `:authority`
// present is a valid interpretation (dispatch not claimed).
proof fn p7_extended_connect_valid_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let protocol: Seq<u8> = seq![
        b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't',
    ];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/', b'c', b'h', b'a', b't'];
    let auth: Seq<u8> = seq![
        b's', b'e', b'r', b'v', b'e', b'r', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e',
        b'.', b'c', b'o', b'm',
    ];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), protocol),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let s1 = with_method(
        advance_header_state(initial_header_state(), name_method(), m_connect()),
        m_connect(),
    );
    let s2 = with_protocol(advance_header_state(s1, name_protocol(), protocol), protocol);
    let s3 = with_scheme(advance_header_state(s2, name_scheme(), scheme), scheme);
    let s4 = with_path(advance_header_state(s3, name_path(), path), path);
    let s5 = with_authority(advance_header_state(s4, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: Some(scheme),
        path: PathForm::Origin(path),
        authority: Some(auth),
        protocol: Some(protocol),
    });
    assert(validate_headers_from(headers, 5, ctx, limits, s5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, s4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, s3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, s2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, s1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, initial_header_state()) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7 extended CONNECT missing `:scheme` is InvalidExtendedConnect.
proof fn p7_extended_connect_malformed_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let protocol: Seq<u8> = seq![
        b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't',
    ];
    let path: Seq<u8> = seq![b'/', b'c', b'h', b'a', b't'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), protocol),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let s1 = with_method(
        advance_header_state(initial_header_state(), name_method(), m_connect()),
        m_connect(),
    );
    let s2 = with_protocol(advance_header_state(s1, name_protocol(), protocol), protocol);
    let s3 = with_path(advance_header_state(s2, name_path(), path), path);
    let s4 = with_authority(advance_header_state(s3, name_authority(), auth), auth);
    let expected = HeaderResult::Err(HeaderError::InvalidExtendedConnect);
    assert(validate_headers_from(headers, 4, ctx, limits, s4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, s3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, s2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, s1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, initial_header_state()) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P7/P8 numeric bound: a zero header-count limit rejects the first field.
proof fn p7_header_count_limit_check() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_pseudo);
    reveal(is_pseudo_name);
    reveal(is_field_name);
    reveal(is_token_char);
    reveal(valid_method);
    reveal(is_alpha);
    reveal(is_scheme_char);
    reveal(valid_scheme);
    reveal(is_http_scheme);
    reveal(ascii_lower);
    reveal(contains_at);
    reveal(is_unreserved);
    reveal(is_sub_delim);
    reveal(valid_reg_name);
    reveal(valid_ip_literal);
    reveal(valid_authority_form);
    reveal(valid_authority);
    reveal(valid_host);
    reveal(valid_authority_port_required);
    reveal(valid_port);
    reveal(is_connection_specific);
    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 0,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let headers = seq![hdr(seq![b'x'], seq![b'y'])];
    let ctx = HeaderContext { uri_has_authority: true };
    let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount));
    assert(validate_headers_from(headers, 0, ctx, limits, initial_header_state()) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// P1/P8: the recursive validator's measure strictly decreases at each step
// (its `decreases (headers.len() - i)` clause, machine-checked by Verus).
proof fn p1_termination_measure_step(headers: Seq<Header>, i: int)
    requires 0 <= i < headers.len()
    ensures (headers.len() as int) - (i + 1) < (headers.len() as int) - i
{
}

// P8 work accounting: each visited field increments `count` by exactly one and
// the section-bytes accumulator by exactly `name + value + 32` (RFC 9114
// §4.2.2); the `with_*` state updates preserve the accounting.
proof fn p1_p8_traversal_accounting_check() {
    let st0 = initial_header_state();
    assert(st0.count == 0);
    assert(st0.section_bytes == 0);

    let method: Seq<u8> = m_get();
    let st1 = advance_header_state(st0, name_method(), method);
    assert(st1.count == st0.count + 1);
    assert(st1.count == 1);
    assert(st1.section_bytes == st0.section_bytes + name_method().len() + method.len() + 32);

    let st2 = with_method(st1, method);
    assert(st2.count == st1.count);
    assert(st2.section_bytes == st1.section_bytes);
    assert(st2.method == Some(method));

    let st3 = with_regular(advance_header_state(st2, seq![b'x'], seq![b'y']));
    assert(st3.count == st2.count + 1);
    assert(st3.count == 2);
    assert(st3.seen_regular);

    let st4 = with_host(st3, seq![b'a']);
    assert(st4.count == st3.count);
    assert(st4.section_bytes == st3.section_bytes);
    assert(st4.host == Some(seq![b'a']));
}

// --- Task 80/82: bounded authority derivation, exact presence equality -----
//
// The executable `derive_header_context`/`effective_context` derive the target
// authority fact solely from an exact `:authority` field in the bounded ordered
// prefix (at most `limits.max_headers`), taking no caller-supplied bit. These
// spec models mirror that bounded scan; P1/P8 bounds the work and P82 proves
// the effective fact equals exact bounded presence (both directions).

pub open spec fn k1_scan_authority(headers: Seq<Header>, i: int, limit: nat) -> bool
    decreases (headers.len() as int) - i
{
    if i < 0 || i >= (limit as int) || i >= (headers.len() as int) {
        false
    } else if headers[i].name == name_authority() {
        true
    } else {
        k1_scan_authority(headers, i + 1, limit)
    }
}

pub open spec fn k1_derive_authority(headers: Seq<Header>, limit: nat) -> bool {
    k1_scan_authority(headers, 0, limit)
}

// The finalisation fact: derived from headers only, no caller bit (Task 82).
pub open spec fn k1_effective_authority(headers: Seq<Header>, limit: nat) -> bool {
    k1_derive_authority(headers, limit)
}

// Exact bounded presence: some field inside the scan prefix is `:authority`.
pub open spec fn k1_authority_present(headers: Seq<Header>, limit: nat) -> bool {
    exists|j: int| 0 <= j < (headers.len() as int) && j < (limit as int)
        && headers[j].name == name_authority()
}

// Number of positions the bounded scan visits (P8 accounting measure).
pub open spec fn k1_scan_ops(headers: Seq<Header>, i: int, limit: nat) -> int
    decreases (headers.len() as int) - i
{
    if i < 0 || i >= (limit as int) || i >= (headers.len() as int) {
        0
    } else {
        1 + k1_scan_ops(headers, i + 1, limit)
    }
}

// P1/P8: the derivation visit count is bounded by the configured field-count
// limit and by the slice length; the scan cannot walk an oversized list.
proof fn p1_p8_bounded_derivation_scan(headers: Seq<Header>, limit: nat)
    ensures
        k1_scan_ops(headers, 0, limit) <= (limit as int),
        k1_scan_ops(headers, 0, limit) <= (headers.len() as int),
        k1_scan_ops(headers, 0, limit) >= 0,
{
    lemma_scan_ops_bound(headers, 0, limit);
}

proof fn lemma_scan_ops_bound(headers: Seq<Header>, i: int, limit: nat)
    requires
        0 <= i,
        i <= (headers.len() as int),
    ensures
        k1_scan_ops(headers, i, limit) >= 0,
        i <= (limit as int) ==> k1_scan_ops(headers, i, limit) <= (limit as int) - i,
        k1_scan_ops(headers, i, limit) <= (headers.len() as int) - i,
    decreases (headers.len() as int) - i,
{
    reveal_with_fuel(k1_scan_ops, 1);
    if i >= (limit as int) || i >= (headers.len() as int) {
    } else {
        lemma_scan_ops_bound(headers, i + 1, limit);
    }
}

// Soundness: a true derivation result witnesses an exact `:authority` field at
// a position inside the bounded prefix.
proof fn lemma_scan_authority_sound(headers: Seq<Header>, i: int, limit: nat)
    requires 0 <= i,
    ensures k1_scan_authority(headers, i, limit) ==>
        exists|j: int| i <= j < (headers.len() as int) && j < (limit as int)
            && headers[j].name == name_authority(),
    decreases (headers.len() as int) - i,
{
    reveal_with_fuel(k1_scan_authority, 1);
    if i >= (limit as int) || i >= (headers.len() as int) {
    } else if headers[i].name == name_authority() {
        assert(exists|j: int| i <= j < (headers.len() as int) && j < (limit as int)
            && headers[j].name == name_authority()) by {
            let j = i;
            assert(headers[j].name == name_authority());
        }
    } else {
        lemma_scan_authority_sound(headers, i + 1, limit);
    }
}

// The scan is monotone: finding authority at or after `j` also makes any
// earlier start position observe it (the scan stops at the first match).
proof fn lemma_scan_authority_monotone(headers: Seq<Header>, i: int, j: int, limit: nat)
    requires
        0 <= i <= j,
        j <= (headers.len() as int),
    ensures k1_scan_authority(headers, j, limit) ==> k1_scan_authority(headers, i, limit),
    decreases j - i,
{
    reveal_with_fuel(k1_scan_authority, 1);
    if i < j {
        if i >= (limit as int) || i >= (headers.len() as int) {
            // Scan from `i` is false; `j > i` is then also out of range.
            assert(!k1_scan_authority(headers, j, limit));
        } else if headers[i].name == name_authority() {
            // Already true at `i`.
        } else {
            lemma_scan_authority_monotone(headers, i + 1, j, limit);
        }
    }
}

// A concrete witness position implies the scan observes it from index 0.
proof fn lemma_scan_authority_witness(headers: Seq<Header>, j: int, limit: nat)
    requires
        0 <= j < (headers.len() as int),
        j < (limit as int),
        headers[j].name == name_authority(),
    ensures k1_scan_authority(headers, 0, limit),
{
    reveal_with_fuel(k1_scan_authority, 1);
    lemma_scan_authority_monotone(headers, 0, j, limit);
}

// P82 (Task 82): the effective finalisation fact EQUALS exact bounded
// `:authority` presence, in both directions. A present `:authority` is never
// rejected, and `host` alone never creates authority, with no caller bit in
// between.
proof fn p82_authority_presence_equality(headers: Seq<Header>, limit: nat)
    ensures k1_effective_authority(headers, limit)
        <==> k1_authority_present(headers, limit),
{
    reveal(k1_effective_authority);
    reveal(k1_authority_present);
    reveal(k1_derive_authority);
    if k1_effective_authority(headers, limit) {
        lemma_scan_authority_sound(headers, 0, limit);
    }
    if k1_authority_present(headers, limit) {
        let j = choose|j: int| 0 <= j < (headers.len() as int) && j < (limit as int)
            && headers[j].name == name_authority();
        lemma_scan_authority_witness(headers, j, limit);
    }
}

// Corollary: `host` alone (no `:authority` in the prefix) yields no authority,
// so a host-only non-HTTP request is rejected as AuthorityNotAllowed.
proof fn p82_host_alone_has_no_authority(headers: Seq<Header>, limit: nat)
    requires !k1_authority_present(headers, limit),
    ensures !k1_effective_authority(headers, limit),
{
    reveal(k1_effective_authority);
    reveal(k1_authority_present);
    reveal(k1_derive_authority);
    if k1_effective_authority(headers, limit) {
        lemma_scan_authority_sound(headers, 0, limit);
    }
}

} // mod k1_headers_p7

} // verus!
