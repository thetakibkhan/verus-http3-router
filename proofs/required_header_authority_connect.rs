// Verus-only required examples for the remaining authority and extended-CONNECT
// rows of docs/formal-specification.md §8.2-8.4 / §11.3 that the Amendment 29
// header report left pending.
//
// The live reference model is imported from proofs/routing-spec.rs; no definition
// is copied, redefined, or weakened. Each expected outcome below is the exact
// typed result fixed by the approved spec text:
//   - §8.4: extended CONNECT with an invalid path form is `InvalidExtendedConnect`;
//   - §8.4: extended CONNECT with a bracketed IP-literal authority is a valid form;
//   - §8.3: non-http scheme, `uri_has_authority=false`, present `:authority`/`host`
//     is `AuthorityNotAllowed`;
//   - §8.3: ordinary http/https with neither `:authority` nor `host` is
//     `MissingAuthority`.
//
// The non-http `:authority` vs `host` *mismatch* case is NOT asserted here: §11.3
// lists it as still-pending and fixes no exact expected result, so encoding one
// would change the contract. See the task report.
//
// Verify one function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_header_authority_connect \
//     --verify-function extended_connect_asterisk_path_reject \
//     proofs/required_header_authority_connect.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_header_authority_connect {
use crate::reference::*;
use vstd::prelude::*;

// §8.4: extended CONNECT with `:path=*` is an invalid path form.
// `finalize_connect` rejects a non-origin-form path (not leading with `/`, or
// exactly `*`) with `InvalidExtendedConnect`.
proof fn extended_connect_asterisk_path_reject() {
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
    let star: Seq<u8> = seq![b'*'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), proto),
        hdr(name_scheme(), scheme),
        hdr(name_path(), star),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_protocol(advance_header_state(st1, name_protocol(), proto), proto);
    let st3 = with_scheme(advance_header_state(st2, name_scheme(), scheme), scheme);
    let st4 = with_path(advance_header_state(st3, name_path(), star), star);
    let st5 = with_authority(advance_header_state(st4, name_authority(), auth), auth);
    let expected = HeaderResult::Err(HeaderError::InvalidExtendedConnect);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.4: extended CONNECT with a bracketed IP-literal authority is a valid form.
// `[::1]:443` passes `valid_authority` (bracket framing, nonempty interior,
// numeric port); the result is the full `Ok(ValidRequest)` value.
proof fn extended_connect_ip_literal_authority_valid() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 16);
    reveal(finalize_headers);
    reveal(finalize_connect);
    reveal(authority_host_compatible);

    let proto: Seq<u8> = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/', b'c', b'h', b'a', b't'];
    let auth: Seq<u8> = seq![b'[', b':', b':', b'1', b']', b':', b'4', b'4', b'3'];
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

// §8.3: non-http scheme with `uri_has_authority=false` and a present `:authority`
// is rejected with `AuthorityNotAllowed`.
proof fn non_http_authority_not_allowed() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_http_scheme);
    reveal(scheme_eq_ci);
    reveal(finalize_headers);
    reveal(finalize_ordinary);

    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let auth: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: false };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);
    let expected = HeaderResult::Err(HeaderError::AuthorityNotAllowed);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: non-http scheme with `uri_has_authority=false` and a present `host` is
// rejected with `AuthorityNotAllowed`.
proof fn non_http_host_not_allowed() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_http_scheme);
    reveal(scheme_eq_ci);
    reveal(finalize_headers);
    reveal(finalize_ordinary);

    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let host: Seq<u8> = seq![b'a'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_host(), host),
    ];
    let ctx = HeaderContext { uri_has_authority: false };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_regular(with_host(advance_header_state(st3, name_host(), host), host));
    let expected = HeaderResult::Err(HeaderError::AuthorityNotAllowed);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

// §8.3: ordinary http/https request carrying neither `:authority` nor `host` is
// rejected with `MissingAuthority`.
proof fn http_missing_authority_reject() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal(is_http_scheme);
    reveal(scheme_eq_ci);
    reveal(finalize_headers);
    reveal(finalize_ordinary);

    let scheme: Seq<u8> = seq![b'h', b't', b't', b'p', b's'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']), seq![b'G', b'E', b'T']);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let expected = HeaderResult::Err(HeaderError::MissingAuthority);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

} // mod required_header_authority_connect

} // verus!
