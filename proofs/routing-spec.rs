// Verus-only Phase-1 reference specification for the verified HTTP/3 router.
// No executable kernel: this file defines spec functions and concrete spec examples.
// RFC citations are repeated in docs/formal-specification.md with section anchors.

use vstd::prelude::*;

verus! {

pub enum LimitKind {
    PathBytes,
    PathSegments,
    SegmentBytes,
    HeaderCount,
    HeaderNameBytes,
    HeaderValueBytes,
    HeaderSectionBytes,
    MethodBytes,
    RouteCount,
    PatternSegments,
    PatternBytes,
}

pub enum PathError {
    Empty,
    NotOriginForm,
    MalformedEscape,
    EncodedSlash,
    EncodedBackslash,
    Nul,
    InvalidUtf8,
    ResidualEscape,
    RootEscape,
    Limit(LimitKind),
}

pub struct CanonicalPath {
    pub segments: Seq<Seq<u8>>,
    pub trailing_slash: bool,
}

pub enum CanonResult {
    Ok(CanonicalPath),
    Err(PathError),
}

pub enum DecodeResult {
    Ok(Seq<u8>),
    Err(PathError),
}

pub struct Limits {
    pub max_path_bytes: nat,
    pub max_path_segments: nat,
    pub max_segment_bytes: nat,
    pub max_headers: nat,
    pub max_header_name_bytes: nat,
    pub max_header_value_bytes: nat,
    pub max_method_bytes: nat,
    pub max_header_section_bytes: nat,
    pub max_routes: nat,
    pub max_pattern_segments: nat,
    pub max_pattern_bytes: nat,
}

pub open spec fn default_limits() -> Limits {
    Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 128,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    }
}

pub open spec fn is_hex(c: u8) -> bool {
    (b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F')
}

pub open spec fn hex_val(c: u8) -> u8 {
    if b'0' <= c && c <= b'9' {
        (c - b'0') as u8
    } else if b'a' <= c && c <= b'f' {
        (c - b'a' + 10) as u8
    } else {
        (c - b'A' + 10) as u8
    }
}

// One percent-decoding pass. Encoded '/', '\' and NUL are rejected before UTF-8.
pub open spec fn decode_from(input: Seq<u8>, i: int, out: Seq<u8>) -> DecodeResult
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        if input[i] == b'%' {
            if i + 2 < input.len() as int {
                if is_hex(input[i + 1]) && is_hex(input[i + 2]) {
                    let b: int = (hex_val(input[i + 1]) as int) * 16
                        + (hex_val(input[i + 2]) as int);
                    if b == 0x2f {
                        DecodeResult::Err(PathError::EncodedSlash)
                    } else if b == 0x5c {
                        DecodeResult::Err(PathError::EncodedBackslash)
                    } else if b == 0x00 {
                        DecodeResult::Err(PathError::Nul)
                    } else {
                        decode_from(input, i + 3, out.push(b as u8))
                    }
                } else {
                    DecodeResult::Err(PathError::MalformedEscape)
                }
            } else {
                DecodeResult::Err(PathError::MalformedEscape)
            }
        } else {
            decode_from(input, i + 1, out.push(input[i]))
        }
    } else {
        DecodeResult::Ok(out)
    }
}

pub open spec fn decode_once(input: Seq<u8>) -> DecodeResult {
    decode_from(input, 0, Seq::<u8>::empty())
}

pub open spec fn contains_nul_from(input: Seq<u8>, i: int) -> bool
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        if input[i] == 0 {
            true
        } else {
            contains_nul_from(input, i + 1)
        }
    } else {
        false
    }
}

pub open spec fn contains_nul(input: Seq<u8>) -> bool {
    contains_nul_from(input, 0)
}

pub open spec fn has_residual_escape_from(input: Seq<u8>, i: int) -> bool
    decreases (input.len() as int) - i
{
    if 0 <= i && i + 2 < input.len() as int {
        if input[i] == b'%' && is_hex(input[i + 1]) && is_hex(input[i + 2]) {
            true
        } else {
            has_residual_escape_from(input, i + 1)
        }
    } else {
        false
    }
}

pub open spec fn has_residual_escape(input: Seq<u8>) -> bool {
    has_residual_escape_from(input, 0)
}

// Strict UTF-8 well-formedness (RFC 3629): no overlong forms, surrogates,
// or values above U+10FFFF. The executable will use the pinned
// standard-library validator; that is recorded as an interface assumption.
pub open spec fn is_cont(b: u8) -> bool {
    0x80 <= b && b <= 0xbf
}

pub open spec fn utf8_len_at(input: Seq<u8>, i: int) -> Option<int>
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        let b = input[i];
        if b <= 0x7f {
            Some(1)
        } else if 0xc2 <= b && b <= 0xdf {
            if i + 1 < input.len() as int && is_cont(input[i + 1]) {
                Some(2)
            } else {
                None
            }
        } else if b == 0xe0 {
            if i + 2 < input.len() as int && 0xa0 <= input[i + 1] && input[i + 1] <= 0xbf
                && is_cont(input[i + 2])
            {
                Some(3)
            } else {
                None
            }
        } else if (0xe1 <= b && b <= 0xec) || (0xee <= b && b <= 0xef) {
            if i + 2 < input.len() as int && is_cont(input[i + 1]) && is_cont(input[i + 2]) {
                Some(3)
            } else {
                None
            }
        } else if b == 0xed {
            if i + 2 < input.len() as int && 0x80 <= input[i + 1] && input[i + 1] <= 0x9f
                && is_cont(input[i + 2])
            {
                Some(3)
            } else {
                None
            }
        } else if b == 0xf0 {
            if i + 3 < input.len() as int && 0x90 <= input[i + 1] && input[i + 1] <= 0xbf
                && is_cont(input[i + 2]) && is_cont(input[i + 3])
            {
                Some(4)
            } else {
                None
            }
        } else if 0xf1 <= b && b <= 0xf3 {
            if i + 3 < input.len() as int && is_cont(input[i + 1]) && is_cont(input[i + 2])
                && is_cont(input[i + 3])
            {
                Some(4)
            } else {
                None
            }
        } else if b == 0xf4 {
            if i + 3 < input.len() as int && 0x80 <= input[i + 1] && input[i + 1] <= 0x8f
                && is_cont(input[i + 2]) && is_cont(input[i + 3])
            {
                Some(4)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    }
}

pub open spec fn is_valid_utf8_from(input: Seq<u8>, i: int) -> bool
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        match utf8_len_at(input, i) {
            Some(n) => n > 0 && is_valid_utf8_from(input, i + n),
            None => false,
        }
    } else {
        true
    }
}

pub open spec fn is_valid_utf8(input: Seq<u8>) -> bool {
    is_valid_utf8_from(input, 0)
}

// :path carries "path-absolute [ "?" query ]" (RFC 9114 Section 4.3.1).
// The router splits at the first literal '?' before decoding, so a decoded
// %3F cannot create a query separator. The query is not routed.
pub open spec fn find_q(input: Seq<u8>, i: int) -> int
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        if input[i] == b'?' {
            i
        } else {
            find_q(input, i + 1)
        }
    } else {
        i
    }
}

pub open spec fn split_query(raw: Seq<u8>) -> (Seq<u8>, Seq<u8>) {
    let i = find_q(raw, 0);
    if i < raw.len() as int {
        (raw.subrange(0, i), raw.subrange(i + 1, raw.len() as int))
    } else {
        (raw, Seq::<u8>::empty())
    }
}

pub open spec fn split_from(input: Seq<u8>, i: int, start: int, out: Seq<Seq<u8>>) -> Seq<
    Seq<u8>,
>
    decreases (input.len() as int) - i
{
    if 0 <= i < input.len() as int {
        if input[i] == b'/' {
            split_from(input, i + 1, i + 1, out.push(input.subrange(start, i)))
        } else {
            split_from(input, i + 1, start, out)
        }
    } else {
        out.push(input.subrange(start, input.len() as int))
    }
}

pub open spec fn split_on_slash(input: Seq<u8>) -> Seq<Seq<u8>> {
    split_from(input, 0, 0, Seq::<Seq<u8>>::empty())
}

pub open spec fn filter_nonempty(segs: Seq<Seq<u8>>) -> Seq<Seq<u8>>
    decreases segs.len()
{
    if segs.len() == 0 {
        Seq::<Seq<u8>>::empty()
    } else if segs[0].len() == 0 {
        filter_nonempty(segs.drop_first())
    } else {
        seq![segs[0]] + filter_nonempty(segs.drop_first())
    }
}

pub open spec fn is_dot(s: Seq<u8>) -> bool {
    s.len() == 1 && s[0] == b'.'
}

pub open spec fn is_dotdot(s: Seq<u8>) -> bool {
    s.len() == 2 && s[0] == b'.' && s[1] == b'.'
}

pub open spec fn normalize_from(segs: Seq<Seq<u8>>, i: int, out: Seq<Seq<u8>>) -> Option<
    Seq<Seq<u8>>,
>
    decreases (segs.len() as int) - i
{
    if 0 <= i < segs.len() as int {
        let s = segs[i];
        if is_dot(s) {
            normalize_from(segs, i + 1, out)
        } else if is_dotdot(s) {
            if out.len() == 0 {
                None
            } else {
                normalize_from(segs, i + 1, out.subrange(0, out.len() as int - 1))
            }
        } else {
            normalize_from(segs, i + 1, out.push(s))
        }
    } else {
        Some(out)
    }
}

pub open spec fn any_segment_too_long(segs: Seq<Seq<u8>>, max: nat) -> bool
    decreases segs.len()
{
    if segs.len() == 0 {
        false
    } else {
        segs[0].len() > max || any_segment_too_long(segs.drop_first(), max)
    }
}

pub open spec fn canonicalize_path_part(decoded: Seq<u8>, limits: Limits) -> CanonResult {
    if decoded.len() == 0 {
        CanonResult::Err(PathError::Empty)
    } else if decoded.len() > limits.max_path_bytes {
        CanonResult::Err(PathError::Limit(LimitKind::PathBytes))
    } else if decoded[0] != b'/' {
        CanonResult::Err(PathError::NotOriginForm)
    } else if contains_nul(decoded) {
        CanonResult::Err(PathError::Nul)
    } else if has_residual_escape(decoded) {
        CanonResult::Err(PathError::ResidualEscape)
    } else if !is_valid_utf8(decoded) {
        CanonResult::Err(PathError::InvalidUtf8)
    } else {
        let raw_segs = split_on_slash(decoded);
        let after_lead = raw_segs.drop_first();
        let trailing = after_lead.len() > 0
            && after_lead[after_lead.len() as int - 1].len() == 0;
        let core = if trailing {
            after_lead.subrange(0, after_lead.len() as int - 1)
        } else {
            after_lead
        };
        let nonempty = filter_nonempty(core);
        let dot_trailing = nonempty.len() > 0
            && (is_dot(nonempty[nonempty.len() as int - 1])
                || is_dotdot(nonempty[nonempty.len() as int - 1]));
        let final_trailing = trailing || dot_trailing;
        match normalize_from(nonempty, 0, Seq::<Seq<u8>>::empty()) {
            None => CanonResult::Err(PathError::RootEscape),
            Some(segs) => {
                if segs.len() > limits.max_path_segments {
                    CanonResult::Err(PathError::Limit(LimitKind::PathSegments))
                } else if any_segment_too_long(segs, limits.max_segment_bytes) {
                    CanonResult::Err(PathError::Limit(LimitKind::SegmentBytes))
                } else {
                    CanonResult::Ok(CanonicalPath {
                        segments: segs,
                        trailing_slash: final_trailing,
                    })
                }
            }
        }
    }
}

pub open spec fn canonicalize(raw: Seq<u8>, limits: Limits) -> CanonResult {
    let (path_part, _query) = split_query(raw);
    if path_part.len() > limits.max_path_bytes {
        CanonResult::Err(PathError::Limit(LimitKind::PathBytes))
    } else if contains_byte(raw, b'#') {
        CanonResult::Err(PathError::NotOriginForm)
    } else {
        match decode_once(path_part) {
            DecodeResult::Err(e) => CanonResult::Err(e),
            DecodeResult::Ok(decoded) => canonicalize_path_part(decoded, limits),
        }
    }
}

pub enum HeaderError {
    UppercaseFieldName,
    PseudoAfterRegular,
    MissingPseudo,
    DuplicatePseudo,
    UndefinedPseudo,
    EmptyAuthority,
    AuthorityHostMismatch,
    AuthorityUserinfo,
    InvalidAuthority,
    InvalidHost,
    ConnectionSpecific,
    InvalidTe,
    InvalidFieldValue,
    InvalidMethod,
    InvalidScheme,
    InvalidPath,
    InvalidConnect,
    InvalidExtendedConnect,
    InvalidProtocol,
    InvalidFieldName,
    DuplicateHost,
    MissingAuthority,
    AuthorityNotAllowed,
    Limit(LimitKind),
}

pub enum Segment {
    Literal(Seq<u8>),
    Param(Seq<u8>),
    CatchAll(Seq<u8>),
}

pub struct Pattern {
    pub segments: Seq<Segment>,
    pub trailing_slash: bool,
}

pub struct Route {
    pub id: u32,
    pub method: Seq<u8>,
    pub pattern: Pattern,
    pub priority: u32,
}

pub struct Table {
    pub routes: Seq<Route>,
    pub limits: Limits,
}

pub struct Capture {
    pub name: Seq<u8>,
    pub values: Seq<Seq<u8>>,
}

pub enum Decision {
    Route { route_id: u32, captures: Seq<Capture>, effective_method: Seq<u8> },
    Options { allowed: Seq<Seq<u8>> },
    OptionsStar { allowed: Seq<Seq<u8>> },
    NotFound,
    MethodNotAllowed { allowed: Seq<Seq<u8>> },
    MalformedHeader { malformed: HeaderError },
    UnsafePath { unsafe_path: PathError },
    LimitViolation { limit: LimitKind },
    UnsupportedConnect,
}

pub enum RequestTarget {
    Origin(CanonicalPath),
    Asterisk,
}

pub open spec fn lit(s: Seq<u8>) -> Segment {
    Segment::Literal(s)
}

pub open spec fn param(n: Seq<u8>) -> Segment {
    Segment::Param(n)
}

pub open spec fn catchall(n: Seq<u8>) -> Segment {
    Segment::CatchAll(n)
}

pub open spec fn pattern(segs: Seq<Segment>, trailing: bool) -> Pattern {
    Pattern { segments: segs, trailing_slash: trailing }
}

pub open spec fn route(id: u32, method: Seq<u8>, pat: Pattern, priority: u32) -> Route {
    Route { id: id, method: method, pattern: pat, priority: priority }
}

pub open spec fn m_get() -> Seq<u8> {
    seq![b'G', b'E', b'T']
}

pub open spec fn m_head() -> Seq<u8> {
    seq![b'H', b'E', b'A', b'D']
}

pub open spec fn m_post() -> Seq<u8> {
    seq![b'P', b'O', b'S', b'T']
}

pub open spec fn m_options() -> Seq<u8> {
    seq![b'O', b'P', b'T', b'I', b'O', b'N', b'S']
}

pub open spec fn m_connect() -> Seq<u8> {
    seq![b'C', b'O', b'N', b'N', b'E', b'C', b'T']
}

pub open spec fn m_star() -> Seq<u8> {
    seq![b'*']
}

pub open spec fn is_catchall(s: Segment) -> bool {
    match s {
        Segment::CatchAll(_) => true,
        _ => false,
    }
}

pub open spec fn seg_matches(s: Segment, p: Seq<u8>) -> bool {
    match s {
        Segment::Literal(l) => l == p,
        Segment::Param(_) => p.len() > 0,
        Segment::CatchAll(_) => true,
    }
}

pub open spec fn match_segments(
    pat: Seq<Segment>,
    pat_trailing: bool,
    path: Seq<Seq<u8>>,
    path_trailing: bool,
) -> Option<Seq<Capture>>
    decreases pat.len()
{
    if pat.len() == 0 {
        if path.len() == 0 && pat_trailing == path_trailing {
            Some(Seq::<Capture>::empty())
        } else {
            None
        }
    } else {
        match pat[0] {
            Segment::CatchAll(name) => {
                if pat.len() == 1 && pat_trailing == path_trailing {
                    Some(seq![Capture { name: name, values: path }])
                } else {
                    None
                }
            },
            Segment::Literal(l) => {
                if path.len() > 0 && l == path[0] {
                    match_segments(pat.drop_first(), pat_trailing, path.drop_first(), path_trailing)
                } else {
                    None
                }
            },
            Segment::Param(name) => {
                if path.len() > 0 && path[0].len() > 0 {
                    match match_segments(
                        pat.drop_first(),
                        pat_trailing,
                        path.drop_first(),
                        path_trailing,
                    ) {
                        Some(caps) => Some(
                            seq![Capture { name: name, values: seq![path[0]] }] + caps,
                        ),
                        None => None,
                    }
                } else {
                    None
                }
            },
        }
    }
}

pub open spec fn match_pattern(pat: Pattern, path: CanonicalPath) -> Option<Seq<Capture>> {
    match_segments(
        pat.segments,
        pat.trailing_slash,
        path.segments,
        path.trailing_slash,
    )
}

pub open spec fn fill_segments(pat: Seq<Segment>, caps: Seq<Capture>) -> Option<Seq<Seq<u8>>>
    decreases pat.len()
{
    if pat.len() == 0 {
        if caps.len() == 0 {
            Some(Seq::<Seq<u8>>::empty())
        } else {
            None
        }
    } else {
        match pat[0] {
            Segment::Literal(l) => match fill_segments(pat.drop_first(), caps) {
                Some(rest) => Some(seq![l] + rest),
                None => None,
            },
            Segment::Param(_) => {
                if caps.len() > 0 && caps[0].values.len() == 1 {
                    match fill_segments(pat.drop_first(), caps.drop_first()) {
                        Some(rest) => Some(seq![caps[0].values[0]] + rest),
                        None => None,
                    }
                } else {
                    None
                }
            },
            Segment::CatchAll(_) => {
                if pat.len() == 1 && caps.len() == 1 {
                    Some(caps[0].values)
                } else {
                    None
                }
            },
        }
    }
}

pub open spec fn reconstruct(pat: Pattern, caps: Seq<Capture>) -> Option<CanonicalPath> {
    match fill_segments(pat.segments, caps) {
        Some(segs) => Some(CanonicalPath {
            segments: segs,
            trailing_slash: pat.trailing_slash,
        }),
        None => None,
    }
}

pub open spec fn patterns_overlap_from(
    p: Seq<Segment>,
    pt: bool,
    q: Seq<Segment>,
    qt: bool,
) -> bool
    decreases p.len() + q.len()
{
    if pt != qt {
        false
    } else if p.len() == 0 && q.len() == 0 {
        true
    } else if p.len() > 0 && is_catchall(p[0]) {
        true
    } else if q.len() > 0 && is_catchall(q[0]) {
        true
    } else if p.len() == 0 || q.len() == 0 {
        false
    } else {
        let a = p[0];
        let b = q[0];
        let first_overlap = if is_catchall(a) || is_catchall(b) {
            true
        } else {
            match a {
                Segment::Literal(x) => match b {
                    Segment::Literal(y) => x == y,
                    Segment::Param(_) => x.len() > 0,
                    Segment::CatchAll(_) => true,
                },
                Segment::Param(_) => match b {
                    Segment::Literal(y) => y.len() > 0,
                    Segment::Param(_) => true,
                    Segment::CatchAll(_) => true,
                },
                Segment::CatchAll(_) => true,
            }
        };
        first_overlap
            && patterns_overlap_from(p.drop_first(), pt, q.drop_first(), qt)
    }
}

pub open spec fn patterns_overlap(p: Pattern, q: Pattern) -> bool {
    patterns_overlap_from(p.segments, p.trailing_slash, q.segments, q.trailing_slash)
}

pub open spec fn conflict(r1: Route, r2: Route) -> bool {
    r1.method == r2.method && r1.priority == r2.priority
        && patterns_overlap(r1.pattern, r2.pattern)
}

pub open spec fn conflicts_with_any(r: Route, rest: Seq<Route>) -> bool
    decreases rest.len()
{
    if rest.len() == 0 {
        false
    } else {
        conflict(r, rest[0]) || conflicts_with_any(r, rest.drop_first())
    }
}

pub open spec fn no_conflicts(routes: Seq<Route>) -> bool
    decreases routes.len()
{
    if routes.len() == 0 {
        true
    } else {
        !conflicts_with_any(routes[0], routes.drop_first())
            && no_conflicts(routes.drop_first())
    }
}

pub open spec fn is_token_char(c: u8) -> bool {
    (b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'z') || (b'A' <= c && c <= b'Z')
        || c == b'!' || c == b'#' || c == b'$' || c == b'%' || c == b'&' || c == b'\''
        || c == b'*' || c == b'+' || c == b'-' || c == b'.' || c == b'^' || c == b'_'
        || c == b'`' || c == b'|' || c == b'~'
}

pub open spec fn all_token_chars(s: Seq<u8>) -> bool
    decreases s.len()
{
    if s.len() == 0 {
        true
    } else {
        is_token_char(s[0]) && all_token_chars(s.drop_first())
    }
}

pub open spec fn valid_method(m: Seq<u8>) -> bool {
    m.len() > 0 && all_token_chars(m)
}

pub open spec fn valid_param_name(n: Seq<u8>) -> bool {
    n.len() > 0 && ((b'a' <= n[0] && n[0] <= b'z') || (b'A' <= n[0] && n[0] <= b'Z')
        || n[0] == b'_') && all_token_chars(n)
}

pub open spec fn contains_byte(s: Seq<u8>, b: u8) -> bool
    decreases s.len()
{
    if s.len() == 0 {
        false
    } else {
        s[0] == b || contains_byte(s.drop_first(), b)
    }
}

pub open spec fn literal_wf(l: Seq<u8>) -> bool {
    l.len() > 0 && !contains_byte(l, b'/') && !contains_byte(l, 0)
        && !is_dot(l) && !is_dotdot(l) && is_valid_utf8(l)
}

pub open spec fn param_names(segs: Seq<Segment>) -> Seq<Seq<u8>>
    decreases segs.len()
{
    if segs.len() == 0 {
        Seq::<Seq<u8>>::empty()
    } else {
        match segs[0] {
            Segment::Literal(_) => param_names(segs.drop_first()),
            Segment::Param(n) => seq![n] + param_names(segs.drop_first()),
            Segment::CatchAll(n) => seq![n] + param_names(segs.drop_first()),
        }
    }
}

pub open spec fn names_unique_from(names: Seq<Seq<u8>>, i: int) -> bool
    decreases (names.len() as int) - i
{
    if 0 <= i < names.len() as int {
        !contains_method(names.subrange(i + 1, names.len() as int), names[i])
            && names_unique_from(names, i + 1)
    } else {
        true
    }
}

pub open spec fn names_unique(names: Seq<Seq<u8>>) -> bool {
    names_unique_from(names, 0)
}

pub open spec fn pattern_bytes(segs: Seq<Segment>) -> nat
    decreases segs.len()
{
    if segs.len() == 0 {
        0
    } else {
        (match segs[0] {
            Segment::Literal(l) => l.len(),
            Segment::Param(n) => n.len(),
            Segment::CatchAll(n) => n.len(),
        }) + pattern_bytes(segs.drop_first())
    }
}

pub open spec fn literals_and_names_wf(segs: Seq<Segment>) -> bool
    decreases segs.len()
{
    if segs.len() == 0 {
        true
    } else {
        (match segs[0] {
            Segment::Literal(l) => literal_wf(l),
            Segment::Param(n) => valid_param_name(n),
            Segment::CatchAll(n) => valid_param_name(n),
        }) && literals_and_names_wf(segs.drop_first())
    }
}

pub open spec fn catchall_terminal_from(segs: Seq<Segment>, i: int) -> bool
    decreases (segs.len() as int) - i
{
    if 0 <= i < segs.len() as int {
        if is_catchall(segs[i]) {
            i == segs.len() as int - 1
        } else {
            catchall_terminal_from(segs, i + 1)
        }
    } else {
        true
    }
}

pub open spec fn pattern_wf(p: Pattern, limits: Limits) -> bool {
    p.segments.len() <= limits.max_pattern_segments
        && pattern_bytes(p.segments) <= limits.max_pattern_bytes
        && literals_and_names_wf(p.segments)
        && names_unique(param_names(p.segments))
        && catchall_terminal_from(p.segments, 0)
}

pub open spec fn route_wf(r: Route, limits: Limits) -> bool {
    r.id != 0 && r.method != m_connect() && r.method.len() <= limits.max_method_bytes
        && valid_method(r.method) && pattern_wf(r.pattern, limits)
}

pub open spec fn table_wf(t: Table) -> bool {
    t.routes.len() <= t.limits.max_routes
        && (forall|i: int| 0 <= i < t.routes.len() ==> route_wf(t.routes[i], t.limits))
        && (forall|i: int, j: int|
            0 <= i < t.routes.len() && 0 <= j < t.routes.len() && i != j
                ==> t.routes[i].id != t.routes[j].id)
        && no_conflicts(t.routes)
}

pub open spec fn contains_method(methods: Seq<Seq<u8>>, m: Seq<u8>) -> bool
    decreases methods.len()
{
    if methods.len() == 0 {
        false
    } else {
        methods[0] == m || contains_method(methods.drop_first(), m)
    }
}

pub open spec fn seq_u8_le(a: Seq<u8>, b: Seq<u8>) -> bool
    decreases a.len() + b.len()
{
    if a.len() == 0 {
        true
    } else if b.len() == 0 {
        false
    } else if a[0] < b[0] {
        true
    } else if a[0] > b[0] {
        false
    } else {
        seq_u8_le(a.drop_first(), b.drop_first())
    }
}

pub open spec fn insert_method(m: Seq<u8>, sorted: Seq<Seq<u8>>) -> Seq<Seq<u8>>
    decreases sorted.len()
{
    if sorted.len() == 0 {
        seq![m]
    } else if m == sorted[0] {
        sorted
    } else if seq_u8_le(m, sorted[0]) {
        seq![m] + sorted
    } else {
        seq![sorted[0]] + insert_method(m, sorted.drop_first())
    }
}

pub open spec fn sort_methods_from(
    unsorted: Seq<Seq<u8>>,
    i: int,
    out: Seq<Seq<u8>>,
) -> Seq<Seq<u8>>
    decreases (unsorted.len() as int) - i
{
    if 0 <= i < unsorted.len() as int {
        sort_methods_from(unsorted, i + 1, insert_method(unsorted[i], out))
    } else {
        out
    }
}

pub open spec fn sort_methods(unsorted: Seq<Seq<u8>>) -> Seq<Seq<u8>> {
    sort_methods_from(unsorted, 0, Seq::<Seq<u8>>::empty())
}

pub open spec fn collect_methods_from(
    routes: Seq<Route>,
    path: CanonicalPath,
    out: Seq<Seq<u8>>,
) -> Seq<Seq<u8>>
    decreases routes.len()
{
    if routes.len() == 0 {
        out
    } else {
        let r = routes[0];
        let out2 = if match_pattern(r.pattern, path).is_some() {
            out.push(r.method)
        } else {
            out
        };
        collect_methods_from(routes.drop_first(), path, out2)
    }
}

pub open spec fn allowed_methods(t: Table, path: CanonicalPath) -> Seq<Seq<u8>> {
    let sorted = sort_methods(collect_methods_from(t.routes, path, Seq::<Seq<u8>>::empty()));
    if contains_method(sorted, m_get()) && !contains_method(sorted, m_head()) {
        insert_method(m_head(), sorted)
    } else {
        sorted
    }
}

pub open spec fn collect_all_methods_from(
    routes: Seq<Route>,
    out: Seq<Seq<u8>>,
) -> Seq<Seq<u8>>
    decreases routes.len()
{
    if routes.len() == 0 {
        out
    } else {
        collect_all_methods_from(routes.drop_first(), out.push(routes[0].method))
    }
}

pub open spec fn all_methods(t: Table) -> Seq<Seq<u8>> {
    let sorted = sort_methods(collect_all_methods_from(t.routes, Seq::<Seq<u8>>::empty()));
    if contains_method(sorted, m_get()) && !contains_method(sorted, m_head()) {
        insert_method(m_head(), sorted)
    } else {
        sorted
    }
}

pub open spec fn captures_for(r: Route, path: CanonicalPath) -> Seq<Capture> {
    match match_pattern(r.pattern, path) {
        Some(c) => c,
        None => Seq::<Capture>::empty(),
    }
}

pub open spec fn best_match_from(
    routes: Seq<Route>,
    method: Seq<u8>,
    path: CanonicalPath,
    best: Option<Route>,
) -> Option<Route>
    decreases routes.len()
{
    if routes.len() == 0 {
        best
    } else {
        let r = routes[0];
        let candidate = r.method == method && match_pattern(r.pattern, path).is_some();
        let next = if candidate {
            match best {
                None => Some(r),
                Some(b) => if r.priority > b.priority { Some(r) } else { best },
            }
        } else {
            best
        };
        best_match_from(routes.drop_first(), method, path, next)
    }
}

pub open spec fn best_match(t: Table, method: Seq<u8>, path: CanonicalPath) -> Option<Route> {
    best_match_from(t.routes, method, path, None::<Route>)
}

pub open spec fn path_matches_any_from(routes: Seq<Route>, path: CanonicalPath) -> bool
    decreases routes.len()
{
    if routes.len() == 0 {
        false
    } else {
        match_pattern(routes[0].pattern, path).is_some()
            || path_matches_any_from(routes.drop_first(), path)
    }
}

pub open spec fn path_matches_any(t: Table, path: CanonicalPath) -> bool {
    path_matches_any_from(t.routes, path)
}

pub open spec fn match_origin(t: Table, method: Seq<u8>, path: CanonicalPath) -> Decision {
    if method == m_connect() {
        Decision::UnsupportedConnect
    } else if method == m_options() {
        match best_match(t, m_options(), path) {
            Some(r) => Decision::Route {
                route_id: r.id,
                captures: captures_for(r, path),
                effective_method: m_options(),
            },
            None => if path_matches_any(t, path) {
                Decision::Options { allowed: allowed_methods(t, path) }
            } else {
                Decision::NotFound
            },
        }
    } else if method == m_head() {
        match best_match(t, m_head(), path) {
            Some(r) => Decision::Route {
                route_id: r.id,
                captures: captures_for(r, path),
                effective_method: m_head(),
            },
            None => match best_match(t, m_get(), path) {
                Some(r) => Decision::Route {
                    route_id: r.id,
                    captures: captures_for(r, path),
                    effective_method: m_get(),
                },
                None => if path_matches_any(t, path) {
                    Decision::MethodNotAllowed { allowed: allowed_methods(t, path) }
                } else {
                    Decision::NotFound
                },
            },
        }
    } else {
        match best_match(t, method, path) {
            Some(r) => Decision::Route {
                route_id: r.id,
                captures: captures_for(r, path),
                effective_method: method,
            },
            None => if path_matches_any(t, path) {
                Decision::MethodNotAllowed { allowed: allowed_methods(t, path) }
            } else {
                Decision::NotFound
            },
        }
    }
}

pub open spec fn match_spec(t: Table, method: Seq<u8>, target: RequestTarget) -> Decision {
    match target {
        RequestTarget::Asterisk => {
            if method == m_options() {
                Decision::OptionsStar { allowed: all_methods(t) }
            } else {
                Decision::MalformedHeader { malformed: HeaderError::InvalidPath }
            }
        },
        RequestTarget::Origin(path) => match_origin(t, method, path),
    }
}

pub open spec fn hex_digit(n: u8) -> u8 {
    if n < 10 {
        (b'0' + n) as u8
    } else {
        (b'A' + (n - 10)) as u8
    }
}

pub open spec fn encode_byte(b: u8) -> Seq<u8> {
    if b == b'%' {
        seq![b'%', b'2', b'5']
    } else if b == b'?' {
        seq![b'%', b'3', b'F']
    } else if b == b'#' {
        seq![b'%', b'2', b'3']
    } else if b < 0x20 || b == 0x7f {
        seq![b'%', hex_digit(b / 16), hex_digit(b % 16)]
    } else {
        seq![b]
    }
}

pub open spec fn encode_segment(s: Seq<u8>) -> Seq<u8>
    decreases s.len()
{
    if s.len() == 0 {
        Seq::<u8>::empty()
    } else {
        encode_byte(s[0]) + encode_segment(s.drop_first())
    }
}

pub open spec fn join_segments(segs: Seq<Seq<u8>>) -> Seq<u8>
    decreases segs.len()
{
    if segs.len() == 0 {
        Seq::<u8>::empty()
    } else if segs.len() == 1 {
        encode_segment(segs[0])
    } else {
        encode_segment(segs[0]) + seq![b'/'] + join_segments(segs.drop_first())
    }
}

pub open spec fn to_wire(c: CanonicalPath) -> Seq<u8> {
    if c.segments.len() == 0 {
        seq![b'/']
    } else {
        let tail = if c.trailing_slash { seq![b'/'] } else { Seq::<u8>::empty() };
        seq![b'/'] + join_segments(c.segments) + tail
    }
}

pub open spec fn canonical_segment_wf(s: Seq<u8>) -> bool {
    s.len() > 0 && !contains_byte(s, b'/') && !contains_byte(s, 0)
        && !is_dot(s) && !is_dotdot(s) && !has_residual_escape(s) && is_valid_utf8(s)
}

pub open spec fn canonical_is_well_formed(c: CanonicalPath) -> bool {
    (forall|i: int| 0 <= i < c.segments.len() ==> canonical_segment_wf(c.segments[i]))
        && (c.segments.len() == 0 ==> c.trailing_slash)
}

pub open spec fn seg_prefix(prefix: Seq<Seq<u8>>, path: Seq<Seq<u8>>) -> bool
    decreases prefix.len()
{
    if prefix.len() == 0 {
        true
    } else if path.len() == 0 {
        false
    } else {
        prefix[0] == path[0] && seg_prefix(prefix.drop_first(), path.drop_first())
    }
}

pub open spec fn pattern_prefix_from(prefix: Seq<Seq<u8>>, segs: Seq<Segment>) -> bool
    decreases prefix.len()
{
    if prefix.len() == 0 {
        true
    } else if segs.len() == 0 {
        false
    } else {
        match segs[0] {
            Segment::Literal(l) => l == prefix[0]
                && pattern_prefix_from(prefix.drop_first(), segs.drop_first()),
            _ => false,
        }
    }
}

pub open spec fn pattern_prefix(prefix: Seq<Seq<u8>>, pat: Pattern) -> bool {
    pattern_prefix_from(prefix, pat.segments)
}

pub open spec fn p4_idempotence_obligation(c: CanonicalPath, limits: Limits) -> bool {
    (canonical_is_well_formed(c)
        && to_wire(c).len() <= limits.max_path_bytes
        && c.segments.len() <= limits.max_path_segments
        && !any_segment_too_long(c.segments, limits.max_segment_bytes))
        ==> canonicalize(to_wire(c), limits) == CanonResult::Ok(c)
}

pub open spec fn p5_confinement_obligation(
    prefix: Seq<Seq<u8>>,
    pat: Pattern,
    path: CanonicalPath,
) -> bool {
    (pattern_prefix(prefix, pat) && match_pattern(pat, path).is_some())
        ==> seg_prefix(prefix, path.segments)
}

pub open spec fn match_scan_ops(t: Table, path: CanonicalPath) -> nat {
    (t.routes.len() + 1) * (path.segments.len() + 1)
}

pub open spec fn method_sort_ops(n: nat, limits: Limits) -> nat {
    2 * (n * (n + 1) / 2) * limits.max_method_bytes
}

pub open spec fn method_lookup_ops(n: nat, limits: Limits) -> nat {
    4 * n * limits.max_method_bytes
}

pub open spec fn method_route_scan_ops(n: nat, limits: Limits) -> nat {
    2 * n * limits.max_method_bytes
}

pub open spec fn total_match_ops(t: Table, path: CanonicalPath) -> nat {
    4 * match_scan_ops(t, path) + method_sort_ops(t.routes.len(), t.limits)
        + method_lookup_ops(t.routes.len(), t.limits)
        + method_route_scan_ops(t.routes.len(), t.limits)
}

pub open spec fn max_total_ops(limits: Limits) -> nat {
    4 * (limits.max_routes + 1) * (limits.max_path_segments + 1)
        + method_sort_ops(limits.max_routes, limits)
        + method_lookup_ops(limits.max_routes, limits)
        + method_route_scan_ops(limits.max_routes, limits)
}

pub open spec fn work_bound_holds(t: Table, path: CanonicalPath) -> bool {
    total_match_ops(t, path) <= max_total_ops(t.limits)
}

pub struct Header {
    pub name: Seq<u8>,
    pub value: Seq<u8>,
}

pub struct HeaderContext {
    pub uri_has_authority: bool,
}

pub enum PathForm {
    Origin(Seq<u8>),
    Asterisk,
    Connect,
}

pub struct ValidRequest {
    pub method: Seq<u8>,
    pub scheme: Option<Seq<u8>>,
    pub path: PathForm,
    pub authority: Option<Seq<u8>>,
    pub protocol: Option<Seq<u8>>,
}

pub enum HeaderResult {
    Ok(ValidRequest),
    Err(HeaderError),
}

pub struct HeaderState {
    pub seen_regular: bool,
    pub method: Option<Seq<u8>>,
    pub scheme: Option<Seq<u8>>,
    pub path: Option<Seq<u8>>,
    pub authority: Option<Seq<u8>>,
    pub host: Option<Seq<u8>>,
    pub protocol: Option<Seq<u8>>,
    pub count: nat,
    pub section_bytes: nat,
}

pub open spec fn initial_header_state() -> HeaderState {
    HeaderState {
        seen_regular: false,
        method: None::<Seq<u8>>,
        scheme: None::<Seq<u8>>,
        path: None::<Seq<u8>>,
        authority: None::<Seq<u8>>,
        host: None::<Seq<u8>>,
        protocol: None::<Seq<u8>>,
        count: 0,
        section_bytes: 0,
    }
}

pub open spec fn advance_header_state(
    st: HeaderState,
    name: Seq<u8>,
    value: Seq<u8>,
) -> HeaderState {
    HeaderState {
        seen_regular: st.seen_regular,
        method: st.method,
        scheme: st.scheme,
        path: st.path,
        authority: st.authority,
        host: st.host,
        protocol: st.protocol,
        count: st.count + 1,
        section_bytes: st.section_bytes + name.len() + value.len() + 32,
    }
}

pub open spec fn with_method(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: Some(v), scheme: st.scheme,
        path: st.path, authority: st.authority, host: st.host, protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_scheme(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: st.method, scheme: Some(v),
        path: st.path, authority: st.authority, host: st.host, protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_path(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: st.method, scheme: st.scheme,
        path: Some(v), authority: st.authority, host: st.host, protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_authority(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: st.method, scheme: st.scheme,
        path: st.path, authority: Some(v), host: st.host, protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_host(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: st.method, scheme: st.scheme,
        path: st.path, authority: st.authority, host: Some(v), protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_protocol(st: HeaderState, v: Seq<u8>) -> HeaderState {
    HeaderState { seen_regular: st.seen_regular, method: st.method, scheme: st.scheme,
        path: st.path, authority: st.authority, host: st.host, protocol: Some(v),
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn with_regular(st: HeaderState) -> HeaderState {
    HeaderState { seen_regular: true, method: st.method, scheme: st.scheme, path: st.path,
        authority: st.authority, host: st.host, protocol: st.protocol,
        count: st.count, section_bytes: st.section_bytes }
}

pub open spec fn is_lower_name(s: Seq<u8>) -> bool
    decreases s.len()
{
    if s.len() == 0 {
        true
    } else {
        !(b'A' <= s[0] && s[0] <= b'Z') && is_lower_name(s.drop_first())
    }
}

pub open spec fn is_pseudo(s: Seq<u8>) -> bool {
    s.len() > 0 && s[0] == b':'
}

pub open spec fn is_pseudo_name(s: Seq<u8>) -> bool {
    is_pseudo(s) && s.len() > 1 && all_token_chars(s.subrange(1, s.len() as int))
}

pub open spec fn is_field_name(s: Seq<u8>) -> bool {
    s.len() > 0 && all_token_chars(s)
}

pub open spec fn is_alpha(c: u8) -> bool {
    (b'a' <= c && c <= b'z') || (b'A' <= c && c <= b'Z')
}

pub open spec fn is_scheme_char(c: u8) -> bool {
    is_alpha(c) || (b'0' <= c && c <= b'9') || c == b'+' || c == b'-' || c == b'.'
}

pub open spec fn all_scheme_chars(s: Seq<u8>) -> bool
    decreases s.len()
{
    if s.len() == 0 {
        true
    } else {
        is_scheme_char(s[0]) && all_scheme_chars(s.drop_first())
    }
}

pub open spec fn valid_scheme(s: Seq<u8>) -> bool {
    s.len() > 0 && is_alpha(s[0]) && all_scheme_chars(s.drop_first())
}

pub open spec fn ascii_lower(b: u8) -> u8 {
    if b'A' <= b && b <= b'Z' {
        (b - b'A' + b'a') as u8
    } else {
        b
    }
}

pub open spec fn scheme_eq_ci_from(s: Seq<u8>, lit: Seq<u8>, i: int) -> bool
    decreases (s.len() as int) - i
{
    if 0 <= i < s.len() as int {
        i < lit.len() as int && ascii_lower(s[i]) == ascii_lower(lit[i])
            && scheme_eq_ci_from(s, lit, i + 1)
    } else {
        s.len() == lit.len()
    }
}

pub open spec fn scheme_eq_ci(s: Seq<u8>, lit: Seq<u8>) -> bool {
    s.len() == lit.len() && scheme_eq_ci_from(s, lit, 0)
}

pub open spec fn is_http_scheme(s: Seq<u8>) -> bool {
    scheme_eq_ci(s, seq![b'h', b't', b't', b'p'])
        || scheme_eq_ci(s, seq![b'h', b't', b't', b'p', b's'])
}

pub open spec fn is_digit(c: u8) -> bool {
    b'0' <= c && c <= b'9'
}

pub open spec fn all_digits_from(s: Seq<u8>, i: int) -> bool
    decreases (s.len() as int) - i
{
    if 0 <= i < s.len() as int {
        is_digit(s[i]) && all_digits_from(s, i + 1)
    } else {
        true
    }
}

pub open spec fn all_digits(s: Seq<u8>) -> bool {
    all_digits_from(s, 0)
}

pub open spec fn last_colon_from(s: Seq<u8>, i: int, last: int) -> int
    decreases (s.len() as int) - i
{
    if 0 <= i < s.len() as int {
        if s[i] == b':' {
            last_colon_from(s, i + 1, i)
        } else {
            last_colon_from(s, i + 1, last)
        }
    } else {
        last
    }
}

pub open spec fn authority_has_port(a: Seq<u8>) -> bool {
    let i = last_colon_from(a, 0, -1);
    i > 0 && i + 1 < a.len() as int && all_digits(a.subrange(i + 1, a.len() as int))
}

pub open spec fn contains_at(s: Seq<u8>) -> bool {
    contains_byte(s, b'@')
}

pub open spec fn is_unreserved(c: u8) -> bool {
    (b'a' <= c && c <= b'z') || (b'A' <= c && c <= b'Z')
        || (b'0' <= c && c <= b'9')
        || c == b'-' || c == b'.' || c == b'_' || c == b'~'
}

pub open spec fn is_sub_delim(c: u8) -> bool {
    c == b'!' || c == b'$' || c == b'&' || c == b'\'' || c == b'(' || c == b')'
        || c == b'*' || c == b'+' || c == b',' || c == b';' || c == b'='
}

pub open spec fn find_byte_from(s: Seq<u8>, i: int, target: u8) -> int
    decreases (s.len() as int) - i
{
    if i >= s.len() as int {
        -1
    } else if s[i] == target {
        i
    } else {
        find_byte_from(s, i + 1, target)
    }
}

pub open spec fn valid_reg_name_from(s: Seq<u8>, i: int) -> bool
    decreases (s.len() as int) - i
{
    if i >= s.len() as int {
        true
    } else if s[i] == b'%' {
        if i + 2 < s.len() as int {
            is_hex(s[i + 1]) && is_hex(s[i + 2]) && valid_reg_name_from(s, i + 3)
        } else {
            false
        }
    } else if is_unreserved(s[i]) || is_sub_delim(s[i]) {
        valid_reg_name_from(s, i + 1)
    } else {
        false
    }
}

pub open spec fn valid_reg_name(s: Seq<u8>) -> bool {
    s.len() > 0 && valid_reg_name_from(s, 0)
}

pub open spec fn is_ip_literal_char(c: u8) -> bool {
    is_hex(c) || c == b':' || c == b'.' || c == b'v' || c == b'V'
        || is_unreserved(c) || is_sub_delim(c)
}

pub open spec fn valid_ip_literal_inner_from(s: Seq<u8>, i: int) -> bool
    decreases (s.len() as int) - i
{
    if i >= s.len() as int {
        true
    } else {
        is_ip_literal_char(s[i]) && valid_ip_literal_inner_from(s, i + 1)
    }
}

pub open spec fn valid_ip_literal_inner(s: Seq<u8>) -> bool {
    s.len() > 0 && valid_ip_literal_inner_from(s, 0)
}

pub open spec fn valid_ip_literal(s: Seq<u8>) -> bool {
    s.len() >= 3 && s[0] == b'[' && s[s.len() as int - 1] == b']'
        && valid_ip_literal_inner(s.subrange(1, s.len() as int - 1))
}

pub open spec fn valid_port(p: Seq<u8>) -> bool {
    p.len() > 0 && all_digits(p)
}

pub open spec fn valid_authority_form(s: Seq<u8>, require_port: bool) -> bool {
    if s.len() == 0 {
        false
    } else if s[0] == b'[' {
        let j = find_byte_from(s, 1, b']');
        if j < 0 {
            false
        } else if j + 1 >= s.len() as int {
            !require_port && valid_ip_literal(s)
        } else if s[j + 1] == b':' {
            valid_ip_literal(s.subrange(0, j + 1))
                && valid_port(s.subrange(j + 2, s.len() as int))
        } else {
            false
        }
    } else {
        let c = find_byte_from(s, 0, b':');
        if c < 0 {
            !require_port && valid_reg_name(s)
        } else {
            valid_reg_name(s.subrange(0, c))
                && valid_port(s.subrange(c + 1, s.len() as int))
        }
    }
}

pub open spec fn valid_authority(s: Seq<u8>) -> bool {
    valid_authority_form(s, false)
}

pub open spec fn valid_host(s: Seq<u8>) -> bool {
    valid_authority_form(s, false)
}

pub open spec fn valid_authority_port_required(s: Seq<u8>) -> bool {
    valid_authority_form(s, true)
}

pub open spec fn field_value_ok_from(v: Seq<u8>, i: int) -> bool
    decreases (v.len() as int) - i
{
    if 0 <= i < v.len() as int {
        v[i] != 0 && v[i] != b'\r' && v[i] != b'\n' && field_value_ok_from(v, i + 1)
    } else {
        true
    }
}

pub open spec fn field_value_ok(v: Seq<u8>) -> bool {
    field_value_ok_from(v, 0)
}

pub open spec fn name_method() -> Seq<u8> {
    seq![b':', b'm', b'e', b't', b'h', b'o', b'd']
}

pub open spec fn name_scheme() -> Seq<u8> {
    seq![b':', b's', b'c', b'h', b'e', b'm', b'e']
}

pub open spec fn name_path() -> Seq<u8> {
    seq![b':', b'p', b'a', b't', b'h']
}

pub open spec fn name_authority() -> Seq<u8> {
    seq![b':', b'a', b'u', b't', b'h', b'o', b'r', b'i', b't', b'y']
}

pub open spec fn name_protocol() -> Seq<u8> {
    seq![b':', b'p', b'r', b'o', b't', b'o', b'c', b'o', b'l']
}

pub open spec fn name_host() -> Seq<u8> {
    seq![b'h', b'o', b's', b't']
}

pub open spec fn name_te() -> Seq<u8> {
    seq![b't', b'e']
}

pub open spec fn name_connection() -> Seq<u8> {
    seq![b'c', b'o', b'n', b'n', b'e', b'c', b't', b'i', b'o', b'n']
}

pub open spec fn name_keep_alive() -> Seq<u8> {
    seq![b'k', b'e', b'e', b'p', b'-', b'a', b'l', b'i', b'v', b'e']
}

pub open spec fn name_proxy_connection() -> Seq<u8> {
    seq![b'p', b'r', b'o', b'x', b'y', b'-', b'c', b'o', b'n', b'n', b'e', b'c', b't', b'i', b'o', b'n']
}

pub open spec fn name_transfer_encoding() -> Seq<u8> {
    seq![b't', b'r', b'a', b'n', b's', b'f', b'e', b'r', b'-', b'e', b'n', b'c', b'o', b'd', b'i', b'n', b'g']
}

pub open spec fn name_upgrade() -> Seq<u8> {
    seq![b'u', b'p', b'g', b'r', b'a', b'd', b'e']
}

pub open spec fn value_trailers() -> Seq<u8> {
    seq![b't', b'r', b'a', b'i', b'l', b'e', b'r', b's']
}

pub open spec fn is_connection_specific(n: Seq<u8>) -> bool {
    n == name_connection() || n == name_keep_alive() || n == name_proxy_connection()
        || n == name_transfer_encoding() || n == name_upgrade()
}

pub open spec fn authority_host_compatible(st: HeaderState) -> bool {
    match st.authority {
        Some(a) => match st.host {
            Some(h) => a == h,
            None => true,
        },
        None => true,
    }
}

pub open spec fn finalize_connect(st: HeaderState) -> HeaderResult {
    match st.protocol {
        Some(_) => {
            if st.scheme.is_none() || st.path.is_none() || st.authority.is_none() {
                HeaderResult::Err(HeaderError::InvalidExtendedConnect)
            } else {
                match st.path {
                    Some(raw) => {
                        if raw.len() == 0 || raw[0] != b'/' || raw == m_star() {
                            HeaderResult::Err(HeaderError::InvalidExtendedConnect)
                        } else if !authority_host_compatible(st) {
                            HeaderResult::Err(HeaderError::AuthorityHostMismatch)
                        } else {
                            HeaderResult::Ok(ValidRequest {
                                method: m_connect(),
                                scheme: st.scheme,
                                path: PathForm::Origin(raw),
                                authority: st.authority,
                                protocol: st.protocol,
                            })
                        }
                    },
                    None => HeaderResult::Err(HeaderError::InvalidExtendedConnect),
                }
            }
        },
        None => {
            if st.scheme.is_some() || st.path.is_some() {
                HeaderResult::Err(HeaderError::InvalidConnect)
            } else {
                match st.authority {
                    Some(a) => {
                        if !valid_authority_port_required(a) {
                            HeaderResult::Err(HeaderError::InvalidConnect)
                        } else if !authority_host_compatible(st) {
                            HeaderResult::Err(HeaderError::AuthorityHostMismatch)
                        } else {
                            HeaderResult::Ok(ValidRequest {
                                method: m_connect(),
                                scheme: None::<Seq<u8>>,
                                path: PathForm::Connect,
                                authority: Some(a),
                                protocol: None::<Seq<u8>>,
                            })
                        }
                    },
                    None => HeaderResult::Err(HeaderError::InvalidConnect),
                }
            }
        },
    }
}

pub open spec fn authority_host_check(
    scheme: Seq<u8>,
    method: Seq<u8>,
    raw: Seq<u8>,
    st: HeaderState,
) -> HeaderResult {
    match st.authority {
        Some(a) => match st.host {
            Some(h) => {
                if a == h {
                    HeaderResult::Ok(ValidRequest {
                        method,
                        scheme: Some(scheme),
                        path: PathForm::Origin(raw),
                        authority: Some(a),
                        protocol: None::<Seq<u8>>,
                    })
                } else {
                    HeaderResult::Err(HeaderError::AuthorityHostMismatch)
                }
            },
            None => HeaderResult::Ok(ValidRequest {
                method,
                scheme: Some(scheme),
                path: PathForm::Origin(raw),
                authority: Some(a),
                protocol: None::<Seq<u8>>,
            }),
        },
        None => HeaderResult::Ok(ValidRequest {
            method,
            scheme: Some(scheme),
            path: PathForm::Origin(raw),
            authority: None::<Seq<u8>>,
            protocol: None::<Seq<u8>>,
        }),
    }
}

pub open spec fn finalize_ordinary(
    ctx: HeaderContext,
    st: HeaderState,
    method: Seq<u8>,
) -> HeaderResult {
    match st.scheme {
        None => HeaderResult::Err(HeaderError::MissingPseudo),
        Some(scheme) => match st.path {
            None => HeaderResult::Err(HeaderError::MissingPseudo),
            Some(raw) => {
                if raw.len() == 0 {
                    HeaderResult::Err(HeaderError::InvalidPath)
                } else if raw == m_star() {
                    if method == m_options() {
                        HeaderResult::Ok(ValidRequest {
                            method,
                            scheme: Some(scheme),
                            path: PathForm::Asterisk,
                            authority: st.authority,
                            protocol: None::<Seq<u8>>,
                        })
                    } else {
                        HeaderResult::Err(HeaderError::InvalidPath)
                    }
                } else if raw[0] != b'/' {
                    HeaderResult::Err(HeaderError::InvalidPath)
                } else if is_http_scheme(scheme) {
                    if st.authority.is_none() && st.host.is_none() {
                        HeaderResult::Err(HeaderError::MissingAuthority)
                    } else {
                        authority_host_check(scheme, method, raw, st)
                    }
                } else {
                    if !ctx.uri_has_authority && (st.authority.is_some() || st.host.is_some()) {
                        HeaderResult::Err(HeaderError::AuthorityNotAllowed)
                    } else {
                        authority_host_check(scheme, method, raw, st)
                    }
                }
            },
        },
    }
}

pub open spec fn finalize_headers(ctx: HeaderContext, st: HeaderState) -> HeaderResult {
    match st.method {
        None => HeaderResult::Err(HeaderError::MissingPseudo),
        Some(method) => {
            if st.protocol.is_some() && method != m_connect() {
                HeaderResult::Err(HeaderError::InvalidProtocol)
            } else if method == m_connect() {
                finalize_connect(st)
            } else {
                finalize_ordinary(ctx, st, method)
            }
        },
    }
}

pub open spec fn validate_headers_from(
    headers: Seq<Header>,
    i: int,
    ctx: HeaderContext,
    limits: Limits,
    st: HeaderState,
) -> HeaderResult
    decreases (headers.len() as int) - i
{
    if 0 <= i < headers.len() as int {
        let h = headers[i];
        let name = h.name;
        let value = h.value;
        let count = st.count + 1;
        let bytes = st.section_bytes + name.len() + value.len() + 32;
        if count > limits.max_headers {
            HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount))
        } else if name.len() > limits.max_header_name_bytes {
            HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderNameBytes))
        } else if value.len() > limits.max_header_value_bytes {
            HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderValueBytes))
        } else if bytes > limits.max_header_section_bytes {
            HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderSectionBytes))
        } else if !is_lower_name(name) {
            HeaderResult::Err(HeaderError::UppercaseFieldName)
        } else if !field_value_ok(value) {
            HeaderResult::Err(HeaderError::InvalidFieldValue)
        } else if is_pseudo(name) {
            if st.seen_regular {
                HeaderResult::Err(HeaderError::PseudoAfterRegular)
            } else if !is_pseudo_name(name) {
                HeaderResult::Err(HeaderError::UndefinedPseudo)
            } else if name == name_method() {
                if st.method.is_some() {
                    HeaderResult::Err(HeaderError::DuplicatePseudo)
                } else if value.len() > limits.max_method_bytes {
                    HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes))
                } else if !valid_method(value) {
                    HeaderResult::Err(HeaderError::InvalidMethod)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_method(advance_header_state(st, name, value), value))
                }
            } else if name == name_scheme() {
                if st.scheme.is_some() {
                    HeaderResult::Err(HeaderError::DuplicatePseudo)
                } else if !valid_scheme(value) {
                    HeaderResult::Err(HeaderError::InvalidScheme)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_scheme(advance_header_state(st, name, value), value))
                }
            } else if name == name_path() {
                if st.path.is_some() {
                    HeaderResult::Err(HeaderError::DuplicatePseudo)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_path(advance_header_state(st, name, value), value))
                }
            } else if name == name_authority() {
                if st.authority.is_some() {
                    HeaderResult::Err(HeaderError::DuplicatePseudo)
                } else if value.len() == 0 {
                    HeaderResult::Err(HeaderError::EmptyAuthority)
                } else if contains_at(value) {
                    HeaderResult::Err(HeaderError::AuthorityUserinfo)
                } else if !valid_authority(value) {
                    HeaderResult::Err(HeaderError::InvalidAuthority)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_authority(advance_header_state(st, name, value), value))
                }
            } else if name == name_protocol() {
                if st.protocol.is_some() {
                    HeaderResult::Err(HeaderError::DuplicatePseudo)
                } else if value.len() > limits.max_method_bytes {
                    HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes))
                } else if !valid_method(value) {
                    HeaderResult::Err(HeaderError::InvalidProtocol)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_protocol(advance_header_state(st, name, value), value))
                }
            } else {
                HeaderResult::Err(HeaderError::UndefinedPseudo)
            }
        } else {
            if !is_field_name(name) {
                HeaderResult::Err(HeaderError::InvalidFieldName)
            } else if is_connection_specific(name) {
                HeaderResult::Err(HeaderError::ConnectionSpecific)
            } else if name == name_te() {
                if value == value_trailers() {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_regular(advance_header_state(st, name, value)))
                } else {
                    HeaderResult::Err(HeaderError::InvalidTe)
                }
            } else if name == name_host() {
                if st.host.is_some() {
                    HeaderResult::Err(HeaderError::DuplicateHost)
                } else if value.len() == 0 {
                    HeaderResult::Err(HeaderError::EmptyAuthority)
                } else if contains_at(value) {
                    HeaderResult::Err(HeaderError::AuthorityUserinfo)
                } else if !valid_host(value) {
                    HeaderResult::Err(HeaderError::InvalidHost)
                } else {
                    validate_headers_from(headers, i + 1, ctx, limits,
                        with_regular(with_host(advance_header_state(st, name, value), value)))
                }
            } else {
                validate_headers_from(headers, i + 1, ctx, limits,
                    with_regular(advance_header_state(st, name, value)))
            }
        }
    } else {
        finalize_headers(ctx, st)
    }
}

pub open spec fn validate_headers(
    headers: Seq<Header>,
    ctx: HeaderContext,
    limits: Limits,
) -> HeaderResult {
    validate_headers_from(headers, 0, ctx, limits, initial_header_state())
}

pub open spec fn cp(segs: Seq<Seq<u8>>, trailing: bool) -> CanonicalPath {
    CanonicalPath { segments: segs, trailing_slash: trailing }
}

pub open spec fn tbl(routes: Seq<Route>) -> Table {
    Table { routes: routes, limits: default_limits() }
}

pub open spec fn hdr(name: Seq<u8>, value: Seq<u8>) -> Header {
    Header { name: name, value: value }
}

pub open spec fn ctx_authority() -> HeaderContext {
    HeaderContext { uri_has_authority: true }
}

pub open spec fn ctx_no_authority() -> HeaderContext {
    HeaderContext { uri_has_authority: false }
}

pub mod examples {
use super::*;
use vstd::prelude::*;

proof fn canonicalize_examples() {
    assert(canonicalize(
        seq![b'/', b'a', b'/', b'.', b'.', b'/', b'b'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'b']],
        trailing_slash: false,
    })) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'2', b'e', b'%', b'2', b'e', b'/'],
        default_limits(),
    ) == CanonResult::Err(PathError::RootEscape)) by (compute);
    assert(canonicalize(
        seq![b'/', b'/', b'x'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'x']],
        trailing_slash: false,
    })) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'2', b'F'],
        default_limits(),
    ) == CanonResult::Err(PathError::EncodedSlash)) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'5', b'C'],
        default_limits(),
    ) == CanonResult::Err(PathError::EncodedBackslash)) by (compute);
    assert(canonicalize(
        seq![b'/', b'%'],
        default_limits(),
    ) == CanonResult::Err(PathError::MalformedEscape)) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'F', b'F'],
        default_limits(),
    ) == CanonResult::Err(PathError::InvalidUtf8)) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'0', b'0'],
        default_limits(),
    ) == CanonResult::Err(PathError::Nul)) by (compute);
    assert(canonicalize(
        seq![b'/', b'%', b'2', b'5', b'2', b'F'],
        default_limits(),
    ) == CanonResult::Err(PathError::ResidualEscape)) by (compute);
    assert(canonicalize(
        seq![b'/', b'a', b'?', b'x', b'=', b'1'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    })) by (compute);
    assert(canonicalize(
        seq![b'/', b'a', b'/', b'.'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: true,
    })) by (compute);
    assert(canonicalize(
        seq![b'/', b'a', b'/', b'.', b'.'],
        default_limits(),
    ) == CanonResult::Ok(CanonicalPath {
        segments: seq![],
        trailing_slash: true,
    })) by (compute);
}

proof fn serialization_examples() {
    assert(to_wire(cp(seq![], true)) == seq![b'/']) by (compute);
    assert(to_wire(cp(seq![seq![b'a']], false)) == seq![b'/', b'a']) by (compute);
    assert(to_wire(cp(seq![seq![b'a']], true)) == seq![b'/', b'a', b'/']) by (compute);
    assert(to_wire(cp(seq![seq![b'a', b'?', b'b']], false))
        == seq![b'/', b'a', b'%', b'3', b'F', b'b']) by (compute);
    assert(canonicalize(to_wire(cp(seq![seq![b'a', b'b']], false)), default_limits())
        == CanonResult::Ok(cp(seq![seq![b'a', b'b']], false))) by (compute);
    assert(canonicalize(to_wire(cp(seq![seq![b'%']], false)), default_limits())
        == CanonResult::Ok(cp(seq![seq![b'%']], false))) by (compute);
    assert(canonicalize(to_wire(cp(seq![seq![b'a']], true)), default_limits())
        == CanonResult::Ok(cp(seq![seq![b'a']], true))) by (compute);
}

proof fn p4_residual_boundary_example() {
    let s = seq![b'%', b'2', b'F'];
    assert(has_residual_escape(s)) by (compute);
    assert(!canonical_segment_wf(s)) by (compute);
    assert(!canonical_is_well_formed(cp(seq![s], false))) by (compute);
}

proof fn match_examples_basic() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'u', b's', b'e', b'r', b's'])], false), 1)]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'u', b's', b'e', b'r', b's']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() }) by (compute);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'U', b's', b'e', b'r', b's']], false)))
        == Decision::NotFound) by (compute);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'u', b's', b'e', b'r', b's']], true)))
        == Decision::NotFound) by (compute);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'u', b's', b'e', b'r', b's', b'2']], false)))
        == Decision::NotFound) by (compute);
}

proof fn match_examples_capture() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'a']), param(seq![b'x'])], false), 1)]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'a'], seq![b'b']], false)))
        == Decision::Route { route_id: 1,
            captures: seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }],
            effective_method: m_get() }) by (compute);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false))) == Decision::NotFound) by (compute);
    assert(reconstruct(pattern(seq![lit(seq![b'a']), param(seq![b'x'])], false),
        seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }])
        == Some(cp(seq![seq![b'a'], seq![b'b']], false))) by (compute);

    let c = tbl(seq![route(2, m_get(),
        pattern(seq![lit(seq![b'f', b'i', b'l', b'e', b's']),
            catchall(seq![b'r', b'e', b's', b't'])], false), 1)]);
    assert(match_spec(c, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'f', b'i', b'l', b'e', b's']], false)))
        == Decision::Route { route_id: 2,
            captures: seq![Capture { name: seq![b'r', b'e', b's', b't'],
                values: Seq::<Seq<u8>>::empty() }],
            effective_method: m_get() }) by (compute);
    assert(match_spec(c, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'f', b'i', b'l', b'e', b's'], seq![b'a']], false)))
        == Decision::Route { route_id: 2,
            captures: seq![Capture { name: seq![b'r', b'e', b's', b't'],
                values: seq![seq![b'a']] }],
            effective_method: m_get() }) by (compute);
    assert(match_spec(c, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'f', b'i', b'l', b'e', b's']], true)))
        == Decision::NotFound) by (compute);
}

proof fn match_examples_priority() {
    let t = tbl(seq![
        route(10, m_get(), pattern(seq![lit(seq![b'a']), param(seq![b'x'])], false), 10),
        route(5, m_get(), pattern(seq![lit(seq![b'a']), lit(seq![b'b'])], false), 5),
    ]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'a'], seq![b'b']], false)))
        == Decision::Route { route_id: 10,
            captures: seq![Capture { name: seq![b'x'], values: seq![seq![b'b']] }],
            effective_method: m_get() }) by (compute);

    let r1 = route(1, m_get(),
        pattern(seq![lit(seq![b'a']), param(seq![b'x'])], false), 10);
    let r2 = route(2, m_get(),
        pattern(seq![lit(seq![b'a']), lit(seq![b'b'])], false), 10);
    assert(patterns_overlap(r1.pattern, r2.pattern)) by (compute);
    assert(table_wf(tbl(seq![r1, r2])) == false) by (compute);

    let h = tbl(seq![route(1, m_get(), pattern(seq![lit(seq![b'a'])], false), 100)]);
    assert(match_spec(h, m_head(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() }) by (compute);

    let eh = tbl(seq![
        route(1, m_head(), pattern(seq![lit(seq![b'a'])], false), 1),
        route(2, m_get(), pattern(seq![lit(seq![b'a'])], false), 100),
    ]);
    assert(match_spec(eh, m_head(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_head() }) by (compute);

    let p = tbl(seq![route(1, m_post(),
        pattern(seq![lit(seq![b'a'])], false), 1)]);
    assert(match_spec(p, m_head(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::MethodNotAllowed { allowed: seq![m_post()] }) by (compute);
}

proof fn match_examples_options() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'a'])], false), 1)]);
    assert(match_spec(t, m_options(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::Options { allowed: seq![m_get(), m_head()] }) by (compute);
    assert(match_spec(t, m_options(),
        RequestTarget::Origin(cp(seq![seq![b'a', b'x']], false)))
        == Decision::NotFound) by (compute);
    assert(match_spec(t, m_options(), RequestTarget::Asterisk)
        == Decision::OptionsStar { allowed: seq![m_get(), m_head()] }) by (compute);
    assert(match_spec(t, m_get(), RequestTarget::Asterisk)
        == Decision::MalformedHeader { malformed: HeaderError::InvalidPath }) by (compute);

    let e = tbl(seq![
        route(1, m_options(), pattern(seq![lit(seq![b'a'])], false), 1),
        route(2, m_get(), pattern(seq![lit(seq![b'a'])], false), 100),
    ]);
    assert(match_spec(e, m_options(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_options() }) by (compute);

    let empty = tbl(Seq::<Route>::empty());
    assert(match_spec(empty, m_options(), RequestTarget::Asterisk)
        == Decision::OptionsStar { allowed: Seq::<Seq<u8>>::empty() }) by (compute);
    assert(match_spec(empty, m_get(), RequestTarget::Origin(cp(seq![], true)))
        == Decision::NotFound) by (compute);
}

proof fn match_examples_connect() {
    let r = route(1, m_connect(), pattern(seq![lit(seq![b'a'])], false), 1);
    assert(route_wf(r, default_limits()) == false) by (compute);
    assert(match_spec(tbl(seq![r]), m_connect(), RequestTarget::Asterisk)
        == Decision::UnsupportedConnect) by (compute);
}

proof fn header_examples_ordinary() {
    let valid = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(valid, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'h', b't', b't', b'p']),
            path: PathForm::Origin(seq![b'/']),
            authority: Some(seq![b'a']),
            protocol: None::<Seq<u8>>,
        })) by (compute);

    let missing_path = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(missing_path, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::MissingPseudo)) by (compute);

    let dup_method = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(dup_method, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::DuplicatePseudo)) by (compute);

    let after_regular = seq![
        hdr(seq![b'x'], seq![b'y']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(after_regular, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::PseudoAfterRegular)) by (compute);

    let upper = seq![
        hdr(seq![b'H', b'o', b's', b't'], seq![b'a']),
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
    ];
    assert(validate_headers(upper, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::UppercaseFieldName)) by (compute);

    let empty_auth = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), Seq::<u8>::empty()),
    ];
    assert(validate_headers(empty_auth, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::EmptyAuthority)) by (compute);

    let status = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b':', b's', b't', b'a', b't', b'u', b's'], seq![b'2', b'0', b'0']),
    ];
    assert(validate_headers(status, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::UndefinedPseudo)) by (compute);

    let foo = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b':', b'f', b'o', b'o'], seq![b'x']),
    ];
    assert(validate_headers(foo, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::UndefinedPseudo)) by (compute);
}

proof fn header_examples_authority() {
    let mismatch = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_host(), seq![b'b']),
    ];
    assert(validate_headers(mismatch, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::AuthorityHostMismatch)) by (compute);

    let userinfo = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'u', b'@', b'a']),
    ];
    assert(validate_headers(userinfo, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::AuthorityUserinfo)) by (compute);

    let missing_authority = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
    ];
    assert(validate_headers(missing_authority, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::MissingAuthority)) by (compute);

    let host_only = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_host(), seq![b'a']),
    ];
    assert(validate_headers(host_only, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'h', b't', b't', b'p']),
            path: PathForm::Origin(seq![b'/']),
            authority: None::<Seq<u8>>,
            protocol: None::<Seq<u8>>,
        })) by (compute);

    let ftp_with_authority = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'f', b't', b'p']),
        hdr(name_path(), seq![b'/', b'a']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(ftp_with_authority, ctx_no_authority(), default_limits())
        == HeaderResult::Err(HeaderError::AuthorityNotAllowed)) by (compute);
    assert(validate_headers(ftp_with_authority, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'f', b't', b'p']),
            path: PathForm::Origin(seq![b'/', b'a']),
            authority: Some(seq![b'a']),
            protocol: None::<Seq<u8>>,
        })) by (compute);
}

proof fn header_examples_fields() {
    let connection = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_connection(), seq![b'k', b'e', b'e', b'p', b'-', b'a', b'l', b'i', b'v', b'e']),
    ];
    assert(validate_headers(connection, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::ConnectionSpecific)) by (compute);

    let transfer = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_transfer_encoding(), seq![b'c', b'h', b'u', b'n', b'k', b'e', b'd']),
    ];
    assert(validate_headers(transfer, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::ConnectionSpecific)) by (compute);

    let te_bad = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(name_te(), seq![b'g', b'z', b'i', b'p']),
    ];
    assert(validate_headers(te_bad, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidTe)) by (compute);

    let nul = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
        hdr(seq![b'x'], seq![0]),
    ];
    assert(validate_headers(nul, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidFieldValue)) by (compute);

    let bad_method = seq![
        hdr(name_method(), seq![b'G', b'E', b' ', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(bad_method, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidMethod)) by (compute);

    let bad_scheme = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'1', b'x']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(bad_scheme, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidScheme)) by (compute);

    let bad_path = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'a']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(bad_path, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidPath)) by (compute);

    let star_get = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'*']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(star_get, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidPath)) by (compute);
}

proof fn header_examples_connect() {
    let ordinary = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), seq![b'a', b':', b'4', b'4', b'3']),
    ];
    assert(validate_headers(ordinary, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_connect(),
            scheme: None::<Seq<u8>>,
            path: PathForm::Connect,
            authority: Some(seq![b'a', b':', b'4', b'4', b'3']),
            protocol: None::<Seq<u8>>,
        })) by (compute);

    let with_scheme = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_authority(), seq![b'a', b':', b'4', b'4', b'3']),
    ];
    assert(validate_headers(with_scheme, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidConnect)) by (compute);

    let missing_authority = seq![hdr(name_method(), m_connect())];
    assert(validate_headers(missing_authority, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidConnect)) by (compute);

    let no_port = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(no_port, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidConnect)) by (compute);

    let extended = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(extended, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_connect(),
            scheme: Some(seq![b'h', b't', b't', b'p', b's']),
            path: PathForm::Origin(seq![b'/', b'c', b'h', b'a', b't']),
            authority: Some(seq![b'a']),
            protocol: Some(seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        })) by (compute);

    let missing_scheme = seq![
        hdr(name_method(), m_connect()),
        hdr(name_protocol(), seq![b'w', b'e', b'b']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(missing_scheme, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidExtendedConnect)) by (compute);

    let proto_get = seq![
        hdr(name_method(), m_get()),
        hdr(name_protocol(), seq![b'w', b'e', b'b']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(proto_get, ctx_authority(), default_limits())
        == HeaderResult::Err(HeaderError::InvalidProtocol)) by (compute);
}

proof fn prefix_examples() {
    assert(seg_prefix(seq![seq![b'a', b'p', b'i']],
        seq![seq![b'a', b'p', b'i'], seq![b'u', b's', b'e', b'r', b's']])) by (compute);
    assert(!seg_prefix(seq![seq![b'a', b'p', b'i']],
        seq![seq![b'a', b'p', b'i', b'x']])) by (compute);
    assert(pattern_prefix(seq![seq![b'a', b'p', b'i']],
        pattern(seq![lit(seq![b'a', b'p', b'i']), lit(seq![b'u', b's', b'e', b'r', b's'])], false)))
        by (compute);
    assert(p5_confinement_obligation(seq![seq![b'a', b'p', b'i']],
        pattern(seq![lit(seq![b'a', b'p', b'i']), lit(seq![b'u', b's', b'e', b'r', b's'])], false),
        cp(seq![seq![b'a', b'p', b'i'], seq![b'u', b's', b'e', b'r', b's']], false)))
        by (compute);
}

proof fn work_bound_examples() {
    assert(max_total_ops(default_limits()) == 1079788548) by (compute);
    let t = tbl(seq![route(1, m_get(), pattern(seq![lit(seq![b'a'])], false), 1)]);
    assert(work_bound_holds(t, cp(seq![seq![b'a']], false))) by (compute);
}

proof fn wire_root_example() {
    assert(to_wire(cp(seq![], true)) == seq![b'/']) by (compute);
}

proof fn wire_literal_example() {
    assert(to_wire(cp(seq![seq![b'a']], false)) == seq![b'/', b'a']) by (compute);
}

proof fn match_literal_example() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'u', b's', b'e', b'r', b's'])], false), 1)]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'u', b's', b'e', b'r', b's']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() }) by (compute);
}

proof fn header_valid_example() {
    let valid = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(valid, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'h', b't', b't', b'p']),
            path: PathForm::Origin(seq![b'/']),
            authority: Some(seq![b'a']),
            protocol: None::<Seq<u8>>,
        })) by (compute);
}

} // mod examples

pub mod serialization_check {
use super::*;
use vstd::prelude::*;

proof fn check() {
    assert(to_wire(cp(seq![], true)) == seq![b'/']) by (compute);
}
}

pub mod matcher_check {
use super::*;
use vstd::prelude::*;

proof fn check() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'u', b's', b'e', b'r', b's'])], false), 1)]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'u', b's', b'e', b'r', b's']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() }) by (compute);
}
}

pub mod matcher_table_check {
use super::*;
use vstd::prelude::*;

proof fn check() {
    let t = tbl(Seq::<Route>::empty());
    assert(table_wf(t)) by (compute);
    assert(match_spec(t, m_get(), RequestTarget::Origin(cp(seq![], true)))
        == Decision::NotFound) by (compute);
}
}

pub mod header_check {
use super::*;
use vstd::prelude::*;

proof fn check() {
    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 0,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let invalid = seq![hdr(seq![b'a'], Seq::<u8>::empty())];
    assert(validate_headers(invalid, ctx_authority(), limits)
        == HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount))) by (compute);
}
}

pub mod empty_table_404_check {
use super::*;
use vstd::prelude::*;

proof fn empty_table_404_proof() {
    let t = tbl(Seq::<Route>::empty());
    assert(table_wf(t)) by (compute);
    assert(best_match(t, m_get(), cp(seq![], true)) == None::<Route>) by (compute);
    assert(!path_matches_any(t, cp(seq![], true))) by (compute);
    assert(match_spec(t, m_get(), RequestTarget::Origin(cp(seq![], true)))
        == Decision::NotFound);
}
}

pub mod header_limit_check {
use super::*;
use vstd::prelude::*;

proof fn header_count_limit_proof() {
    let limits = Limits {
        max_path_bytes: 8192,
        max_path_segments: 256,
        max_segment_bytes: 2048,
        max_headers: 0,
        max_header_name_bytes: 256,
        max_header_value_bytes: 8192,
        max_method_bytes: 64,
        max_header_section_bytes: 65536,
        max_routes: 4096,
        max_pattern_segments: 256,
        max_pattern_bytes: 8192,
    };
    let hdrs = seq![hdr(seq![b'a'], Seq::<u8>::empty())];
    assert(validate_headers(hdrs, ctx_authority(), limits)
        == HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount)));
}
}

pub mod connect_dispatch_check {
use super::*;
use vstd::prelude::*;

proof fn connect_unsupported_proof() {
    let t = tbl(Seq::<Route>::empty());
    assert(match_spec(t, m_connect(), RequestTarget::Origin(cp(seq![], true)))
        == Decision::UnsupportedConnect);
}
}

pub mod p8_default_envelope_check {
use super::*;
use vstd::prelude::*;

proof fn p8_default_envelope_proof() {
    assert(max_total_ops(default_limits()) == 1079788548) by (compute);
}
}

pub mod literal_route_match_check {
use super::*;
use vstd::prelude::*;

proof fn literal_route_match_proof() {
    let p = pattern(seq![lit(seq![b'u', b's', b'e', b'r', b's'])], false);
    let path = cp(seq![seq![b'u', b's', b'e', b'r', b's']], false);
    assert(match_pattern(p, path) == Some(Seq::<Capture>::empty())) by (compute);
    let r = route(1, m_get(), p, 1);
    let t = tbl(seq![r]);
    assert(best_match(t, m_get(), path) == Some(r));
    assert(match_spec(t, m_get(), RequestTarget::Origin(path))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() });
}
}

pub mod ordinary_valid_header_check {
use super::*;
use vstd::prelude::*;

proof fn ordinary_valid_header_proof() {
    let hdrs = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    assert(validate_headers(hdrs, ctx_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'h', b't', b't', b'p', b's']),
            path: PathForm::Origin(seq![b'/']),
            authority: Some(seq![b'a']),
            protocol: None::<Seq<u8>>,
        })) by (compute);
}
}

pub mod minimal_literal_route_check {
use super::*;
use vstd::prelude::*;

proof fn minimal_literal_route_proof() {
    let t = tbl(seq![route(1, m_get(),
        pattern(seq![lit(seq![b'a'])], false), 1)]);
    assert(match_spec(t, m_get(),
        RequestTarget::Origin(cp(seq![seq![b'a']], false)))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() }) by (compute);
}
}

pub mod minimal_valid_header_check {
use super::*;
use vstd::prelude::*;

proof fn minimal_valid_header_proof() {
    let hdrs = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'a']),
        hdr(name_path(), seq![b'/']),
    ];
    assert(validate_headers(hdrs, ctx_no_authority(), default_limits())
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(seq![b'a']),
            path: PathForm::Origin(seq![b'/']),
            authority: None::<Seq<u8>>,
            protocol: None::<Seq<u8>>,
        })) by (compute);
}
}

pub mod decomposed_literal_route_check {
use super::*;
use vstd::prelude::*;

proof fn decomposed_literal_route_proof() {
    let p = pattern(seq![lit(seq![b'a'])], false);
    let path = cp(seq![seq![b'a']], false);
    assert(match_segments(p.segments, false, path.segments, false)
        == Some(Seq::<Capture>::empty())) by (compute);
    assert(match_pattern(p, path) == Some(Seq::<Capture>::empty())) by (compute);
    let r = route(1, m_get(), p, 1);
    assert(best_match_from(seq![r], m_get(), path, None::<Route>) == Some(r)) by (compute);
    assert(best_match(tbl(seq![r]), m_get(), path) == Some(r));
    assert(captures_for(r, path) == Seq::<Capture>::empty()) by (compute);
    assert(match_spec(tbl(seq![r]), m_get(), RequestTarget::Origin(path))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() });
}
}

pub mod decomposed_valid_header_check {
use super::*;
use vstd::prelude::*;

proof fn decomposed_valid_header_proof() {
    let scheme = seq![b'h', b't', b't', b'p'];
    let authority = seq![b'a'];
    let path = seq![b'/'];
    let limits = default_limits();
    let hdrs = seq![
        hdr(name_method(), m_get()),
        hdr(name_scheme(), scheme),
        hdr(name_authority(), authority),
        hdr(name_path(), path),
    ];
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_get()), m_get());
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_authority(advance_header_state(st2, name_authority(), authority), authority);
    let st4 = with_path(advance_header_state(st3, name_path(), path), path);

    assert(is_lower_name(name_method())) by (compute);
    assert(is_lower_name(name_scheme())) by (compute);
    assert(is_lower_name(name_authority())) by (compute);
    assert(is_lower_name(name_path())) by (compute);
    assert(valid_method(m_get())) by (compute);
    assert(valid_scheme(scheme)) by (compute);
    assert(!contains_at(authority)) by (compute);
    assert(field_value_ok(m_get())) by (compute);
    assert(field_value_ok(scheme)) by (compute);
    assert(field_value_ok(authority)) by (compute);
    assert(field_value_ok(path)) by (compute);

    assert(validate_headers_from(hdrs, 4, ctx_authority(), limits, st4)
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(scheme),
            path: PathForm::Origin(path),
            authority: Some(authority),
            protocol: None::<Seq<u8>>,
        })) by (compute);
    assert(validate_headers_from(hdrs, 3, ctx_authority(), limits, st3)
        == validate_headers_from(hdrs, 4, ctx_authority(), limits, st4));
    assert(validate_headers_from(hdrs, 2, ctx_authority(), limits, st2)
        == validate_headers_from(hdrs, 3, ctx_authority(), limits, st3));
    assert(validate_headers_from(hdrs, 1, ctx_authority(), limits, st1)
        == validate_headers_from(hdrs, 2, ctx_authority(), limits, st2));
    assert(validate_headers_from(hdrs, 0, ctx_authority(), limits, st0)
        == validate_headers_from(hdrs, 1, ctx_authority(), limits, st1));
    assert(validate_headers(hdrs, ctx_authority(), limits)
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(scheme),
            path: PathForm::Origin(path),
            authority: Some(authority),
            protocol: None::<Seq<u8>>,
        }));
}
}

pub mod isolated_literal_route_steps {
use super::*;
use vstd::prelude::*;

proof fn isolated_literal_route_steps_proof() {
    let p = pattern(seq![lit(seq![b'a'])], false);
    let path = cp(seq![seq![b'a']], false);
    assert(match_segments(p.segments, false, path.segments, false)
        == Some(Seq::<Capture>::empty())) by (compute);
    assert(match_pattern(p, path) == Some(Seq::<Capture>::empty())) by (compute);
    let r = route(1, m_get(), p, 1);
    assert(best_match_from(seq![r], m_get(), path, None::<Route>) == Some(r)) by (compute);
    assert(best_match(tbl(seq![r]), m_get(), path) == Some(r));
    assert(captures_for(r, path) == Seq::<Capture>::empty()) by (compute);
    assert(match_spec(tbl(seq![r]), m_get(), RequestTarget::Origin(path))
        == Decision::Route { route_id: 1, captures: Seq::<Capture>::empty(),
            effective_method: m_get() });
}
}

pub mod isolated_valid_header_steps {
use super::*;
use vstd::prelude::*;

proof fn isolated_valid_header_steps_proof() {
    let scheme = seq![b'h', b't', b't', b'p'];
    let authority = seq![b'a'];
    let path = seq![b'/'];
    let limits = default_limits();
    let hdrs = seq![
        hdr(name_method(), m_get()),
        hdr(name_scheme(), scheme),
        hdr(name_authority(), authority),
        hdr(name_path(), path),
    ];
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_get()), m_get());
    let st2 = with_scheme(advance_header_state(st1, name_scheme(), scheme), scheme);
    let st3 = with_authority(advance_header_state(st2, name_authority(), authority), authority);
    let st4 = with_path(advance_header_state(st3, name_path(), path), path);

    assert(is_lower_name(name_method())) by (compute);
    assert(is_lower_name(name_scheme())) by (compute);
    assert(is_lower_name(name_authority())) by (compute);
    assert(is_lower_name(name_path())) by (compute);
    assert(valid_method(m_get())) by (compute);
    assert(valid_scheme(scheme)) by (compute);
    assert(!contains_at(authority)) by (compute);
    assert(field_value_ok(m_get())) by (compute);
    assert(field_value_ok(scheme)) by (compute);
    assert(field_value_ok(authority)) by (compute);
    assert(field_value_ok(path)) by (compute);

    assert(validate_headers_from(hdrs, 4, ctx_authority(), limits, st4)
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(scheme),
            path: PathForm::Origin(path),
            authority: Some(authority),
            protocol: None::<Seq<u8>>,
        })) by (compute);
    assert(validate_headers_from(hdrs, 3, ctx_authority(), limits, st3)
        == validate_headers_from(hdrs, 4, ctx_authority(), limits, st4));
    assert(validate_headers_from(hdrs, 2, ctx_authority(), limits, st2)
        == validate_headers_from(hdrs, 3, ctx_authority(), limits, st3));
    assert(validate_headers_from(hdrs, 1, ctx_authority(), limits, st1)
        == validate_headers_from(hdrs, 2, ctx_authority(), limits, st2));
    assert(validate_headers_from(hdrs, 0, ctx_authority(), limits, st0)
        == validate_headers_from(hdrs, 1, ctx_authority(), limits, st1));
    assert(validate_headers(hdrs, ctx_authority(), limits)
        == HeaderResult::Ok(ValidRequest {
            method: m_get(),
            scheme: Some(scheme),
            path: PathForm::Origin(path),
            authority: Some(authority),
            protocol: None::<Seq<u8>>,
        }));
}
}

pub mod diagnostic_match_segments_leaf {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_segments_leaf_proof() {
    let p = pattern(seq![lit(seq![b'a'])], false);
    let path = cp(seq![seq![b'a']], false);
    assert(match_segments(p.segments, false, path.segments, false)
        == Some(Seq::<Capture>::empty())) by (compute);
}
}

pub mod diagnostic_match_segments_direct {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_segments_direct_proof() {
    assert(match_segments(
        seq![Segment::Literal(seq![b'a'])],
        false,
        seq![seq![b'a']],
        false,
    ) == Some(Seq::<Capture>::empty())) by (compute);
}
}

pub mod diagnostic_match_pattern_direct {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_pattern_direct_proof() {
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    assert(match_pattern(pat, path) == Some(Seq::<Capture>::empty())) by (compute);
}
}

pub mod diagnostic_match_segments_fields {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_segments_fields_proof() {
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    assert(match_segments(
        pat.segments,
        pat.trailing_slash,
        path.segments,
        path.trailing_slash,
    ) == Some(Seq::<Capture>::empty())) by (compute);
}
}

pub mod diagnostic_struct_fields_only {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_struct_fields_only_proof() {
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    assert(pat.segments == seq![Segment::Literal(seq![b'a'])]);
    assert(pat.trailing_slash == false);
    assert(path.segments == seq![seq![b'a']]);
    assert(path.trailing_slash == false);
}
}

pub mod diagnostic_match_segments_locals {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_segments_locals_proof() {
    let segs: Seq<Segment> = seq![Segment::Literal(seq![b'a'])];
    let path_segs: Seq<Seq<u8>> = seq![seq![b'a']];
    assert(match_segments(segs, false, path_segs, false)
        == Some(Seq::<Capture>::empty())) by (compute);
}
}

pub mod diagnostic_match_segments_reveal_fuel {
use super::*;
use vstd::prelude::*;

proof fn diagnostic_match_segments_reveal_fuel_proof() {
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    assert(match_segments(
        pat.segments,
        pat.trailing_slash,
        path.segments,
        path.trailing_slash,
    ) == Some(Seq::<Capture>::empty())) by {
        reveal_with_fuel(match_segments, 2);
    }
}
}

pub mod ordinary_route_direct_check {
use super::*;
use vstd::prelude::*;

proof fn ordinary_route_direct_proof() {
    let pat = Pattern {
        segments: seq![Segment::Literal(seq![b'a'])],
        trailing_slash: false,
    };
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    let r = Route {
        id: 1,
        method: m_get(),
        pattern: pat,
        priority: 0,
    };
    let t = Table {
        routes: seq![r],
        limits: default_limits(),
    };
    assert(match_pattern(pat, path) == Some(Seq::<Capture>::empty())) by {
        reveal_with_fuel(match_segments, 2);
    }
    assert(match_pattern(r.pattern, path) == Some(Seq::<Capture>::empty())) by {
        reveal_with_fuel(match_segments, 2);
    }
    assert(best_match_from(seq![r], m_get(), path, None::<Route>) == Some(r)) by {
        reveal_with_fuel(best_match_from, 2);
        reveal_with_fuel(match_segments, 2);
    }
    assert(best_match(t, m_get(), path) == Some(r)) by {
        reveal_with_fuel(best_match, 1);
        reveal_with_fuel(best_match_from, 2);
        reveal_with_fuel(match_segments, 2);
    }
    assert(captures_for(r, path) == Seq::<Capture>::empty()) by {
        reveal_with_fuel(captures_for, 1);
        reveal_with_fuel(match_segments, 2);
    }
    assert(match_spec(t, m_get(), RequestTarget::Origin(path))
        == Decision::Route {
            route_id: 1,
            captures: Seq::<Capture>::empty(),
            effective_method: m_get(),
        }) by {
        reveal_with_fuel(match_spec, 1);
        reveal_with_fuel(match_origin, 1);
        reveal_with_fuel(best_match, 1);
        reveal_with_fuel(best_match_from, 2);
        reveal_with_fuel(match_segments, 2);
        reveal_with_fuel(captures_for, 1);
    }
}
}

pub mod ordinary_valid_header_direct_check {
use super::*;
use vstd::prelude::*;

proof fn ordinary_valid_header_direct_proof() {
    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(
        advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']),
        seq![b'G', b'E', b'T'],
    );
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/']),
        seq![b'/'],
    );
    let st4 = with_authority(
        advance_header_state(st3, name_authority(), seq![b'a']),
        seq![b'a'],
    );
    let expected = HeaderResult::Ok(ValidRequest {
        method: seq![b'G', b'E', b'T'],
        scheme: Some(seq![b'h', b't', b't', b'p', b's']),
        path: PathForm::Origin(seq![b'/']),
        authority: Some(seq![b'a']),
        protocol: None::<Seq<u8>>,
    });

    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(scheme_eq_ci_from, 6);
    }
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 20);
        reveal_with_fuel(field_value_ok_from, 8);
        reveal_with_fuel(all_token_chars, 20);
        reveal_with_fuel(contains_byte, 4);
    }
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 20);
        reveal_with_fuel(field_value_ok_from, 8);
        reveal_with_fuel(all_token_chars, 20);
    }
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 20);
        reveal_with_fuel(field_value_ok_from, 8);
        reveal_with_fuel(all_token_chars, 20);
        reveal_with_fuel(all_scheme_chars, 8);
    }
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
        reveal_with_fuel(is_lower_name, 20);
        reveal_with_fuel(field_value_ok_from, 8);
        reveal_with_fuel(all_token_chars, 20);
    }
    assert(validate_headers(headers, ctx, limits) == expected) by {
        reveal_with_fuel(validate_headers_from, 1);
    }
}
}

pub mod empty_table_origin_not_found_check {
use super::*;
use vstd::prelude::*;

proof fn empty_table_origin_not_found_proof() {
    let path = CanonicalPath {
        segments: seq![seq![b'a']],
        trailing_slash: false,
    };
    let t = Table {
        routes: Seq::<Route>::empty(),
        limits: default_limits(),
    };
    assert(best_match_from(t.routes, m_get(), path, None::<Route>) == None::<Route>) by {
        reveal_with_fuel(best_match_from, 1);
    }
    assert(best_match(t, m_get(), path) == None::<Route>) by {
        reveal_with_fuel(best_match_from, 1);
    }
    assert(path_matches_any_from(t.routes, path) == false) by {
        reveal_with_fuel(path_matches_any_from, 1);
    }
    assert(path_matches_any(t, path) == false) by {
        reveal_with_fuel(path_matches_any_from, 1);
    }
    assert(match_origin(t, m_get(), path) == Decision::NotFound) by {
        reveal_with_fuel(match_origin, 1);
        reveal_with_fuel(best_match_from, 1);
        reveal_with_fuel(path_matches_any_from, 1);
    }
    assert(match_spec(t, m_get(), RequestTarget::Origin(path)) == Decision::NotFound) by {
        reveal_with_fuel(match_spec, 1);
        reveal_with_fuel(match_origin, 1);
        reveal_with_fuel(best_match_from, 1);
        reveal_with_fuel(path_matches_any_from, 1);
    }
}
}

pub mod authority_syntax_check {
use super::*;
use vstd::prelude::*;

proof fn authority_validator_examples() {
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(all_digits_from, 16);

    assert(valid_authority(seq![b'a']));
    assert(valid_authority(seq![b'a', b':', b'4', b'4', b'3']));
    assert(valid_authority(seq![b'[', b':', b':', b'1', b']', b':', b'4', b'4', b'3']));
    assert(!valid_authority(seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't']));
    assert(!valid_authority(seq![b':', b'4', b'4', b'3']));
    assert(!valid_authority(seq![b'a', b':']));
    assert(!valid_authority(seq![b'a', b':', b'x']));
    assert(valid_authority_port_required(seq![b'a', b':', b'4', b'4', b'3']));
    assert(!valid_authority_port_required(seq![b'a']));
    assert(!valid_authority_port_required(seq![b'a', b':']));
    assert(valid_host(seq![b'a']));
    assert(valid_host(seq![b'[', b':', b':', b'1', b']']));
    assert(!valid_host(seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't']));
}

proof fn malformed_host_header_reject_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 16);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 16);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![hdr(name_host(), seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't'])];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    assert(validate_headers_from(headers, 0, ctx, limits, initial_header_state())
        == HeaderResult::Err(HeaderError::InvalidHost));
    assert(validate_headers(headers, ctx, limits)
        == HeaderResult::Err(HeaderError::InvalidHost));
}

proof fn malformed_authority_header_reject_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(
        advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']),
        seq![b'G', b'E', b'T'],
    );
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p']),
        seq![b'h', b't', b't', b'p'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/']),
        seq![b'/'],
    );
    let expected = HeaderResult::Err(HeaderError::InvalidAuthority);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn connect_missing_port_reject_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 16);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 16);
    reveal_with_fuel(contains_byte, 8);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), seq![b'a']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_authority(advance_header_state(st1, name_authority(), seq![b'a']), seq![b'a']);
    let expected = HeaderResult::Err(HeaderError::InvalidConnect);
    assert(valid_authority(seq![b'a']));
    assert(is_lower_name(name_authority()));
    assert(field_value_ok(seq![b'a']));
    assert(is_pseudo_name(name_authority()));
    assert(contains_at(seq![b'a']) == false);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1)
        == validate_headers_from(headers, 2, ctx, limits, st2));
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn extended_malformed_authority_reject_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 16);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 16);
    reveal_with_fuel(find_byte_from, 16);
    reveal_with_fuel(valid_reg_name_from, 16);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        hdr(name_authority(), seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        seq![b'/', b'c', b'h', b'a', b't'],
    );
    let st4 = with_protocol(
        advance_header_state(st3, name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'],
    );
    let expected = HeaderResult::Err(HeaderError::InvalidAuthority);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn extended_connect_authority_host_mismatch_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        hdr(name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        hdr(name_host(), seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        seq![b'/', b'c', b'h', b'a', b't'],
    );
    let st4 = with_protocol(
        advance_header_state(st3, name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'],
    );
    let st5 = with_authority(
        advance_header_state(st4, name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    );
    let st6 = with_regular(with_host(
        advance_header_state(st5, name_host(), seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    ));
    let expected = HeaderResult::Err(HeaderError::AuthorityHostMismatch);
    assert(validate_headers_from(headers, 6, ctx, limits, st6) == expected);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn extended_connect_authority_host_match_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);

    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        hdr(name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        hdr(name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        hdr(name_host(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/', b'c', b'h', b'a', b't']),
        seq![b'/', b'c', b'h', b'a', b't'],
    );
    let st4 = with_protocol(
        advance_header_state(st3, name_protocol(), seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
        seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't'],
    );
    let st5 = with_authority(
        advance_header_state(st4, name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    );
    let st6 = with_regular(with_host(
        advance_header_state(st5, name_host(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    ));
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: Some(seq![b'h', b't', b't', b'p', b's']),
        path: PathForm::Origin(seq![b'/', b'c', b'h', b'a', b't']),
        authority: Some(seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        protocol: Some(seq![b'w', b'e', b'b', b's', b'o', b'c', b'k', b'e', b't']),
    });
    assert(validate_headers_from(headers, 6, ctx, limits, st6) == expected);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn ipvfuture_validator_examples() {
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_ip_literal_inner_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(all_digits_from, 16);

    assert(valid_ip_literal(seq![b'[', b'v', b'1', b'.', b'f', b'o', b'o', b']']));
    assert(valid_authority(seq![b'[', b'v', b'1', b'.', b'f', b'o', b'o', b']']));
    assert(valid_authority(seq![b'[', b'v', b'1', b'.', b'f', b'o', b'o', b']', b':', b'4', b'4', b'3']));
    assert(valid_host(seq![b'[', b'v', b'1', b'.', b'f', b'o', b'o', b']']));
    assert(!valid_ip_literal(seq![b'[', b'b', b'a', b'd', b' ', b'h', b'o', b's', b't', b']']));
    assert(!valid_authority(seq![b'[', b'v', b'1', b'.', b'f', b'o', b'o']));
    assert(!valid_authority(seq![b'b', b'a', b'd', b' ', b'h', b'o', b's', b't']));
}
}

pub mod required_header_examples_check {
use super::*;
use vstd::prelude::*;

proof fn ordinary_https_authority_host_mismatch_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(all_scheme_chars, 8);
    reveal_with_fuel(scheme_eq_ci_from, 8);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);

    let headers = seq![
        hdr(name_method(), seq![b'G', b'E', b'T']),
        hdr(name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        hdr(name_path(), seq![b'/']),
        hdr(name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        hdr(name_host(), seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(
        advance_header_state(st0, name_method(), seq![b'G', b'E', b'T']),
        seq![b'G', b'E', b'T'],
    );
    let st2 = with_scheme(
        advance_header_state(st1, name_scheme(), seq![b'h', b't', b't', b'p', b's']),
        seq![b'h', b't', b't', b'p', b's'],
    );
    let st3 = with_path(
        advance_header_state(st2, name_path(), seq![b'/']),
        seq![b'/'],
    );
    let st4 = with_authority(
        advance_header_state(st3, name_authority(), seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'g', b'o', b'o', b'd', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    );
    let st5 = with_regular(with_host(
        advance_header_state(st4, name_host(), seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e']),
        seq![b'e', b'v', b'i', b'l', b'.', b'e', b'x', b'a', b'm', b'p', b'l', b'e'],
    ));
    let expected = HeaderResult::Err(HeaderError::AuthorityHostMismatch);
    assert(validate_headers_from(headers, 5, ctx, limits, st5) == expected);
    assert(validate_headers_from(headers, 4, ctx, limits, st4) == expected);
    assert(validate_headers_from(headers, 3, ctx, limits, st3) == expected);
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}

proof fn ordinary_connect_valid_authority_proof() {
    reveal_with_fuel(validate_headers_from, 1);
    reveal_with_fuel(is_lower_name, 32);
    reveal_with_fuel(field_value_ok_from, 32);
    reveal_with_fuel(all_token_chars, 32);
    reveal_with_fuel(contains_byte, 32);
    reveal_with_fuel(find_byte_from, 32);
    reveal_with_fuel(valid_reg_name_from, 32);
    reveal_with_fuel(all_digits_from, 8);

    let auth: Seq<u8> = seq![b'e', b'x', b'a', b'm', b'p', b'l', b'e', b'.', b'c', b'o', b'm', b':', b'4', b'4', b'3'];
    let headers = seq![
        hdr(name_method(), m_connect()),
        hdr(name_authority(), auth),
    ];
    let ctx = HeaderContext { uri_has_authority: true };
    let limits = default_limits();
    let st0 = initial_header_state();
    let st1 = with_method(advance_header_state(st0, name_method(), m_connect()), m_connect());
    let st2 = with_authority(advance_header_state(st1, name_authority(), auth), auth);
    let expected = HeaderResult::Ok(ValidRequest {
        method: m_connect(),
        scheme: None::<Seq<u8>>,
        path: PathForm::Connect,
        authority: Some(auth),
        protocol: None::<Seq<u8>>,
    });
    assert(validate_headers_from(headers, 2, ctx, limits, st2) == expected);
    assert(validate_headers_from(headers, 1, ctx, limits, st1) == expected);
    assert(validate_headers_from(headers, 0, ctx, limits, st0) == expected);
    assert(validate_headers(headers, ctx, limits) == expected);
}
}

} // verus!
