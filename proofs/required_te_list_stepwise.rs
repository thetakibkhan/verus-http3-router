// Verus-only stepwise follow-up for the concrete `te: trailers, deflate` case
// recorded as unverified in
// .herdsman/verified-http3-router-2026-11-24/reports/te-list-followup.md.
//
// Section 8.1 allows `te` only with the exact value `trailers`, and the live
// validator compares the whole value against `value_trailers()`, so the list
// below selects `Err(HeaderError::InvalidTe)`. The earlier attempt failed at the
// `:scheme` step because the shared gates ahead of the `te` branch were not
// discharged separately. This helper states those pseudo-header, scheme, path,
// and authority facts explicitly before pinning the exact typed result.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in
// it is copied, redefined, or weakened. This input carries exactly one defect,
// so no cross-defect precedence is inferred. This is a spec example, not a
// P1-P8 theorem or E02 approval.
//
// Run the single selected function once, e.g.:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_te_list_stepwise \
//     --verify-function te_list_stepwise_invalid_check \
//     proofs/required_te_list_stepwise.rs

use vstd::prelude::*;

include!("routing-spec.rs");

verus! {

pub mod required_te_list_stepwise {
    use super::*;

    proof fn te_list_stepwise_invalid_check() {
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
            b',', b' ', b'd', b'e', b'f', b'l', b'a', b't', b'e',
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

        // Shared pre-branch gates: five headers, all within the count,
        // name/value, and section-byte limits.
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

        // Earlier state facts carried into the `te` step.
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
        assert(name_te() == name_te());
        assert(te_value != value_trailers());

        let expected = HeaderResult::Err(HeaderError::InvalidTe);
        assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
        assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
        assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
        assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
        assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
        assert(validate_headers(headers, ctx, limits) == expected);
    }
}

} // verus!
