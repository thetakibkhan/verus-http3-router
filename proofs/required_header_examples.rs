// Verus-only required header/CONNECT examples for the formal spec (Finding 6).
// Imports the live reference model in `proofs/routing-spec.rs`; no definitions
// are copied or weakened. Expected outcomes are the ones stated in
// docs/formal-specification.md §8.2-8.4 and §11.3.
//
// Verify one function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_header_examples \
//     --verify-function pseudo_missing_path proofs/required_header_examples.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_header_examples {
use crate::reference::*;
use vstd::prelude::*;

// §8.2/§8.3: ordinary request omitting :path -> MissingPseudo.
proof fn pseudo_missing_path() {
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
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_authority(advance_header_state(st2, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::MissingPseudo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: no :method -> MissingPseudo.
proof fn pseudo_missing_method() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_scheme(advance_header_state(st0, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st2 = with_path(advance_header_state(st1, name_path(), seq![b'/']), seq![b'/']);
    let st3 = with_authority(advance_header_state(st2, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::MissingPseudo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: no :scheme on an ordinary request -> MissingPseudo.
proof fn pseudo_missing_scheme() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_path(advance_header_state(st1, name_path(), seq![b'/']), seq![b'/']);
    let st3 = with_authority(advance_header_state(st2, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::MissingPseudo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: duplicate :method -> DuplicatePseudo.
proof fn pseudo_duplicate_method() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let expected = HeaderResult::Err(HeaderError::DuplicatePseudo);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: duplicate :path -> DuplicatePseudo.
proof fn pseudo_duplicate_path() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_path(), seq![b'/']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let expected = HeaderResult::Err(HeaderError::DuplicatePseudo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: duplicate :authority -> DuplicatePseudo.
proof fn pseudo_duplicate_authority() {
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
        hdr(name_authority(), seq![b'a']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::DuplicatePseudo);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: a pseudo-header after a regular field -> PseudoAfterRegular.
proof fn pseudo_after_regular() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);

    let headers = seq![
        hdr(seq![b'x'], seq![b'y']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_regular(advance_header_state(st0, seq![b'x'], seq![b'y']));
    let expected = HeaderResult::Err(HeaderError::PseudoAfterRegular);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: uppercase field name `Host` -> UppercaseFieldName.
proof fn uppercase_field_name() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);

    let headers = seq![
        hdr(seq![b'H', b'o', b's', b't'], seq![b'a']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let expected = HeaderResult::Err(HeaderError::UppercaseFieldName);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: empty :authority -> EmptyAuthority.
proof fn authority_empty() {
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
        hdr(name_authority(), Seq::<u8>::empty()),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let expected = HeaderResult::Err(HeaderError::EmptyAuthority);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: :authority=user@example.com -> AuthorityUserinfo.
proof fn authority_userinfo() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);

    let auth: Seq<u8> = seq![b'u', b's', b'e', b'r', b'@', b'e', b'x', b'a', b'm', b'p', b'l', b'e'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let expected = HeaderResult::Err(HeaderError::AuthorityUserinfo);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: :status in a request -> UndefinedPseudo (response-only pseudo).
proof fn pseudo_status_undefined() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let status: Seq<u8> = seq![b':', b's', b't', b'a', b't', b'u', b's'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(status, seq![b'2', b'0', b'0']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::UndefinedPseudo);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.2: undefined pseudo name :foo -> UndefinedPseudo.
proof fn pseudo_undefined_name() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let foo: Seq<u8> = seq![b':', b'f', b'o', b'o'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(foo, seq![b'x']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::UndefinedPseudo);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: connection: keep-alive -> ConnectionSpecific.
proof fn connection_specific_field() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let value: Seq<u8> = seq![b'k', b'e', b'e', b'p', b'-', b'a', b'l', b'i', b'v', b'e'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_connection(), value),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::ConnectionSpecific);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: transfer-encoding: chunked -> ConnectionSpecific.
proof fn transfer_encoding_field() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let value: Seq<u8> = seq![b'c', b'h', b'u', b'n', b'k', b'e', b'd'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_transfer_encoding(), value),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::ConnectionSpecific);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: te: gzip -> InvalidTe (only `trailers` is allowed).
proof fn te_invalid_value() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let value: Seq<u8> = seq![b'g', b'z', b'i', b'p'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_te(), value),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidTe);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: te: trailers -> valid request.
proof fn te_trailers_valid() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let te: Seq<u8> = seq![b't', b'r', b'a', b'i', b'l', b'e', b'r', b's'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_te(), te),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let st5 = with_regular(advance_header_state(st4, name_te(), te));
    let expected = HeaderResult::Ok(ValidRequest {
        method: seq![b'G', b'E', b'T'],
        scheme: Some(seq![b'h', b't', b't', b'p', b's']),
        path: PathForm::Origin(seq![b'/']),
        authority: Some(seq![b'a']),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1/§10.3: field value containing NUL -> InvalidFieldValue.
proof fn field_value_nul() {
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
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b'x'], seq![0]),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidFieldValue);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1/§10.3: field value containing CR -> InvalidFieldValue.
proof fn field_value_cr() {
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
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b'x'], seq![b'\r']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidFieldValue);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1/§10.3: field value containing LF -> InvalidFieldValue.
proof fn field_value_lf() {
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
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b'x'], seq![b'\n']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidFieldValue);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: ordinary CONNECT with :scheme -> InvalidConnect.
proof fn connect_with_scheme() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(all_digits_from, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);
    reveal(finalize_headers);
    reveal(finalize_connect);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_authority(), seq![b'a', b':', b'4', b'4', b'3']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_authority(advance_header_state(st2, name_authority(), seq![b'a', b':', b'4', b'4', b'3']), seq![b'a', b':', b'4', b'4', b'3']);
    let expected = HeaderResult::Err(HeaderError::InvalidConnect);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: ordinary CONNECT with :path -> InvalidConnect.
proof fn connect_with_path() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_digits_from, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);
    reveal(finalize_headers);
    reveal(finalize_connect);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a', b':', b'4', b'4', b'3']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_path(advance_header_state(st1, name_path(), seq![b'/']), seq![b'/']);
    let st3 = with_authority(advance_header_state(st2, name_authority(), seq![b'a', b':', b'4', b'4', b'3']), seq![b'a', b':', b'4', b'4', b'3']);
    let expected = HeaderResult::Err(HeaderError::InvalidConnect);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: ordinary CONNECT missing :authority -> InvalidConnect.
proof fn connect_missing_authority() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal(finalize_headers);
    reveal(finalize_connect);

    let headers = seq![hdr(name_method(), m_connect())];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let expected = HeaderResult::Err(HeaderError::InvalidConnect);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: valid extended CONNECT (single :protocol, :scheme, :path, :authority)
// -> HeaderResult::Ok(ValidRequest) with PathForm::Origin.
proof fn extended_connect_valid() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal(finalize_headers);
    reveal(finalize_connect);
    reveal(authority_host_compatible);

    let proto: Seq<u8> = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/', b'c', b'h', b'a', b't'];
    let auth: Seq<u8> = seq![b's', b'e', b'r', b'v', b'e', b'r', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e', b'.', b'c', b'o', b'm'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), proto),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_protocol(advance_header_state(st1, name_protocol(), proto), proto);
    let st3 = with_scheme(advance_header_state(st2, name_scheme(), scheme), scheme);
    let st4 = with_path(advance_header_state(st3, name_path(), path), path);
    let st5 = with_authority(advance_header_state(st4, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: Some(scheme),
        path: PathForm::Origin(path),
        authority: Some(auth),
        protocol: Some(proto),
    });
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: extended CONNECT missing :scheme -> InvalidExtendedConnect.
proof fn extended_missing_scheme() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);
    reveal(finalize_headers);
    reveal(finalize_connect);

    let proto: Seq<u8> = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), proto),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_protocol(advance_header_state(st1, name_protocol(), proto), proto);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidExtendedConnect);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: extended CONNECT missing :path -> InvalidExtendedConnect.
proof fn extended_missing_path() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);
    reveal(finalize_headers);
    reveal(finalize_connect);

    let proto: Seq<u8> = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), proto),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_protocol(advance_header_state(st1, name_protocol(), proto), proto);
    let st3 = with_scheme(advance_header_state(st2, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st4 = with_authority(advance_header_state(st3, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidExtendedConnect);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: :protocol on a non-CONNECT method -> InvalidProtocol.
proof fn protocol_non_connect() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);
    reveal(finalize_headers);

    let proto: Seq<u8> = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_protocol(), proto),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_protocol(advance_header_state(st1, name_protocol(), proto), proto);
    let st3 = with_scheme(advance_header_state(st2, name_scheme(), seq![b'h', b't', b't', b'p']), seq![b'h', b't', b't', b'p']);
    let st4 = with_path(advance_header_state(st3, name_path(), seq![b'/']), seq![b'/']);
    let st5 = with_authority(advance_header_state(st4, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidProtocol);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: header count over max_headers -> Limit(HeaderCount).
proof fn header_count_limit() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 3,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']), seq![b'h', b't', b't', b'p', b's']);
    let st3 = with_path(advance_header_state(st2, name_path(), seq![b'/']), seq![b'/']);
    let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount));
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.1: section size over max_header_section_bytes -> Limit(HeaderSectionBytes).
proof fn header_section_size_limit() {
    reveal_with_fuel(validate_headers_from, 1);

    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 128,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 40,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let headers = seq![hdr(name_method(), seq![b'G', b'E', b'T'])];
    let ctx = HeaderContext { uri_has_authority: true };
    let st0 = initial_header_state();
    let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderSectionBytes));
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

} // mod required_header_examples

} // verus!
