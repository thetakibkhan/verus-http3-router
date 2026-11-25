// Verus-only follow-up for the `:protocol` `Limit(MethodBytes)` case left open by
// .herdsman/verified-http3-router-2026-11-24/reports/method-limit-followup.md
// (that report proved the `:method` over-limit guard; the `:protocol` branch that
// reuses the same `max_method_bytes` guard was not asserted).
//
// §8.1: an extended CONNECT request carries `:method: CONNECT`. The `:protocol`
// pseudo-header value is checked against `max_method_bytes` and, when over, is
// rejected with `Limit(MethodBytes)` before `valid_method` is consulted. Here
// `CONNECT` (length 7) is at the selected limit 7, so the method gate passes, and
// the valid token protocol `websocket` (length 9) exceeds the limit.
//
// Exact input set: `:method: CONNECT`, `:scheme: https`, `:path: /chat`,
// `:protocol: websocket`, `:authority: good.example` — a well-formed extended
// CONNECT header prefix. The defect fires while scanning the `:protocol` header,
// so only the gates ahead of it are discharged; nothing after it is reached.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in it
// is copied, redefined, or weakened. This is a spec example, not a P1-P8 theorem.
//
// Run the single selected function once, e.g.:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_protocol_limit_followup \
//     --verify-function protocol_method_bytes_limit_check \
//     proofs/required_protocol_limit_followup.rs

use vstd::prelude::*;

include!("routing-spec.rs");

verus! {

pub mod required_protocol_limit_followup {
    use super::*;

    proof fn protocol_method_bytes_limit_check() {
        // Targeted unfolding only for the recursive helpers used by the gates.
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 32);
        reveal_with_fuel(field_value_ok_from, 32);
        reveal_with_fuel(all_token_chars, 32);
        reveal_with_fuel(all_scheme_chars, 8);
        reveal(is_pseudo);
        reveal(is_pseudo_name);
        reveal(valid_method);

        let method = m_connect();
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
        let limits = Limits {
            max_path_bytes: 8192,
            max_path_segments: 256,
            max_segment_bytes: 2048,
            max_headers: 128,
            max_header_name_bytes: 256,
            max_header_value_bytes: 8192,
            max_method_bytes: 7,
            max_header_section_bytes: 65536,
            max_routes: 4096,
            max_pattern_segments: 256,
            max_pattern_bytes: 8192,
        };
        let ctx = HeaderContext { uri_has_authority: true };
        let st0 = initial_header_state();
        let st1 = with_method(advance_header_state(st0, name_method(), method), method);
        let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
        let st3 = with_path(advance_header_state(st2, name_path(), path), path);

        // `:method` gate passes: CONNECT has length exactly at the limit and is a
        // valid method token, so the scan proceeds to the next header.
        assert(method.len() == 7);
        assert(method.len() <= limits.max_method_bytes);
        assert(valid_method(method));

        // `:scheme` gate passes: a valid scheme, so the scan proceeds.
        assert(valid_scheme(scheme));

        // `:protocol` branch gates: lowercase name, valid field value, a defined
        // pseudo-name, no earlier `:protocol` (st3.protocol is none), and an
        // over-limit value.
        assert(is_lower_name(name_protocol()));
        assert(field_value_ok(protocol));
        assert(is_pseudo(name_protocol()));
        assert(is_pseudo_name(name_protocol()));
        assert(protocol.len() == 9);
        assert(protocol.len() > limits.max_method_bytes);

        let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes));
        assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
        assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
        assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
        assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
        assert(validate_headers(headers, ctx, limits) == expected);
    }
}

} // verus!
