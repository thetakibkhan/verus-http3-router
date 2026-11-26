// Verus-only boundary examples for the route-table / ID / priority / 405 cases
// that PRD Section 5 items 3 and 4 still list as unverified (see
// docs/formal-specification.md Sections 3.2, 3.3, 7.6, 11.2, 12 and
// .herdsman/verified-http3-router-2026-11-24/reports/deferred-decisions.md).
//
// These are examples of the behavior currently proposed in the PRD/spec. They
// are NOT approved policy, NOT P1-P8 theorem proofs, and NOT E02 evidence. The
// expected outcomes are the ones already written in the PRD/spec; nothing is
// invented here.
//
// The live reference model is imported from proofs/routing-spec.rs; nothing in
// it is copied, redefined, or weakened.
//
// One proposed case is already covered by a current-snapshot passing proof and
// is therefore omitted (not repeated); the report cites it:
//   unknown-path OPTIONS -> NotFound
//     proofs/required_routing_examples.rs::unknown_path_404_check
//
// Verify one selected function at a time, for example:
//   verus --crate-type lib --num-threads 1 \
//     --verify-only-module required_table_decision_deferred_examples \
//     --verify-function zero_route_id_rejected_check \
//     proofs/required_table_decision_deferred_examples.rs

use vstd::prelude::*;

#[path = "routing-spec.rs"]
mod reference;

verus! {

pub mod required_table_decision_deferred_examples {
use crate::reference::*;
use vstd::prelude::*;

// §3.2: an `id: u32` of 0 is a startup error. `route_wf` requires `id != 0`, so
// a zero-ID route is not well formed and a one-route table of it is rejected.
proof fn zero_route_id_rejected_check() {
    let get = seq![b'G', b'E', b'T'];
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let r0 = Route { id: 0, method: get, pattern: pat, priority: 1 };
    let t = Table { routes: seq![r0], limits: default_limits() };

    assert(r0.id == 0);
    assert(!route_wf(r0, default_limits())) by {
        reveal(route_wf);
    }
    assert(t.routes.len() == 1);
    assert(!route_wf(t.routes[0], default_limits())) by {
        reveal(route_wf);
    }
    assert(!table_wf(t)) by {
        reveal(table_wf);
    }
}

// §3.2: IDs must be unique across the table; duplicate IDs are a startup error.
// The only table_wf term that fails here is the pairwise-uniqueness conjunct:
// routes 0 and 1 share id 7 but use different patterns.
proof fn duplicate_route_id_rejected_check() {
    let get = seq![b'G', b'E', b'T'];
    let pat_a = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let pat_b = Pattern {
        segments: seq![Segment::Literal(seq![b'b'])],
        trailing_slash: false,
    };
    let r1 = Route { id: 7, method: get, pattern: pat_a, priority: 1 };
    let r2 = Route { id: 7, method: get, pattern: pat_b, priority: 2 };
    let t = Table { routes: seq![r1, r2], limits: default_limits() };

    assert(t.routes.len() == 2);
    assert(t.routes[0].id == 7u32);
    assert(t.routes[1].id == 7u32);
    assert(t.routes[0].id == t.routes[1].id);
    assert(!table_wf(t)) by {
        reveal(table_wf);
    }
}

// §3.3: `priority: u32` spans the full range 0..=2^32-1 and higher wins. A route
// at the maximum u32 priority beats a route at 0 on the same method/path, even
// though the low-priority route is listed first.
proof fn max_priority_ordering_check() {
    let get = seq![b'G', b'E', b'T'];
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    let max_priority: u32 = 4294967295u32;
    let r_lo = Route { id: 1, method: get, pattern: pat, priority: 0 };
    let r_hi = Route { id: 2, method: get, pattern: pat, priority: max_priority };
    let t = Table { routes: seq![r_lo, r_hi], limits: default_limits() };

    assert(max_priority == 4294967295u32);
    assert(r_lo.priority < r_hi.priority);
    assert(match_pattern(r_lo.pattern, path).is_some()) by {
        reveal(match_pattern);
        reveal_with_fuel(match_segments, 3);
    }
    assert(match_pattern(r_hi.pattern, path).is_some()) by {
        reveal(match_pattern);
        reveal_with_fuel(match_segments, 3);
    }
    assert(best_match(t, get, path) == Some(r_hi)) by {
        reveal(best_match);
        reveal(match_pattern);
        reveal_with_fuel(best_match_from, 3);
        reveal_with_fuel(match_segments, 3);
    }
    assert(match_spec(t, get, RequestTarget::Origin(path))
        == Decision::Route {
            route_id: 2,
            captures: Seq::<Capture>::empty(),
            effective_method: get,
        }) by {
        reveal(match_spec);
        reveal(match_origin);
        reveal(best_match);
        reveal(captures_for);
        reveal(match_pattern);
        reveal_with_fuel(best_match_from, 3);
        reveal_with_fuel(match_segments, 3);
    }
}

// §3.3 / §7.4: two explicit HEAD matches on the same pattern at equal priority
// are a conflict, so the table is not well formed.
proof fn equal_priority_explicit_head_conflict_check() {
    let head = seq![b'H', b'E', b'A', b'D'];
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let h1 = Route { id: 1, method: head, pattern: pat, priority: 5 };
    let h2 = Route { id: 2, method: head, pattern: pat, priority: 5 };
    let t = Table { routes: seq![h1, h2], limits: default_limits() };

    assert(patterns_overlap(h1.pattern, h2.pattern)) by {
        reveal_with_fuel(patterns_overlap_from, 4);
    }
    assert(conflict(h1, h2)) by {
        reveal_with_fuel(patterns_overlap_from, 4);
    }
    assert(!no_conflicts(t.routes)) by {
        reveal_with_fuel(no_conflicts, 2);
        reveal_with_fuel(conflicts_with_any, 2);
        reveal_with_fuel(patterns_overlap_from, 4);
    }
    assert(!table_wf(t));
}

// §7.6: a known path with no allowed method yields 405 whose `Allow` list is the
// deterministic, lexicographically byte-sorted, deduplicated method set with
// HEAD implied by GET. Table order is POST, GET, DELETE; the sorted list is
// DELETE, GET, HEAD, POST for a PUT request.
proof fn method_not_allowed_ordering_check() {
    let get = seq![b'G', b'E', b'T'];
    let head = seq![b'H', b'E', b'A', b'D'];
    let post = seq![b'P', b'O', b'S', b'T'];
    let del = seq![b'D', b'E', b'L', b'E', b'T', b'E'];
    let put = seq![b'P', b'U', b'T'];
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let r1 = Route { id: 1, method: post, pattern: pat, priority: 1 };
    let r2 = Route { id: 2, method: get, pattern: pat, priority: 1 };
    let r3 = Route { id: 3, method: del, pattern: pat, priority: 1 };
    let t = Table { routes: seq![r1, r2, r3], limits: default_limits() };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    let collected: Seq<Seq<u8>> = seq![post, get, del];
    let sorted: Seq<Seq<u8>> = seq![del, get, post];
    let with_head: Seq<Seq<u8>> = seq![del, get, head, post];

    assert(match_pattern(pat, path).is_some()) by {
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
        reveal_with_fuel(sort_methods_from, 5);
        reveal_with_fuel(insert_method, 5);
        reveal_with_fuel(seq_u8_le, 8);
    }
    assert(insert_method(head, sorted) == with_head) by {
        reveal_with_fuel(insert_method, 5);
        reveal_with_fuel(seq_u8_le, 8);
    }
    assert(best_match(t, put, path) == None::<Route>) by {
        reveal(best_match);
        reveal(match_pattern);
        reveal_with_fuel(best_match_from, 5);
        reveal_with_fuel(match_segments, 3);
    }
    assert(path_matches_any(t, path)) by {
        reveal(path_matches_any);
        reveal(match_pattern);
        reveal_with_fuel(path_matches_any_from, 5);
        reveal_with_fuel(match_segments, 3);
    }
    assert(allowed_methods(t, path) == with_head) by {
        reveal(allowed_methods);
        reveal(sort_methods);
        reveal(match_pattern);
        reveal_with_fuel(collect_methods_from, 5);
        reveal_with_fuel(match_segments, 3);
        reveal_with_fuel(sort_methods_from, 5);
        reveal_with_fuel(insert_method, 5);
        reveal_with_fuel(seq_u8_le, 8);
        reveal_with_fuel(contains_method, 4);
    }
    assert(match_spec(t, put, RequestTarget::Origin(path))
        == Decision::MethodNotAllowed { allowed: with_head }) by {
        reveal(match_spec);
        reveal(match_origin);
        reveal(best_match);
        reveal(path_matches_any);
        reveal(allowed_methods);
        reveal(sort_methods);
        reveal(match_pattern);
        reveal_with_fuel(best_match_from, 5);
        reveal_with_fuel(match_segments, 3);
        reveal_with_fuel(path_matches_any_from, 5);
        reveal_with_fuel(collect_methods_from, 5);
        reveal_with_fuel(sort_methods_from, 5);
        reveal_with_fuel(insert_method, 5);
        reveal_with_fuel(seq_u8_le, 8);
        reveal_with_fuel(contains_method, 4);
    }
}

}

}
