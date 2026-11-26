// Verus-only boundary examples for the canonicalization rows that are still
// unverified and block PRD Section 5 items 1 and 2 (see
// docs/formal-specification.md Section 11.1 and
// .herdsman/verified-http3-router-2026-11-24/reports/deferred-decisions.md).
//
// These are examples of the behavior currently proposed in
// docs/formal-specification.md Sections 5.1-5.4 and 11.1. They are NOT approved
// policy, NOT P1/P4 theorem proofs, and NOT E02 evidence. The expected outcomes
// are the ones already written in the PRD/spec; nothing is invented here.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in
// it is copied, redefined, or weakened.
//
// Rows that already have a current-snapshot passing proof are omitted (not
// repeated); the report cites them:
//   doubled separators  -> proofs/required_canonicalization_examples.rs
//                          `c_repeated_sep_leading` (`//x`),
//                          `c_repeated_sep_interior` (`/a//b`)
//   encoded slash       -> `c_encoded_slash_upper` (`/%2F`),
//                          `c_encoded_slash_lower` (`/%2f`)
//   encoded backslash   -> `c_encoded_backslash_upper` (`/%5C`),
//                          `c_encoded_backslash_lower` (`/%5c`)
//
// Verify one selected function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_canonicalization_deferred_examples \
//     --verify-function d_literal_percent proofs/required_canonicalization_deferred_examples.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_canonicalization_deferred_examples {
use crate::reference::*;
use vstd::prelude::*;

// /%25 -> Ok((["%"], false)); one decode leaves a literal percent as path data.
proof fn d_literal_percent() {
    assert(canonicalize(seq![b'/', b'%', b'2', b'5'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'%']], trailing_slash: false,
        })) by (compute);
}

// /%FF -> Err(InvalidUtf8); 0xFF is not a valid UTF-8 lead byte.
proof fn d_invalid_utf8_ff() {
    assert(canonicalize(seq![b'/', b'%', b'F', b'F'], default_limits())
        == CanonResult::Err(PathError::InvalidUtf8)) by (compute);
}

// /%C0%AF -> Err(InvalidUtf8); 0xC0 is an overlong UTF-8 lead byte.
proof fn d_overlong_utf8_c0af() {
    assert(canonicalize(seq![b'/', b'%', b'C', b'0', b'%', b'A', b'F'], default_limits())
        == CanonResult::Err(PathError::InvalidUtf8)) by (compute);
}

// /%00 -> Err(Nul); encoded NUL is rejected during decoding.
proof fn d_nul_escape() {
    assert(canonicalize(seq![b'/', b'%', b'0', b'0'], default_limits())
        == CanonResult::Err(PathError::Nul)) by (compute);
}

// /a?x=1 -> Ok((["a"], false)); the query is split off before decoding and ignored.
proof fn d_query_ignored() {
    assert(canonicalize(seq![b'/', b'a', b'?', b'x', b'=', b'1'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a']], trailing_slash: false,
        })) by (compute);
}

// /a%3Fb -> Ok((["a?b"], false)); encoded '?' stays in the path, not a query split.
proof fn d_encoded_question() {
    assert(canonicalize(seq![b'/', b'a', b'%', b'3', b'F', b'b'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a', b'?', b'b']], trailing_slash: false,
        })) by (compute);
}

// /a/. -> Ok((["a"], true)); a trailing '.' segment is removed but keeps the slash.
proof fn d_dot_trailing() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a']], trailing_slash: true,
        })) by (compute);
}

// /a/.. -> Ok(([], true)); a trailing '..' pops 'a' and keeps the slash.
proof fn d_dotdot_trailing() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.', b'.'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: Seq::<Seq<u8>>::empty(), trailing_slash: true,
        })) by (compute);
}

// /a/../ -> Ok(([], true)); explicit trailing slash after a popping '..'.
proof fn d_dotdot_explicit_slash() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.', b'.', b'/'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: Seq::<Seq<u8>>::empty(), trailing_slash: true,
        })) by (compute);
}

// /a/../b/ -> Ok((["b"], true)); '..' pops 'a', then 'b' with a trailing slash.
proof fn d_dotdot_trailing_segment() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.', b'.', b'/', b'b', b'/'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'b']], trailing_slash: true,
        })) by (compute);
}

// /a/./b -> Ok((["a","b"], false)); an interior '.' segment is removed.
proof fn d_dot_removal() {
    assert(canonicalize(seq![b'/', b'a', b'/', b'.', b'/', b'b'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: seq![seq![b'a'], seq![b'b']], trailing_slash: false,
        })) by (compute);
}

// /a/%2e%2e/b -> Ok((["b"], false)); encoded '..' is decoded once, then pops 'a'.
proof fn d_encoded_dotdot() {
    assert(canonicalize(
        seq![b'/', b'a', b'/', b'%', b'2', b'e', b'%', b'2', b'e', b'/', b'b'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'b']], trailing_slash: false,
    })) by (compute);
}

// empty input -> Err(Empty); an empty :path is malformed for http/https.
proof fn d_empty() {
    assert(canonicalize(Seq::<u8>::empty(), default_limits())
        == CanonResult::Err(PathError::Empty)) by (compute);
}

// a -> Err(NotOriginForm); no leading slash means not origin-form.
proof fn d_non_origin_form() {
    assert(canonicalize(seq![b'a'], default_limits())
        == CanonResult::Err(PathError::NotOriginForm)) by (compute);
}

// / -> Ok(([], true)); the root path has no segments and a trailing slash.
proof fn d_root() {
    assert(canonicalize(seq![b'/'], default_limits())
        == CanonResult::Ok(CanonicalPath {
            segments: Seq::<Seq<u8>>::empty(), trailing_slash: true,
        })) by (compute);
}

} // mod required_canonicalization_deferred_examples

} // verus!
