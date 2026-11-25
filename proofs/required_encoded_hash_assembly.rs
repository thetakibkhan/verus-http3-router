// Verus-only example: one fresh attempt to prove on the live model that `/a%23b`
// canonicalizes to the single path segment `a#b` with `trailing_slash == false`.
//
// This builds on task 42's handoff (`reports/encoded-hash-split-facts.md`): that run
// produced no reported error for the query split, no-raw-`#`, decode, classification,
// split, filter, or normalize facts, and failed only at the `canonicalize_path_part`
// assembly because the shape links between the split result and the function's `let`
// bindings (`after_lead`, `trailing`, `core`, `nonempty`, `dot_trailing`) were never
// asserted. This helper asserts those links explicitly before the path-part result.
//
// Fuel/visibility rules: `reveal_with_fuel` only on genuinely self-recursive model
// functions (find_q, contains_byte, decode_from, contains_nul_from,
// has_residual_escape_from, is_valid_utf8_from, split_from, filter_nonempty,
// normalize_from, any_segment_too_long). Nonrecursive definitions use plain
// `reveal` (utf8_len_at, is_hex, hex_val, is_dot, is_dotdot, contains_nul,
// has_residual_escape, is_valid_utf8, split_query, decode_once, split_on_slash,
// canonicalize_path_part, canonicalize, default_limits). No `by (compute)` anywhere.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing is
// copied, redefined, or weakened. One concrete spec example only: not a universal
// decode/canonicalization claim, not a Section 5 decision approval, not a P1-P8 or
// E02 status change.
//
// Run the single selected function once, e.g.:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_encoded_hash_assembly \
//     --verify-function encoded_hash_assembly_check \
//     proofs/required_encoded_hash_assembly.rs

use vstd::prelude::*;

include!("routing-spec.rs");

verus! {

pub mod required_encoded_hash_assembly {
    use super::*;

    proof fn encoded_hash_assembly_check() {
        let raw: Seq<u8> = seq![b'/', b'a', b'%', b'2', b'3', b'b'];
        let decoded: Seq<u8> = seq![b'/', b'a', b'#', b'b'];
        let out1: Seq<u8> = seq![b'/'];
        let out2: Seq<u8> = seq![b'/', b'a'];
        let out3: Seq<u8> = seq![b'/', b'a', b'#'];
        let rest: Seq<u8> = seq![b'a', b'#', b'b'];
        let segs0: Seq<Seq<u8>> = seq![Seq::<u8>::empty()];
        let split_res: Seq<Seq<u8>> = seq![Seq::<u8>::empty(), rest];
        let after_lead: Seq<Seq<u8>> = seq![rest];
        let nonempty_segs: Seq<Seq<u8>> = seq![rest];
        let limits = default_limits();

        // Nonrecursive definitions used by the decode arithmetic, the UTF-8 scan,
        // and the path assembly.
        reveal(is_hex);
        reveal(hex_val);
        reveal(utf8_len_at);
        reveal(is_dot);
        reveal(is_dotdot);
        reveal(split_query);
        reveal(decode_once);
        reveal(contains_nul);
        reveal(has_residual_escape);
        reveal(is_valid_utf8);
        reveal(split_on_slash);
        reveal(canonicalize_path_part);
        reveal(canonicalize);
        reveal(default_limits);

        // --- Concrete byte and arithmetic facts --------------------------------
        assert(raw.len() == 6);
        assert(raw[0] == b'/');
        assert(raw[1] == b'a');
        assert(raw[2] == b'%');
        assert(raw[3] == b'2');
        assert(raw[4] == b'3');
        assert(raw[5] == b'b');
        assert(is_hex(b'2'));
        assert(is_hex(b'3'));
        assert(hex_val(b'2') == 2u8);
        assert(hex_val(b'3') == 3u8);
        // '%23' -> 0x23 == 35 == b'#', which is not '/', '\', or NUL.
        assert((35u8) != (0x2fu8));
        assert((35u8) != (0x5cu8));
        assert((35u8) != (0u8));
        assert(Seq::<u8>::empty().push(b'/') == out1);
        assert(out1.push(b'a') == out2);
        assert(out2.push(b'#') == out3);
        assert(out3.push(b'b') == decoded);

        // --- Stage 1: query split leaves raw as the path part ------------------
        assert(split_query(raw) == (raw, Seq::<u8>::empty())) by {
            reveal_with_fuel(find_q, 12);
        }

        // --- Stage 2: no literal fragment delimiter in the raw bytes -----------
        assert(!contains_byte(raw, b'#')) by {
            reveal_with_fuel(contains_byte, 12);
        }

        // --- Stage 3: one decode pass, one recursion step per index -----------
        assert(decode_from(raw, 6, decoded) == DecodeResult::Ok(decoded)) by {
            reveal_with_fuel(decode_from, 1);
        }
        assert(decode_from(raw, 5, out3) == DecodeResult::Ok(decoded)) by {
            reveal_with_fuel(decode_from, 1);
        }
        assert(decode_from(raw, 2, out2) == DecodeResult::Ok(decoded)) by {
            reveal_with_fuel(decode_from, 1);
        }
        assert(decode_from(raw, 1, out1) == DecodeResult::Ok(decoded)) by {
            reveal_with_fuel(decode_from, 1);
        }
        assert(decode_from(raw, 0, Seq::<u8>::empty()) == DecodeResult::Ok(decoded)) by {
            reveal_with_fuel(decode_from, 1);
        }
        assert(decode_once(raw) == DecodeResult::Ok(decoded));

        // --- Stage 4a: decoded-byte classification facts -----------------------
        assert(decoded.len() == 4);
        assert(decoded[0] == b'/');
        assert(decoded.len() <= limits.max_path_bytes);
        assert(!contains_nul(decoded)) by {
            reveal_with_fuel(contains_nul_from, 8);
        }
        assert(!has_residual_escape(decoded)) by {
            reveal_with_fuel(has_residual_escape_from, 8);
        }
        assert(is_valid_utf8(decoded)) by {
            reveal_with_fuel(is_valid_utf8_from, 8);
        }

        // --- Stage 4b: split the decoded path from the concrete sequence ------
        assert(decoded.subrange(0, 0) == Seq::<u8>::empty());
        assert(decoded.subrange(1, 4) == rest);
        assert(Seq::<Seq<u8>>::empty().push(Seq::<u8>::empty()) == segs0);
        assert(segs0.push(rest) == split_res);
        assert(split_from(decoded, 4, 1, segs0) == split_res) by {
            reveal_with_fuel(split_from, 1);
        }
        assert(split_from(decoded, 3, 1, segs0) == split_res) by {
            reveal_with_fuel(split_from, 1);
        }
        assert(split_from(decoded, 2, 1, segs0) == split_res) by {
            reveal_with_fuel(split_from, 1);
        }
        assert(split_from(decoded, 1, 1, segs0) == split_res) by {
            reveal_with_fuel(split_from, 1);
        }
        assert(split_from(decoded, 0, 0, Seq::<Seq<u8>>::empty()) == split_res) by {
            reveal_with_fuel(split_from, 1);
        }
        assert(split_on_slash(decoded) == split_res);

        // --- Stage 4c: shape links between the split result and the function's
        // `let` bindings. `raw_segs = split_on_slash(decoded)`; `after_lead =
        // raw_segs.drop_first()`; `trailing` is false because the last segment is
        // nonempty; so `core = after_lead` and `nonempty = filter_nonempty(core)`.
        assert(split_res.drop_first() == after_lead);
        assert(after_lead.len() == 1);
        assert(after_lead[0] == rest);
        assert(rest.len() == 3);
        // `trailing` (after_lead.len() > 0 && last.len() == 0) is false.
        assert(after_lead[after_lead.len() as int - 1].len() != 0);
        assert(!(after_lead.len() > 0
            && after_lead[after_lead.len() as int - 1].len() == 0));
        assert(filter_nonempty(after_lead) == nonempty_segs) by {
            reveal_with_fuel(filter_nonempty, 4);
        }

        // --- Stage 4d: dot/dotdot shape and `dot_trailing` --------------------
        assert(nonempty_segs.len() == 1);
        assert(nonempty_segs[0] == rest);
        assert(is_dot(rest) == false);
        assert(is_dotdot(rest) == false);
        assert(!(nonempty_segs.len() > 0
            && (is_dot(nonempty_segs[nonempty_segs.len() as int - 1])
                || is_dotdot(nonempty_segs[nonempty_segs.len() as int - 1]))));

        // --- Stage 4e: normalization, segment count, and segment length -------
        assert(normalize_from(nonempty_segs, 0, Seq::<Seq<u8>>::empty())
            == Some(nonempty_segs)) by {
            reveal_with_fuel(normalize_from, 4);
        }
        assert(nonempty_segs.len() <= limits.max_path_segments);
        assert(!any_segment_too_long(nonempty_segs, limits.max_segment_bytes)) by {
            reveal_with_fuel(any_segment_too_long, 4);
        }

        // --- Stage 4f: canonical path result from the shape links -------------
        assert(canonicalize_path_part(decoded, limits) == CanonResult::Ok(CanonicalPath {
            segments: nonempty_segs,
            trailing_slash: false,
        })) by {
            reveal(canonicalize_path_part);
        }

        // --- Stage 5: top-level canonicalize from the stage facts -------------
        assert(canonicalize(raw, limits) == CanonResult::Ok(CanonicalPath {
            segments: nonempty_segs,
            trailing_slash: false,
        })) by {
            reveal(canonicalize);
        }
    }
}

} // verus!
