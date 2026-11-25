// Verus-only examples for the two Section 11.2 method/OPTIONS cases left open by
// proofs/required_method_options_examples.rs:
//
//   (a) same-path GET and POST routes at equal priority are conflict-free, and
//       each method selects its own route through match_spec;
//   (b) an explicit OPTIONS route wins through match_spec, plus the discovery
//       contrast for the same path when no explicit OPTIONS route exists.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in it
// is copied, redefined, or weakened. These are spec examples, not P1-P8 theorems.
//
// Each function below is new and separately selected, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_method_options_followup \
//     --verify-function method_pair_conflict_freedom_check \
//     proofs/required_method_options_followup.rs
//
// Shape notes: non-recursive spec functions are opened with `reveal(fn)`; only
// functions with a `decreases` clause use `reveal_with_fuel(fn, n)`, with enough
// fuel to cover the concrete sequence lengths.

include!("routing-spec.rs");

verus! {

pub mod required_method_options_followup {
    use super::*;

    // (a) Conflict freedom: GET /a and POST /a share one pattern and an equal
    // priority, but method equality is part of `conflict`, so the pair is not a
    // conflict and the two-route table has no equal-priority ambiguity.
    proof fn method_pair_conflict_freedom_check() {
        let get = seq![b'G', b'E', b'T'];
        let post = seq![b'P', b'O', b'S', b'T'];
        let pat = Pattern {
            segments: seq![Segment::Literal(seq![b'a'])],
            trailing_slash: false,
        };
        let r_get = Route { id: 1, method: get, pattern: pat, priority: 10 };
        let r_post = Route { id: 2, method: post, pattern: pat, priority: 10 };
        let routes: Seq<Route> = seq![r_get, r_post];

        // Step 1: the methods differ, so no pair-level conflict either way.
        assert(!conflict(r_get, r_post)) by {
            reveal(conflict);
            reveal(patterns_overlap);
        }
        assert(!conflict(r_post, r_get)) by {
            reveal(conflict);
            reveal(patterns_overlap);
        }

        // Step 2: unfold the scan over each route against the remaining routes.
        assert(!conflicts_with_any(r_get, seq![r_post])) by {
            reveal(conflict);
            reveal_with_fuel(conflicts_with_any, 3);
        }
        assert(!conflicts_with_any(r_post, Seq::<Route>::empty())) by {
            reveal_with_fuel(conflicts_with_any, 1);
        }

        // Step 3: the two-route sequence is conflict-free.
        assert(no_conflicts(routes)) by {
            reveal(conflict);
            reveal_with_fuel(conflicts_with_any, 3);
            reveal_with_fuel(no_conflicts, 3);
        }
    }

    // (a) Method selection: with both routes on the same path, GET resolves to
    // route 1 with effective GET and POST resolves to route 2 with effective
    // POST, both with empty captures.
    proof fn method_pair_selection_check() {
        let get = seq![b'G', b'E', b'T'];
        let post = seq![b'P', b'O', b'S', b'T'];
        let r_get = Route {
            id: 1,
            method: get,
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false,
            },
            priority: 10,
        };
        let r_post = Route {
            id: 2,
            method: post,
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false,
            },
            priority: 10,
        };
        let t = Table {
            routes: seq![r_get, r_post],
            limits: default_limits(),
        };
        let path = CanonicalPath {
            segments: seq![seq![b'a']],
            trailing_slash: false,
        };

        assert(match_pattern(r_get.pattern, path).is_some()) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }
        assert(match_pattern(r_post.pattern, path).is_some()) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }
        assert(best_match(t, get, path) == Some(r_get)) by {
            reveal(best_match);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(best_match(t, post, path) == Some(r_post)) by {
            reveal(best_match);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(captures_for(r_get, path) == Seq::<Capture>::empty()) by {
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }
        assert(captures_for(r_post, path) == Seq::<Capture>::empty()) by {
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }

        assert(match_spec(t, get, RequestTarget::Origin(path))
            == Decision::Route {
                route_id: 1,
                captures: Seq::<Capture>::empty(),
                effective_method: get,
            }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(match_spec(t, post, RequestTarget::Origin(path))
            == Decision::Route {
                route_id: 2,
                captures: Seq::<Capture>::empty(),
                effective_method: post,
            }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
    }

    // (b) Explicit OPTIONS precedence: an OPTIONS route on the path wins over a
    // higher-priority GET route on the same path, yielding a Route decision with
    // effective OPTIONS rather than discovery.
    proof fn explicit_options_route_win_check() {
        let opts = seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'];
        let get = seq![b'G', b'E', b'T'];
        let r_options = Route {
            id: 1,
            method: opts,
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false,
            },
            priority: 1,
        };
        let r_get = Route {
            id: 2,
            method: get,
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false,
            },
            priority: 100,
        };
        let t = Table {
            routes: seq![r_options, r_get],
            limits: default_limits(),
        };
        let path = CanonicalPath {
            segments: seq![seq![b'a']],
            trailing_slash: false,
        };

        assert(match_pattern(r_options.pattern, path).is_some()) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }
        assert(best_match(t, opts, path) == Some(r_options)) by {
            reveal(best_match);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(captures_for(r_options, path) == Seq::<Capture>::empty()) by {
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
        }
        assert(match_spec(t, opts, RequestTarget::Origin(path))
            == Decision::Route {
                route_id: 1,
                captures: Seq::<Capture>::empty(),
                effective_method: opts,
            }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(captures_for);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
    }

    // (b) Discovery contrast: with only a GET route on the path, the same OPTIONS
    // request is discovery with `allowed: [GET, HEAD]`. The allowed list is built
    // stepwise: collect, sort, add HEAD, then check membership.
    proof fn options_discovery_contrast_check() {
        let get = seq![b'G', b'E', b'T'];
        let head = seq![b'H', b'E', b'A', b'D'];
        let opts = seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'];
        let r_get = Route {
            id: 2,
            method: get,
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false,
            },
            priority: 100,
        };
        let t = Table {
            routes: seq![r_get],
            limits: default_limits(),
        };
        let path = CanonicalPath {
            segments: seq![seq![b'a']],
            trailing_slash: false,
        };

        // Collect: the only matching route contributes GET.
        assert(collect_methods_from(t.routes, path, Seq::<Seq<u8>>::empty())
            == seq![get]) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 2);
            reveal_with_fuel(collect_methods_from, 5);
        }
        // Sort: a one-element list is unchanged.
        assert(sort_methods(seq![get]) == seq![get]) by {
            reveal(sort_methods);
            reveal_with_fuel(sort_methods_from, 3);
            reveal_with_fuel(insert_method, 2);
            reveal_with_fuel(seq_u8_le, 4);
        }
        // HEAD is appended after GET because "HEAD" sorts after "GET".
        assert(!seq_u8_le(head, get)) by {
            reveal_with_fuel(seq_u8_le, 4);
        }
        assert(insert_method(head, seq![get]) == seq![get, head]) by {
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
        }
        assert(contains_method(seq![get], get)) by {
            reveal_with_fuel(contains_method, 2);
        }
        assert(!contains_method(seq![get], head)) by {
            reveal_with_fuel(contains_method, 2);
        }
        assert(allowed_methods(t, path) == seq![get, head]) by {
            reveal(allowed_methods);
            reveal(sort_methods);
            reveal(match_pattern);
            reveal_with_fuel(collect_methods_from, 5);
            reveal_with_fuel(match_segments, 2);
            reveal_with_fuel(sort_methods_from, 3);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }

        // No explicit OPTIONS route, so the request falls through to discovery.
        assert(best_match(t, opts, path) == None::<Route>) by {
            reveal(best_match);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(path_matches_any(t, path)) by {
            reveal(path_matches_any);
            reveal(match_pattern);
            reveal_with_fuel(path_matches_any_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
        assert(match_spec(t, opts, RequestTarget::Origin(path))
            == Decision::Options { allowed: seq![get, head] }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(path_matches_any);
            reveal(allowed_methods);
            reveal(sort_methods);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
            reveal_with_fuel(path_matches_any_from, 3);
            reveal_with_fuel(collect_methods_from, 5);
            reveal_with_fuel(sort_methods_from, 3);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }
    }
}

}
