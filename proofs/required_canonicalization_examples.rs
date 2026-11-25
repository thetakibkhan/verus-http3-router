// Verus-only adversarial path/canonicalization examples for the formal spec.
// Imports the live reference model in `proofs/routing-spec.rs`; no definitions
// are copied or weakened. Expected outcomes are the ones stated in
// docs/formal-specification.md Section 11.1 and Section 5.4.
//
// Verify one function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_canonicalization_examples \
//     --verify-function c_dotdot_pop_ab proofs/required_canonicalization_examples.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_canonicalization_examples {
use crate::reference::*;
use vstd::prelude::*;

// /a/../b -> Ok((["b"], false))
proof fn c_dotdot_pop_ab() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.', b'.', b'/', b'b'], default_limits())
        == CanonResult::Ok(CanonicalPath { segments: seq![seq![b'b']], trailing_slash: false })) by (compute);
}

// /%2e%2e/ -> Err(RootEscape)
proof fn c_encoded_dotdot_root_escape() {
    assert(canonicalize(seq![b'/', b'%', b'2', b'e', b'%', b'2', b'e', b'/'], default_limits())
        == CanonResult::Err(PathError::RootEscape)) by (compute);
}

// //x -> Ok((["x"], false))
proof fn c_repeated_sep_leading() {
    assert(canonicalize(seq![b'/', b'/', b'x'], default_limits())
        == CanonResult::Ok(CanonicalPath { segments: seq![seq![b'x']], trailing_slash: false })) by (compute);
}

// /%2F -> Err(EncodedSlash)
proof fn c_encoded_slash_upper() {
    assert(canonicalize(seq![b'/', b'%', b'2', b'F'], default_limits())
        == CanonResult::Err(PathError::EncodedSlash)) by (compute);
}

// /%2f -> Err(EncodedSlash)
proof fn c_encoded_slash_lower() {
    assert(canonicalize(seq![b'/', b'%', b'2', b'f'], default_limits())
        == CanonResult::Err(PathError::EncodedSlash)) by (compute);
}

// /%5C -> Err(EncodedBackslash)
proof fn c_encoded_backslash_upper() {
    assert(canonicalize(seq![b'/', b'%', b'5', b'C'], default_limits())
        == CanonResult::Err(PathError::EncodedBackslash)) by (compute);
}

// /%5c -> Err(EncodedBackslash)
proof fn c_encoded_backslash_lower() {
    assert(canonicalize(seq![b'/', b'%', b'5', b'c'], default_limits())
        == CanonResult::Err(PathError::EncodedBackslash)) by (compute);
}

// /% -> Err(MalformedEscape)
proof fn c_invalid_percent_truncated_1() {
    assert(canonicalize(seq![b'/', b'%'], default_limits())
        == CanonResult::Err(PathError::MalformedEscape)) by (compute);
}

// /%2 -> Err(MalformedEscape)
proof fn c_invalid_percent_truncated_2() {
    assert(canonicalize(seq![b'/', b'%', b'2'], default_limits())
        == CanonResult::Err(PathError::MalformedEscape)) by (compute);
}

// /%zz -> Err(MalformedEscape)
proof fn c_invalid_percent_nonhex() {
    assert(canonicalize(seq![b'/', b'%', b'z', b'z'], default_limits())
        == CanonResult::Err(PathError::MalformedEscape)) by (compute);
}

// /A/B -> Ok((["A","B"], false)); case is preserved, not folded
proof fn c_mixed_case_preserved() {
    assert(canonicalize(seq![b'/', b'A', b'/', b'B'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'A'], seq![b'B']], trailing_slash: false,
        })) by (compute);
}

// /a/b -> Ok((["a","b"], false)); /a/b/ -> Ok((["a","b"], true))
proof fn c_strict_trailing_slash() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'b'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a'], seq![b'b']], trailing_slash: false,
        })) by (compute);
    assert(canonicalize(seq![b'/', b'a', b'/', b'b', b'/'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a'], seq![b'b']], trailing_slash: true,
        })) by (compute);
}

// /x/../y?/../z -> Ok((["y"], false)); query is split before decode and not routed
proof fn c_query_dot_interaction() {
    assert(canonicalize(
        seq![b'/', b'x', b'/', b'.', b'.', b'/', b'y', b'?', b'/', b'.', b'.', b'/', b'z'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'y']], trailing_slash: false,
    })) by (compute);
}

// /.. -> Err(RootEscape)
proof fn c_root_escape_bare_dotdot() {
    assert(canonicalize(seq![b'/', b'.', b'.'], default_limits())
        == CanonResult::Err(PathError::RootEscape)) by (compute);
}

// /a//b -> Ok((["a","b"], false))
proof fn c_repeated_sep_interior() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'/', b'b'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a'], seq![b'b']], trailing_slash: false,
        })) by (compute);
}

// /%252F -> Err(ResidualEscape); one decode leaves residual %2F text
proof fn c_residual_escape() {
    assert(canonicalize(seq![b'/', b'%', b'2', b'5', b'2', b'F'], default_limits())
        == CanonResult::Err(PathError::ResidualEscape)) by (compute);
}

} // mod required_canonicalization_examples

} // verus!
