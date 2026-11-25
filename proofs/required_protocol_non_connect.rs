// Verus-only example for §8.1: a valid `:protocol` value on a method other than
// CONNECT is rejected with `InvalidProtocol`.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in it
// is copied, redefined, or weakened. This is one concrete spec example, not a P1-P8
// theorem and not a universal claim, and it infers no cross-defect precedence.
//
// Input: `:method: GET`, `:scheme: https`, `:path: /chat`, `:protocol: websocket`,
// `:authority: good.example`. Every header passes its own gate under the default
// limits, so the only defect is the model-level rule in `finalize_headers` that a
// present `:protocol` is only permitted with `CONNECT`.
//
// Run the single selected function once, e.g.:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_protocol_non_connect \
//     --verify-function protocol_non_connect_reject_check \
//     proofs/required_protocol_non_connect.rs

use vstd::prelude::*;

include!("routing-spec.rs");

verus! {

pub mod required_protocol_non_connect {
    use super::*;

    proof fn protocol_non_connect_reject_check() {
        // Targeted unfolding only for the recursive helpers used by the gates.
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
        reveal(valid_method);
        reveal(valid_scheme);
        reveal(valid_authority);
        reveal(finalize_headers);

        let method = seq![b'G', b'E', b'T'];
        let scheme = seq![b'h', b't', b't', b'p', b's'];
        let path = seq![b'/', b'c', b'h', b'a', b't'];
        let protocol = seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'];
        let authority = seq![
            b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e',
        ];
        let headers = seq![
            hdr(name_method(), method),
            hdr(name_scheme(), scheme),
            hdr(name_path(), path),
            hdr(name_protocol(), protocol),
            hdr(name_authority(), authority),
        ];
        let ctx = HeaderContext { uri_has_authority: true };
        let limits = default_limits();
        let st0 = initial_header_state();
        let st1 = with_method(advance_header_state(st0, name_method(), method), method);
        let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
        let st3 = with_path(advance_header_state(st2, name_path(), path), path);
        let st4 = with_protocol(
            advance_header_state(st3, name_protocol(), protocol), protocol);
        let st5 = with_authority(
            advance_header_state(st4, name_authority(), authority), authority);

        // The method is valid and not CONNECT; the protocol token is valid and
        // within `max_method_bytes`, so the per-header gates all pass.
        assert(method != m_connect());
        assert(valid_method(method));
        assert(valid_scheme(scheme));
        assert(valid_method(protocol));
        assert(protocol.len() <= limits.max_method_bytes);
        assert(valid_authority(authority));

        // Exact model outcome: a present protocol on a non-CONNECT method.
        let expected = HeaderResult::Err(HeaderError::InvalidProtocol);
        assert(finalize_headers(ctx, st5) == expected);
        assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
        assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
        assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
        assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
        assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
        assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
        assert(validate_headers(headers, ctx, limits) == expected);
    }
}

} // verus!
