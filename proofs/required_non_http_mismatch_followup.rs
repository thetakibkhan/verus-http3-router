// Verus-only example for the remaining §11.3 row left unrun by Amendment 30:
// a non-`http`/`https` scheme carrying both `:authority` and `host` with
// differing values, under `HeaderContext.uri_has_authority = false`.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing is
// copied, redefined, or weakened. This is a spec example, not a P1-P8 theorem.
//
// Spec basis (§8.3, docs/formal-specification.md lines 386-390): for a scheme
// without mandatory authority, when the adapter's `uri_has_authority` fact is
// false a present `:authority`/`host` is rejected with `AuthorityNotAllowed`.
// In the live `finalize_ordinary`, that presence check is the outer `else`
// branch and runs before `authority_host_check`, so the differing values never
// reach the `AuthorityHostMismatch` rule. The validator therefore selects
// `AuthorityNotAllowed`; no new multi-defect precedence is decided.
//
// Verify this function once, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_non_http_mismatch_followup \
//     --verify-function non_http_mismatch_not_allowed \
//     proofs/required_non_http_mismatch_followup.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_non_http_mismatch_followup {
use crate::reference::*;
use vstd::prelude::*;

// §8.3: non-http scheme, `uri_has_authority=false`, both `:authority` and `host`
// present and differing. The authority-not-allowed branch precedes the
// authority/host compatibility helper, so the exact selected result is
// `Err(AuthorityNotAllowed)`.
proof fn non_http_mismatch_not_allowed() {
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

    let method: Seq<u8> = seq![b'G', b'E', b'T'];
    let scheme: Seq<u8> = seq![b'f', b't', b'p'];
    let path: Seq<u8> = seq![b'/', b'a'];
    let auth: Seq<u8> = seq![b'a'];
    let host_value: Seq<u8> = seq![b'b'];
    let headers = seq![
        hdr(name_method(), method),
        hdr(name_scheme(), scheme),
        hdr(name_path(), path),
        hdr(name_authority(), auth),
        hdr(name_host(), host_value),
    ];
    let ctx = HeaderContext { uri_has_authority: false };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), method), method);
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_path(advance_header_state(st2, name_path(), path), path);
    let st4 = with_authority(advance_header_state(st3, name_authority(), auth), auth);
    let st5 = with_regular(with_host(
        advance_header_state(st4, name_host(), host_value),
        host_value,
    ));

    // Both forms are present, differ, and the target disclaims authority.
    assert(ctx.uri_has_authority == false);
    assert(auth != host_value);
    assert(st4.authority == Some(auth));
    assert(st5.authority == Some(auth));
    assert(st5.host == Some(host_value));

    let expected = HeaderResult::Err(HeaderError::AuthorityNotAllowed);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

} // mod required_non_http_mismatch_followup

} // verus!
