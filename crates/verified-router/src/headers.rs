//! K1: ordered HTTP/3 pseudo-header validation.
//!
//! The adapter feeds the ordered decoded field list TQUIC supplies. This module
//! validates request-header semantics only; it never reorders, deduplicates,
//! re-decodes, or selects handlers, and it never writes network bytes. Input is
//! borrowed immutably and every result is a typed value.
//!
//! Scope: the Task 15 / E06 US-028..US-033 subset (P7 ordered-list validity
//! plus bounded traversal). TQUIC owns QUIC/TLS/QPACK framing; this is not full
//! HTTP/3 conformance. Section 5 items 1-6 of `docs/formal-specification.md`
//! remain open working assumptions.
//!
//! Non-HTTP schemes follow the user's decision: `uri_has_authority` is derived
//! from the presence of an exact `:authority` field. A present `:authority` is
//! therefore validated against the `uri-host [":" port]` syntax and accepted when
//! valid, while a lone `host` derives no authority and is rejected with
//! `AuthorityNotAllowed`.

/// One ordered decoded field: raw name and raw value bytes, unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: Vec<u8>,
    pub value: Vec<u8>,
}

impl Header {
    pub fn new(name: &[u8], value: &[u8]) -> Self {
        Self {
            name: name.to_vec(),
            value: value.to_vec(),
        }
    }
}

/// Target fact supplied by the adapter: does the request target name an
/// authority component? For non-HTTP schemes this is `true` iff an exact
/// `:authority` field is present; `host` alone leaves it `false`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeaderContext {
    pub uri_has_authority: bool,
}

/// Reference derivation of [`HeaderContext`] from the ordered field list.
///
/// This is the documented adapter rule, implemented here so K1 owns and tests
/// it: presence of `:authority`, not `host`, sets the bit. The scan inspects at
/// most `limits.max_headers` fields, matching the count bound `validate_headers`
/// enforces, so derivation can never walk an oversized list.
pub fn derive_header_context(headers: &[Header], limits: &Limits) -> HeaderContext {
    HeaderContext {
        uri_has_authority: headers
            .iter()
            .take(limits.max_headers)
            .any(|h| h.name.as_slice() == NAME_AUTHORITY),
    }
}

/// Effective authority fact used by finalisation, derived solely from the
/// bounded ordered header list. Authority presence is a property of an exact
/// `:authority` field, never of a caller-supplied bit: a `false` claim cannot
/// reject a present `:authority`, and a `true` claim cannot admit `host` alone
/// (Task 82). Delegating to [`derive_header_context`] keeps one source of truth.
fn effective_context(headers: &[Header], limits: &Limits) -> HeaderContext {
    derive_header_context(headers, limits)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    HeaderCount,
    HeaderNameBytes,
    HeaderValueBytes,
    HeaderSectionBytes,
    MethodBytes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

/// Numeric bounds. Shared cross-task rule: the field set mirrors the Phase-1
/// specification (`docs/formal-specification.md` §10.1). Every value remains a
/// proposed working default (Section 5 item 6, BLOCKED).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_path_bytes: usize,
    pub max_path_segments: usize,
    pub max_segment_bytes: usize,
    pub max_headers: usize,
    pub max_header_name_bytes: usize,
    pub max_header_value_bytes: usize,
    pub max_method_bytes: usize,
    pub max_header_section_bytes: usize,
    pub max_routes: usize,
    pub max_pattern_segments: usize,
    pub max_pattern_bytes: usize,
}

impl Limits {
    pub fn default_limits() -> Self {
        Self {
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
}

impl Default for Limits {
    fn default() -> Self {
        Self::default_limits()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathForm {
    Origin(Vec<u8>),
    Asterisk,
    Connect,
}

/// A well-formed request interpretation. Routing decides later; this type is
/// the result of validation only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidRequest {
    pub method: Vec<u8>,
    pub scheme: Option<Vec<u8>>,
    pub path: PathForm,
    pub authority: Option<Vec<u8>>,
    pub protocol: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeaderResult {
    Ok(ValidRequest),
    Err(HeaderError),
}

// --- field-name / value predicates -----------------------------------------

const NAME_METHOD: &[u8] = b":method";
const NAME_SCHEME: &[u8] = b":scheme";
const NAME_PATH: &[u8] = b":path";
const NAME_AUTHORITY: &[u8] = b":authority";
const NAME_PROTOCOL: &[u8] = b":protocol";
const NAME_HOST: &[u8] = b"host";
const NAME_TE: &[u8] = b"te";
const VALUE_TRAILERS: &[u8] = b"trailers";

const METHOD_CONNECT: &[u8] = b"CONNECT";
const METHOD_OPTIONS: &[u8] = b"OPTIONS";
const PATH_STAR: &[u8] = b"*";

fn is_lower_name(s: &[u8]) -> bool {
    !s.iter().any(|&c| c.is_ascii_uppercase())
}

fn is_pseudo(s: &[u8]) -> bool {
    s.first() == Some(&b':')
}

fn is_token_char(c: u8) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn all_token_chars(s: &[u8]) -> bool {
    s.iter().all(|&c| is_token_char(c))
}

fn is_pseudo_name(s: &[u8]) -> bool {
    is_pseudo(s) && s.len() > 1 && all_token_chars(&s[1..])
}

fn is_field_name(s: &[u8]) -> bool {
    !s.is_empty() && all_token_chars(s)
}

fn is_alpha(c: u8) -> bool {
    c.is_ascii_alphabetic()
}

fn is_scheme_char(c: u8) -> bool {
    is_alpha(c) || c.is_ascii_digit() || matches!(c, b'+' | b'-' | b'.')
}

fn valid_scheme(s: &[u8]) -> bool {
    !s.is_empty() && is_alpha(s[0]) && s[1..].iter().all(|&c| is_scheme_char(c))
}

fn valid_method(s: &[u8]) -> bool {
    !s.is_empty() && all_token_chars(s)
}

fn is_http_scheme(s: &[u8]) -> bool {
    s.eq_ignore_ascii_case(b"http") || s.eq_ignore_ascii_case(b"https")
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn all_digits(s: &[u8]) -> bool {
    s.iter().all(|&c| is_digit(c))
}

/// RFC 9110 §5.5 field-content bytes: HTAB, SP, VCHAR (0x21..=0x7e), and
/// obs-text (0x80..=0xff). Every other control byte is prohibited.
fn field_value_ok(v: &[u8]) -> bool {
    v.iter()
        .all(|&c| c == b'\t' || c == b' ' || c.is_ascii_graphic() || c >= 0x80)
}

fn is_connection_specific(n: &[u8]) -> bool {
    matches!(
        n,
        b"connection" | b"keep-alive" | b"proxy-connection" | b"transfer-encoding" | b"upgrade"
    )
}

// --- authority / host syntax ------------------------------------------------

fn is_unreserved(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_' | b'~')
}

fn is_sub_delim(c: u8) -> bool {
    matches!(
        c,
        b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'='
    )
}

fn is_hex(c: u8) -> bool {
    c.is_ascii_hexdigit()
}

fn find_byte(s: &[u8], from: usize, target: u8) -> Option<usize> {
    s.get(from..)
        .and_then(|tail| tail.iter().position(|&b| b == target))
        .map(|pos| pos + from)
}

fn valid_reg_name(s: &[u8]) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'%' {
            if i + 2 >= s.len() || !is_hex(s[i + 1]) || !is_hex(s[i + 2]) {
                return false;
            }
            i += 3;
        } else if is_unreserved(s[i]) || is_sub_delim(s[i]) {
            i += 1;
        } else {
            return false;
        }
    }
    true
}

fn is_ip_literal_char(c: u8) -> bool {
    is_hex(c) || matches!(c, b':' | b'.' | b'v' | b'V') || is_unreserved(c) || is_sub_delim(c)
}

fn valid_ip_literal(s: &[u8]) -> bool {
    s.len() >= 3
        && s[0] == b'['
        && s[s.len() - 1] == b']'
        && s[1..s.len() - 1].iter().all(|&c| is_ip_literal_char(c))
}

fn valid_port(p: &[u8]) -> bool {
    !p.is_empty() && all_digits(p)
}

fn valid_authority_form(s: &[u8], require_port: bool) -> bool {
    if s.is_empty() {
        return false;
    }
    if s[0] == b'[' {
        let Some(j) = find_byte(s, 1, b']') else {
            return false;
        };
        if j + 1 >= s.len() {
            !require_port && valid_ip_literal(s)
        } else if s[j + 1] == b':' {
            valid_ip_literal(&s[..=j]) && valid_port(&s[j + 2..])
        } else {
            false
        }
    } else if let Some(c) = find_byte(s, 0, b':') {
        valid_reg_name(&s[..c]) && valid_port(&s[c + 1..])
    } else {
        !require_port && valid_reg_name(s)
    }
}

fn valid_authority(s: &[u8]) -> bool {
    valid_authority_form(s, false)
}

fn valid_host(s: &[u8]) -> bool {
    valid_authority_form(s, false)
}

fn valid_authority_port_required(s: &[u8]) -> bool {
    valid_authority_form(s, true)
}

fn authority_host_compatible(authority: &Option<Vec<u8>>, host: &Option<Vec<u8>>) -> bool {
    match (authority, host) {
        (Some(a), Some(h)) => a == h,
        _ => true,
    }
}

// --- request finalisation ---------------------------------------------------

fn finalize_connect(
    scheme: Option<Vec<u8>>,
    path: Option<Vec<u8>>,
    authority: Option<Vec<u8>>,
    host: &Option<Vec<u8>>,
    protocol: Option<Vec<u8>>,
) -> HeaderResult {
    match protocol {
        Some(_) => {
            if scheme.is_none() || path.is_none() || authority.is_none() {
                return HeaderResult::Err(HeaderError::InvalidExtendedConnect);
            }
            let raw = path.expect("checked present");
            if raw.is_empty() || raw[0] != b'/' || raw == PATH_STAR {
                HeaderResult::Err(HeaderError::InvalidExtendedConnect)
            } else if !authority_host_compatible(&authority, host) {
                HeaderResult::Err(HeaderError::AuthorityHostMismatch)
            } else {
                HeaderResult::Ok(ValidRequest {
                    method: METHOD_CONNECT.to_vec(),
                    scheme,
                    path: PathForm::Origin(raw),
                    authority,
                    protocol,
                })
            }
        }
        None => {
            if scheme.is_some() || path.is_some() {
                return HeaderResult::Err(HeaderError::InvalidConnect);
            }
            match authority {
                Some(a) if valid_authority_port_required(&a) => match host {
                    Some(h) if h != &a => HeaderResult::Err(HeaderError::AuthorityHostMismatch),
                    _ => HeaderResult::Ok(ValidRequest {
                        method: METHOD_CONNECT.to_vec(),
                        scheme: None,
                        path: PathForm::Connect,
                        authority: Some(a),
                        protocol: None,
                    }),
                },
                _ => HeaderResult::Err(HeaderError::InvalidConnect),
            }
        }
    }
}

fn authority_host_check(
    scheme: Vec<u8>,
    method: Vec<u8>,
    raw: Vec<u8>,
    authority: Option<Vec<u8>>,
    host: &Option<Vec<u8>>,
) -> HeaderResult {
    match authority {
        Some(a) => match host {
            Some(h) if *h != a => HeaderResult::Err(HeaderError::AuthorityHostMismatch),
            _ => HeaderResult::Ok(ValidRequest {
                method,
                scheme: Some(scheme),
                path: PathForm::Origin(raw),
                authority: Some(a),
                protocol: None,
            }),
        },
        None => HeaderResult::Ok(ValidRequest {
            method,
            scheme: Some(scheme),
            path: PathForm::Origin(raw),
            authority: None,
            protocol: None,
        }),
    }
}

fn finalize_ordinary(
    ctx: HeaderContext,
    method: Vec<u8>,
    scheme: Option<Vec<u8>>,
    path: Option<Vec<u8>>,
    authority: Option<Vec<u8>>,
    host: &Option<Vec<u8>>,
) -> HeaderResult {
    let Some(scheme) = scheme else {
        return HeaderResult::Err(HeaderError::MissingPseudo);
    };
    let Some(raw) = path else {
        return HeaderResult::Err(HeaderError::MissingPseudo);
    };
    if raw.is_empty() {
        return HeaderResult::Err(HeaderError::InvalidPath);
    }
    if raw == PATH_STAR {
        return if method == METHOD_OPTIONS {
            HeaderResult::Ok(ValidRequest {
                method,
                scheme: Some(scheme),
                path: PathForm::Asterisk,
                authority,
                protocol: None,
            })
        } else {
            HeaderResult::Err(HeaderError::InvalidPath)
        };
    }
    if raw[0] != b'/' {
        return HeaderResult::Err(HeaderError::InvalidPath);
    }
    if is_http_scheme(&scheme) {
        if authority.is_none() && host.is_none() {
            HeaderResult::Err(HeaderError::MissingAuthority)
        } else {
            authority_host_check(scheme, method, raw, authority, host)
        }
    } else if !ctx.uri_has_authority && (authority.is_some() || host.is_some()) {
        HeaderResult::Err(HeaderError::AuthorityNotAllowed)
    } else {
        authority_host_check(scheme, method, raw, authority, host)
    }
}

/// Validate one ordered decoded field list.
///
/// The traversal visits fields in order and stops at the first failure. Work is
/// bounded by the field count and per-field name/value/section limits.
///
/// Authority presence is derived here from the bounded ordered headers, so no
/// caller-supplied bit can forge or suppress it (Task 82). The adapter still
/// uses [`derive_header_context`] for its own routing/URL bookkeeping.
pub fn validate_headers(headers: &[Header], limits: &Limits) -> HeaderResult {
    let ctx = effective_context(headers, limits);
    let mut seen_regular = false;
    let mut method: Option<Vec<u8>> = None;
    let mut scheme: Option<Vec<u8>> = None;
    let mut path: Option<Vec<u8>> = None;
    let mut authority: Option<Vec<u8>> = None;
    let mut host: Option<Vec<u8>> = None;
    let mut protocol: Option<Vec<u8>> = None;
    let mut count: usize = 0;
    let mut section_bytes: usize = 0;

    for h in headers {
        let name = h.name.as_slice();
        let value = h.value.as_slice();

        count = count.saturating_add(1);
        section_bytes = section_bytes
            .saturating_add(name.len())
            .saturating_add(value.len())
            .saturating_add(32);

        if count > limits.max_headers {
            return HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount));
        }
        if name.len() > limits.max_header_name_bytes {
            return HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderNameBytes));
        }
        if value.len() > limits.max_header_value_bytes {
            return HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderValueBytes));
        }
        if section_bytes > limits.max_header_section_bytes {
            return HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderSectionBytes));
        }
        if !is_lower_name(name) {
            return HeaderResult::Err(HeaderError::UppercaseFieldName);
        }
        if !field_value_ok(value) {
            return HeaderResult::Err(HeaderError::InvalidFieldValue);
        }

        if is_pseudo(name) {
            if seen_regular {
                return HeaderResult::Err(HeaderError::PseudoAfterRegular);
            } else if !is_pseudo_name(name) {
                return HeaderResult::Err(HeaderError::UndefinedPseudo);
            } else if name == NAME_METHOD {
                if method.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicatePseudo);
                }
                if value.len() > limits.max_method_bytes {
                    return HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes));
                }
                if !valid_method(value) {
                    return HeaderResult::Err(HeaderError::InvalidMethod);
                }
                method = Some(value.to_vec());
            } else if name == NAME_SCHEME {
                if scheme.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicatePseudo);
                }
                if !valid_scheme(value) {
                    return HeaderResult::Err(HeaderError::InvalidScheme);
                }
                scheme = Some(value.to_vec());
            } else if name == NAME_PATH {
                if path.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicatePseudo);
                }
                path = Some(value.to_vec());
            } else if name == NAME_AUTHORITY {
                if authority.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicatePseudo);
                }
                if value.is_empty() {
                    return HeaderResult::Err(HeaderError::EmptyAuthority);
                }
                if value.contains(&b'@') {
                    return HeaderResult::Err(HeaderError::AuthorityUserinfo);
                }
                if !valid_authority(value) {
                    return HeaderResult::Err(HeaderError::InvalidAuthority);
                }
                authority = Some(value.to_vec());
            } else if name == NAME_PROTOCOL {
                if protocol.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicatePseudo);
                }
                if value.len() > limits.max_method_bytes {
                    return HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes));
                }
                if !valid_method(value) {
                    return HeaderResult::Err(HeaderError::InvalidProtocol);
                }
                protocol = Some(value.to_vec());
            } else {
                return HeaderResult::Err(HeaderError::UndefinedPseudo);
            }
        } else {
            if !is_field_name(name) {
                return HeaderResult::Err(HeaderError::InvalidFieldName);
            }
            if is_connection_specific(name) {
                return HeaderResult::Err(HeaderError::ConnectionSpecific);
            }
            if name == NAME_TE {
                if value != VALUE_TRAILERS {
                    return HeaderResult::Err(HeaderError::InvalidTe);
                }
            } else if name == NAME_HOST {
                if host.is_some() {
                    return HeaderResult::Err(HeaderError::DuplicateHost);
                }
                if value.is_empty() {
                    return HeaderResult::Err(HeaderError::EmptyAuthority);
                }
                if value.contains(&b'@') {
                    return HeaderResult::Err(HeaderError::AuthorityUserinfo);
                }
                if !valid_host(value) {
                    return HeaderResult::Err(HeaderError::InvalidHost);
                }
                host = Some(value.to_vec());
            }
            seen_regular = true;
        }
    }

    let Some(method) = method else {
        return HeaderResult::Err(HeaderError::MissingPseudo);
    };
    if protocol.is_some() && method != METHOD_CONNECT {
        return HeaderResult::Err(HeaderError::InvalidProtocol);
    }
    if method == METHOD_CONNECT {
        finalize_connect(scheme, path, authority, &host, protocol)
    } else {
        finalize_ordinary(ctx, method, scheme, path, authority, &host)
    }
}
