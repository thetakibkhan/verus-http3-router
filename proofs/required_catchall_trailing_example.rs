// Isolated Verus example for the §11.2 catch-all trailing-flag mismatch at the
// full match_spec layer.
//
// `GET /files/` (trailing flag true) against the route `GET /files/*rest` with
// trailing flag false must reach the catch-all branch of `match_segments` and be
// rejected there because `pat_trailing != path_trailing`; no route matches the
// path, so the decision is `NotFound`.
//
// The live reference model is included from proofs/routing-spec.rs; nothing in
// it is copied, redefined, or weakened here.

include!("routing-spec.rs");

verus! {

pub mod required_catchall_trailing_examples {
    use super::*;

    proof fn catchall_trailing_flag_mismatch_check() {
        // The pattern is a literal segment followed by a terminal catch-all, so
        // the catch-all branch is the one that decides the trailing mismatch.
        assert(match_pattern(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's']],
                trailing_slash: true,
            }) == None::<Seq<Capture>>) by (compute);

        // Full decision: the only route for this path does not match, so the
        // path matches no route at all and the outcome is 404.
        assert(match_spec(
            Table {
                routes: seq![Route {
                    id: 1,
                    method: seq![b'G', b'E', b'T'],
                    pattern: Pattern {
                        segments: seq![
                            Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                            Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                        ],
                        trailing_slash: false,
                    },
                    priority: 1,
                }],
                limits: default_limits(),
            },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's']],
                trailing_slash: true,
            })) == Decision::NotFound) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(path_matches_any);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 3);
            reveal_with_fuel(path_matches_any_from, 3);
        }
    }
}

}
