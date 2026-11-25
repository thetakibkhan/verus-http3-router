// Verus-only follow-up for the `Limit(MethodBytes)` gap recorded by
// .herdsman/verified-http3-router-2026-11-24/reports/header-duplicates-limits.md.
//
// The earlier `method_bytes_limit_check` failed because the `:method` branch sits
// behind the shared pre-branch gates (count, name/value/section bytes, lowercase
// name, field-value, pseudo, pseudo-name, name equality, duplicate-state). This
// helper discharges those branch facts separately, then pins the exact typed
// result `Err(HeaderError::Limit(LimitKind::MethodBytes))`.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in it
// is copied, redefined, or weakened. This is a spec example, not a P1-P8 theorem.
//
// Run the single selected function once, e.g.:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_method_limit_followup \
//     --verify-function method_bytes_limit_check \
//     proofs/required_method_limit_followup.rs

use vstd::prelude::*;

include!("routing-spec.rs");

verus! {

pub mod required_method_limit_followup {
    use super::*;

    // §8.1: a `:method` value longer than `max_method_bytes` is rejected with
    // `Limit(MethodBytes)` before `valid_method` is consulted. The value `GET`
    // (length 3) exceeds `max_method_bytes: 2`; every input carries exactly one
    // defect, so no cross-defect precedence is inferred.
    proof fn method_bytes_limit_check() {
        // Targeted unfolding only for the recursive helpers used by the gates.
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 16);
        reveal_with_fuel(field_value_ok_from, 16);
        reveal_with_fuel(all_token_chars, 16);
        reveal(is_pseudo);
        reveal(is_pseudo_name);

        let name = name_method();
        let value: Seq<u8> = seq![b'G', b'E', b'T'];
        let headers = seq![hdr(name, value)];
        let limits = Limits {
            max_path_bytes: 8192,
            max_path_segments: 256,
            max_segment_bytes: 2048,
            max_headers: 128,
            max_header_name_bytes: 256,
            max_header_value_bytes: 8192,
            max_method_bytes: 2,
            max_header_section_bytes: 65536,
            max_routes: 4096,
            max_pattern_segments: 256,
            max_pattern_bytes: 8192,
        };
        let ctx = HeaderContext { uri_has_authority: true };
        let st0 = initial_header_state();

        // Pre-branch gates: one header, within count/name/value/section limits.
        assert(headers.len() == 1);
        assert(st0.count == 0);
        assert(st0.section_bytes == 0);
        assert(st0.seen_regular == false);
        assert(st0.method.is_none());
        assert(st0.count + 1 <= limits.max_headers);
        assert(name.len() <= limits.max_header_name_bytes);
        assert(value.len() <= limits.max_header_value_bytes);
        assert(st0.section_bytes + name.len() + value.len() + 32
            <= limits.max_header_section_bytes);

        // Pseudo branch gates: lowercase, valid field value, `:method`, no earlier
        // `:method`, and the over-limit value.
        assert(is_lower_name(name));
        assert(field_value_ok(value));
        assert(is_pseudo(name));
        assert(is_pseudo_name(name));
        assert(name == name_method());
        assert(value.len() > limits.max_method_bytes);

        let expected = HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes));
        assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
        assert(validate_headers(headers, ctx, limits) == expected);
    }
}

} // verus!
