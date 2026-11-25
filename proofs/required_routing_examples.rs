// Isolated Verus examples for the matcher/table/request-target cases that
// docs/formal-specification.md Section 11.2 still lists as PENDING.
//
// The live reference model is included from proofs/routing-spec.rs. Nothing is
// copied, redefined, or weakened here. Each proof function is separately named
// and small enough to be selected with --verify-function.

include!("routing-spec.rs");

verus! {

pub mod required_routing_examples {
    use super::*;

    // Literal/parameter, literal/catch-all, and parameter/catch-all overlaps,
    // plus the equal-priority same-method conflict that table_wf rejects.
    proof fn overlap_and_conflict_check() {
        let lit_pat = Pattern {
            segments: seq![Segment::Literal(seq![b'a']), Segment::Literal(seq![b'b'])],
            trailing_slash: false,
        };
        let param_pat = Pattern {
            segments: seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])],
            trailing_slash: false,
        };
        let catch_pat = Pattern {
            segments: seq![Segment::Literal(seq![b'a']), Segment::CatchAll(seq![b'r'])],
            trailing_slash: false,
        };

        assert(patterns_overlap(lit_pat, param_pat)) by {
            reveal_with_fuel(patterns_overlap_from, 4);
        }
        assert(patterns_overlap(lit_pat, catch_pat)) by {
            reveal_with_fuel(patterns_overlap_from, 4);
        }
        assert(patterns_overlap(param_pat, catch_pat)) by {
            reveal_with_fuel(patterns_overlap_from, 4);
        }

        let get = seq![b'G', b'E', b'T'];
        let r_param = Route { id: 1, method: get, pattern: param_pat, priority: 10 };
        let r_lit = Route { id: 2, method: get, pattern: lit_pat, priority: 10 };
        let t = Table { routes: seq![r_param, r_lit], limits: default_limits() };

        assert(conflict(r_param, r_lit)) by {
            reveal_with_fuel(patterns_overlap_from, 4);
        }
        assert(!no_conflicts(t.routes)) by {
            reveal_with_fuel(no_conflicts, 2);
            reveal_with_fuel(conflicts_with_any, 2);
            reveal_with_fuel(patterns_overlap_from, 4);
        }
        assert(!table_wf(t));
    }

    // The higher-priority route wins even though the lower-priority candidate
    // appears first in table order.
    proof fn higher_priority_winner_check() {
        let path = CanonicalPath {
            segments: seq![seq![b'a'], seq![b'b']],
            trailing_slash: false,
        };
        let r_lit = Route {
            id: 2,
            method: seq![b'G', b'E', b'T'],
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a']), Segment::Literal(seq![b'b'])],
                trailing_slash: false,
            },
            priority: 5,
        };
        let r_param = Route {
            id: 1,
            method: seq![b'G', b'E', b'T'],
            pattern: Pattern {
                segments: seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])],
                trailing_slash: false,
            },
            priority: 10,
        };
        let t = Table {
            routes: seq![r_lit, r_param],
            limits: default_limits(),
        };

        assert(match_pattern(r_lit.pattern, path).is_some()) by {
            reveal_with_fuel(match_segments, 3);
        }
        assert(match_pattern(r_param.pattern, path).is_some()) by {
            reveal_with_fuel(match_segments, 3);
        }
        assert(best_match(t, seq![b'G', b'E', b'T'], path) == Some(r_param)) by {
            reveal(best_match);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 3);
        }
        assert(match_spec(t, seq![b'G', b'E', b'T'], RequestTarget::Origin(path))
            == Decision::Route {
                route_id: 1,
                captures: seq![Capture {
                    name: seq![b'x'],
                    values: seq![seq![b'b']],
                }],
                effective_method: seq![b'G', b'E', b'T'],
            }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 3);
            reveal(captures_for);
        }
    }

    // Parameter capture, empty catch-all capture, catch-all tail capture, and
    // exact reconstruction (P6) of the matched canonical path.
    proof fn capture_reconstruction_check() {
        let param_segs = seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])];
        let caps_x = seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }];

        assert(match_pattern(
            Pattern { segments: param_segs, trailing_slash: false },
            CanonicalPath { segments: seq![seq![b'a'], seq![b'b']], trailing_slash: false })
            == Some(caps_x)) by (compute);
        assert(match_pattern(
            Pattern { segments: param_segs, trailing_slash: false },
            CanonicalPath { segments: seq![seq![b'a']], trailing_slash: false })
            == None::<Seq<Capture>>) by (compute);
        assert(fill_segments(param_segs, caps_x) == Some(seq![seq![b'a'], seq![b'b']])) by {
            reveal_with_fuel(fill_segments, 5);
        }
        assert(reconstruct(
            Pattern {
                segments: seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])],
                trailing_slash: false,
            },
            seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }])
            == Some(CanonicalPath {
                segments: seq![seq![b'a'], seq![b'b']],
                trailing_slash: false,
            })) by {
            reveal(reconstruct);
        }

        assert(match_pattern(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            CanonicalPath { segments: seq![seq![b'f', b'i', b'l', b'e', b's']], trailing_slash: false })
            == Some(seq![Capture {
                name: seq![b'r', b'e', b's', b't'],
                values: Seq::<Seq<u8>>::empty(),
            }])) by (compute);
        assert(match_pattern(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's'], seq![b'a']],
                trailing_slash: false,
            })
            == Some(seq![Capture {
                name: seq![b'r', b'e', b's', b't'],
                values: seq![seq![b'a']],
            }])) by (compute);
        assert(match_pattern(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            CanonicalPath { segments: seq![seq![b'f', b'i', b'l', b'e', b's']], trailing_slash: true })
            == None::<Seq<Capture>>) by (compute);

        assert(reconstruct(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            seq![Capture { name: seq![b'r', b'e', b's', b't'], values: Seq::<Seq<u8>>::empty() }])
            == Some(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's']],
                trailing_slash: false,
            })) by (compute);
        assert(reconstruct(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            seq![Capture { name: seq![b'r', b'e', b's', b't'], values: seq![seq![b'a']] }])
            == Some(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's'], seq![b'a']],
                trailing_slash: false,
            })) by (compute);
    }

    // HEAD with only a GET route reuses the GET route and reports effective GET.
    proof fn head_get_fallback_check() {
        let t = Table {
            routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                    trailing_slash: false }, priority: 1 }],
            limits: default_limits(),
        };
        let path = CanonicalPath { segments: seq![seq![b'a']], trailing_slash: false };
        assert(match_spec(t, seq![b'H', b'E', b'A', b'D'], RequestTarget::Origin(path))
            == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
                effective_method: seq![b'G', b'E', b'T'] }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(captures_for);
            reveal_with_fuel(best_match_from, 2);
            reveal_with_fuel(match_segments, 2);
        }
    }

    // Explicit HEAD wins over a higher-priority GET route.
    proof fn explicit_head_precedence_check() {
        let t = Table {
            routes: seq![
                Route { id: 1, method: seq![b'H', b'E', b'A', b'D'],
                    pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                        trailing_slash: false }, priority: 1 },
                Route { id: 2, method: seq![b'G', b'E', b'T'],
                    pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                        trailing_slash: false }, priority: 100 },
            ],
            limits: default_limits(),
        };
        let path = CanonicalPath { segments: seq![seq![b'a']], trailing_slash: false };
        assert(match_spec(t, seq![b'H', b'E', b'A', b'D'], RequestTarget::Origin(path))
            == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
                effective_method: seq![b'H', b'E', b'A', b'D'] }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(captures_for);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 2);
        }
    }

    // OPTIONS discovery on a known path yields a lexicographically sorted,
    // deduplicated allowed list with HEAD implied by GET.
    proof fn options_discovery_order_check() {
        let get = seq![b'G', b'E', b'T'];
        let head = seq![b'H', b'E', b'A', b'D'];
        let post = seq![b'P', b'O', b'S', b'T'];
        let opts = seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'];
        let r1 = Route { id: 1, method: post,
            pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false }, priority: 1 };
        let r2 = Route { id: 2, method: get,
            pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false }, priority: 1 };
        let t = Table { routes: seq![r1, r2], limits: default_limits() };
        let path = CanonicalPath { segments: seq![seq![b'a']], trailing_slash: false };
        let collected: Seq<Seq<u8>> = seq![post, get];
        let sorted: Seq<Seq<u8>> = seq![get, post];
        let with_head: Seq<Seq<u8>> = seq![get, head, post];

        assert(match_pattern(t.routes[0].pattern, path).is_some()) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 3);
        }
        assert(match_pattern(t.routes[1].pattern, path).is_some()) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 3);
        }
        assert(collect_methods_from(t.routes, path, Seq::<Seq<u8>>::empty()) == collected) by {
            reveal(match_pattern);
            reveal_with_fuel(match_segments, 3);
            reveal_with_fuel(collect_methods_from, 5);
        }
        assert(sort_methods(collected) == sorted) by {
            reveal(sort_methods);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
        }
        assert(insert_method(head, sorted) == with_head) by {
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
        }
        assert(allowed_methods(t, path) == with_head) by {
            reveal(allowed_methods);
            reveal(sort_methods);
            reveal(match_pattern);
            reveal_with_fuel(collect_methods_from, 5);
            reveal_with_fuel(match_segments, 3);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }
        assert(best_match(t, opts, path) == None::<Route>) by {
            reveal(best_match);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 3);
        }
        assert(path_matches_any(t, path)) by {
            reveal(path_matches_any);
            reveal(match_pattern);
            reveal_with_fuel(path_matches_any_from, 3);
            reveal_with_fuel(match_segments, 3);
        }
        assert(match_spec(t, opts, RequestTarget::Origin(path))
            == Decision::Options { allowed: with_head }) by {
            reveal(match_spec);
            reveal(match_origin);
            reveal(best_match);
            reveal(path_matches_any);
            reveal(allowed_methods);
            reveal(sort_methods);
            reveal(match_pattern);
            reveal_with_fuel(best_match_from, 3);
            reveal_with_fuel(match_segments, 3);
            reveal_with_fuel(path_matches_any_from, 3);
            reveal_with_fuel(collect_methods_from, 5);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }
    }

    // OPTIONS * is server-wide: all route methods, sorted, HEAD implied by GET.
    proof fn options_star_server_wide_check() {
        let get = seq![b'G', b'E', b'T'];
        let head = seq![b'H', b'E', b'A', b'D'];
        let post = seq![b'P', b'O', b'S', b'T'];
        let r1 = Route { id: 1, method: post,
            pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                trailing_slash: false }, priority: 1 };
        let r2 = Route { id: 2, method: get,
            pattern: Pattern { segments: seq![Segment::Literal(seq![b'b'])],
                trailing_slash: false }, priority: 1 };
        let t = Table { routes: seq![r1, r2], limits: default_limits() };
        let collected: Seq<Seq<u8>> = seq![post, get];
        let sorted: Seq<Seq<u8>> = seq![get, post];
        let with_head: Seq<Seq<u8>> = seq![get, head, post];

        assert(collect_all_methods_from(t.routes, Seq::<Seq<u8>>::empty()) == collected) by {
            reveal_with_fuel(collect_all_methods_from, 3);
        }
        assert(sort_methods(collected) == sorted) by {
            reveal(sort_methods);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
        }
        assert(all_methods(t) == with_head) by {
            reveal(all_methods);
            reveal(sort_methods);
            reveal_with_fuel(collect_all_methods_from, 3);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }
        assert(match_spec(t, seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'],
            RequestTarget::Asterisk)
            == Decision::OptionsStar { allowed: with_head }) by {
            reveal(match_spec);
            reveal(all_methods);
            reveal(sort_methods);
            reveal_with_fuel(collect_all_methods_from, 3);
            reveal_with_fuel(sort_methods_from, 4);
            reveal_with_fuel(insert_method, 3);
            reveal_with_fuel(seq_u8_le, 8);
            reveal_with_fuel(contains_method, 4);
        }
    }

    // Asterisk boundaries: an empty table yields an empty OptionsStar list, and
    // a non-OPTIONS method with "*" is a malformed path.
    proof fn star_target_boundary_check() {
        assert(match_spec(
            Table { routes: Seq::<Route>::empty(), limits: default_limits() },
            seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'],
            RequestTarget::Asterisk)
            == Decision::OptionsStar { allowed: Seq::<Seq<u8>>::empty() }) by (compute);
        assert(match_spec(
            Table { routes: Seq::<Route>::empty(), limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Asterisk)
            == Decision::MalformedHeader { malformed: HeaderError::InvalidPath }) by (compute);
    }

    // Unknown origin paths: GET and OPTIONS both yield 404 when no pattern
    // matches, and an empty table yields 404 for an ordinary origin request.
    proof fn unknown_path_404_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'x']], trailing_slash: false }))
            == Decision::NotFound) by (compute);
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'x']], trailing_slash: false }))
            == Decision::NotFound) by (compute);
        assert(match_spec(
            Table { routes: Seq::<Route>::empty(), limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'a']], trailing_slash: false }))
            == Decision::NotFound) by (compute);
    }

    // A known path with no allowed method yields 405 with the deterministic
    // Allow list, HEAD implied by GET and not added otherwise.
    proof fn method_not_allowed_405_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'P', b'O', b'S', b'T'],
                pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'H', b'E', b'A', b'D'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'a']], trailing_slash: false }))
            == Decision::MethodNotAllowed { allowed: seq![seq![b'P', b'O', b'S', b'T']] })
            by (compute);
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern { segments: seq![Segment::Literal(seq![b'a'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'P', b'O', b'S', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'a']], trailing_slash: false }))
            == Decision::MethodNotAllowed {
                allowed: seq![seq![b'G', b'E', b'T'], seq![b'H', b'E', b'A', b'D']] })
            by (compute);
    }

    // Trailing-slash flags must match exactly in both directions.
    proof fn strict_trailing_slash_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![Segment::Literal(seq![b'u', b's', b'e', b'r', b's'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'u', b's', b'e', b'r', b's']],
                trailing_slash: true }))
            == Decision::NotFound) by (compute);
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![Segment::Literal(seq![b'u', b's', b'e', b'r', b's'])],
                    trailing_slash: true }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'u', b's', b'e', b'r', b's']],
                trailing_slash: true }))
            == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
                effective_method: seq![b'G', b'E', b'T'] }) by (compute);
    }

    // Parameter and catch-all captures through the full decision, including a
    // parameter with no segment to consume and an empty catch-all tail.
    proof fn param_catchall_decision_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'a'], seq![b'b']], trailing_slash: false }))
            == Decision::Route { route_id: 1,
                captures: seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }],
                effective_method: seq![b'G', b'E', b'T'] }) by (compute);
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![Segment::Literal(seq![b'a']), Segment::Param(seq![b'x'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'a']], trailing_slash: false }))
            == Decision::NotFound) by (compute);
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![
                        Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                        Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                    ],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's']],
                trailing_slash: false }))
            == Decision::Route { route_id: 1,
                captures: seq![Capture {
                    name: seq![b'r', b'e', b's', b't'],
                    values: Seq::<Seq<u8>>::empty(),
                }],
                effective_method: seq![b'G', b'E', b'T'] }) by (compute);
    }

    // Literal matching is byte-exact: a request for /Users does not match a
    // route whose literal segment is /users.
    proof fn literal_case_sensitivity_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![Segment::Literal(seq![b'u', b's', b'e', b'r', b's'])],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'U', b's', b'e', b'r', b's']],
                trailing_slash: false }))
            == Decision::NotFound) by (compute);
    }

    // Prefix confinement is per segment, not per byte string: /api/users2 does
    // not match a route pattern of /api/users.
    proof fn segment_prefix_not_string_prefix_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![
                        Segment::Literal(seq![b'a', b'p', b'i']),
                        Segment::Literal(seq![b'u', b's', b'e', b'r', b's']),
                    ],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![
                    seq![b'a', b'p', b'i'],
                    seq![b'u', b's', b'e', b'r', b's', b'2'],
                ],
                trailing_slash: false }))
            == Decision::NotFound) by (compute);
    }

    // A catch-all tail is captured through the full decision: /files/a against
    // /files/*rest yields rest = ["a"] and reconstructs the matched path.
    proof fn catchall_tail_decision_reconstruct_check() {
        assert(match_spec(
            Table { routes: seq![Route { id: 1, method: seq![b'G', b'E', b'T'],
                pattern: Pattern {
                    segments: seq![
                        Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                        Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                    ],
                    trailing_slash: false }, priority: 1 }],
                limits: default_limits() },
            seq![b'G', b'E', b'T'],
            RequestTarget::Origin(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's'], seq![b'a']],
                trailing_slash: false }))
            == Decision::Route { route_id: 1,
                captures: seq![Capture {
                    name: seq![b'r', b'e', b's', b't'],
                    values: seq![seq![b'a']],
                }],
                effective_method: seq![b'G', b'E', b'T'] }) by (compute);
        assert(reconstruct(
            Pattern {
                segments: seq![
                    Segment::Literal(seq![b'f', b'i', b'l', b'e', b's']),
                    Segment::CatchAll(seq![b'r', b'e', b's', b't']),
                ],
                trailing_slash: false,
            },
            seq![Capture { name: seq![b'r', b'e', b's', b't'], values: seq![seq![b'a']] }])
            == Some(CanonicalPath {
                segments: seq![seq![b'f', b'i', b'l', b'e', b's'], seq![b'a']],
                trailing_slash: false,
            })) by (compute);
    }
}

}
