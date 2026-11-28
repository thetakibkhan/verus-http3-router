//! K1 ordered pseudo-header validation: behavioural and adversarial corpus.
//!
//! These tests exercise the shipped synchronous kernel validator, not the Verus
//! reference model. They encode the Task 15 / E06 US-028..US-033 subset: ordered
//! decoded field lists, uniqueness, presence, pseudo-before-regular ordering,
//! field-name/value rules, authority/Host compatibility, CONNECT forms, and
//! numeric bounds. Every case is a concrete example; passing tests are evidence
//! of the executable's behaviour, not a P1-P8 theorem or full HTTP/3 conformance.
//!
//! Section 5 items 1-6 remain open working assumptions (docs/formal-specification.md
//! §12). The non-HTTP authority rule below follows the user's decision: derive
//! `uri_has_authority` from `:authority` presence and reject host alone.

use verified_router::headers::{
    derive_header_context, validate_headers, Header, HeaderError, HeaderResult, LimitKind, Limits,
    PathForm, ValidRequest,
};

fn h(name: &[u8], value: &[u8]) -> Header {
    Header::new(name, value)
}

/// Ordinary `https` request that the validator accepts.
fn valid_https() -> Vec<Header> {
    vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"example.com"),
    ]
}

fn err(headers: &[Header], expected: HeaderError) {
    assert_eq!(
        validate_headers(headers, &Limits::default_limits()),
        HeaderResult::Err(expected),
        "headers {:?}",
        headers
            .iter()
            .map(|x| (x.name.clone(), x.value.clone()))
            .collect::<Vec<_>>()
    );
}

fn ok(headers: &[Header]) -> ValidRequest {
    match validate_headers(headers, &Limits::default_limits()) {
        HeaderResult::Ok(request) => request,
        other => panic!("expected Ok, got {:?}", other),
    }
}

// ---------------------------------------------------------------------------
// US-028: ordered input contract, order/duplicate/byte preservation
// ---------------------------------------------------------------------------

#[test]
fn valid_ordinary_request_is_accepted() {
    let request = ok(&valid_https());
    assert_eq!(request.method, b"GET".to_vec());
    assert_eq!(request.scheme.as_deref(), Some(&b"https"[..]));
    assert_eq!(request.path, PathForm::Origin(b"/a".to_vec()));
    assert_eq!(request.authority.as_deref(), Some(&b"example.com"[..]));
    assert_eq!(request.protocol, None);
}

#[test]
fn accepted_input_is_not_reordered_deduplicated_or_redecoded() {
    // Regular duplicate fields are allowed and must survive the call unchanged.
    // A high byte value (0xff) is not NUL/CR/LF, so it is kept verbatim; no
    // UTF-8 re-validation or second decode happens at this boundary.
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
        h(b"x-repeat", b"one"),
        h(b"x-repeat", b"\xff"),
    ];
    let before: Vec<(Vec<u8>, Vec<u8>)> = headers
        .iter()
        .map(|x| (x.name.clone(), x.value.clone()))
        .collect();
    let request = ok(&headers);
    assert_eq!(request.method, b"GET".to_vec());
    let after: Vec<(Vec<u8>, Vec<u8>)> = headers
        .iter()
        .map(|x| (x.name.clone(), x.value.clone()))
        .collect();
    assert_eq!(before, after, "validator must not mutate the ordered input");
}

#[test]
fn order_is_observed_so_pseudo_before_regular_passes() {
    // Same fields, pseudo-headers first: valid.
    let ordered = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
        h(b"x", b"y"),
    ];
    assert!(matches!(
        validate_headers(&ordered, &Limits::default_limits()),
        HeaderResult::Ok(_)
    ));
}

#[test]
fn duplicate_pseudo_is_detected_so_duplicates_are_preserved() {
    // A de-duplicating boundary would hide the second `:method`.
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
        h(b":method", b"GET"),
    ];
    err(&headers, HeaderError::DuplicatePseudo);
}

#[test]
fn context_derivation_uses_authority_presence_not_host() {
    let with_authority = vec![h(b":authority", b"a")];
    assert!(derive_header_context(&with_authority, &Limits::default_limits()).uri_has_authority);
    let host_only = vec![h(b"host", b"a")];
    assert!(!derive_header_context(&host_only, &Limits::default_limits()).uri_has_authority);
    let empty = Vec::<Header>::new();
    assert!(!derive_header_context(&empty, &Limits::default_limits()).uri_has_authority);
}

#[test]
fn non_http_present_authority_is_validated_and_accepted() {
    // User decision: `uri_has_authority` derives from exact `:authority`
    // presence, so a present and syntactically valid non-HTTP `:authority` is
    // validated and accepted rather than rejected with AuthorityNotAllowed.
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b":authority", b"a:443"),
    ];
    assert!(derive_header_context(&headers, &Limits::default_limits()).uri_has_authority);
    let request = ok(&headers);
    assert_eq!(request.scheme.as_deref(), Some(&b"ftp"[..]));
    assert_eq!(request.authority.as_deref(), Some(&b"a:443"[..]));

    // A present but syntactically invalid `:authority` still fails authority
    // syntax, proving validity is still enforced once presence is established.
    let invalid = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b":authority", b"bad host"),
    ];
    err(&invalid, HeaderError::InvalidAuthority);
}

// ---------------------------------------------------------------------------
// US-029: presence, uniqueness, ordering, field-name/value rules
// ---------------------------------------------------------------------------

#[test]
fn missing_pseudo_headers_are_rejected() {
    let mut no_method = valid_https();
    no_method.remove(0);
    err(&no_method, HeaderError::MissingPseudo);

    let mut no_scheme = valid_https();
    no_scheme.remove(1);
    err(&no_scheme, HeaderError::MissingPseudo);

    let mut no_path = valid_https();
    no_path.remove(2);
    err(&no_path, HeaderError::MissingPseudo);
}

#[test]
fn duplicate_pseudo_headers_are_rejected() {
    let mut dup_method = valid_https();
    dup_method.push(h(b":method", b"GET"));
    err(&dup_method, HeaderError::DuplicatePseudo);

    let mut dup_path = valid_https();
    dup_path.push(h(b":path", b"/a"));
    err(&dup_path, HeaderError::DuplicatePseudo);

    let mut dup_authority = valid_https();
    dup_authority.push(h(b":authority", b"example.com"));
    err(&dup_authority, HeaderError::DuplicatePseudo);
}

#[test]
fn pseudo_after_regular_is_rejected() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b"x", b"y"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
    ];
    err(&headers, HeaderError::PseudoAfterRegular);
}

#[test]
fn undefined_request_pseudo_headers_are_rejected() {
    let mut status = valid_https();
    status.push(h(b":status", b"200"));
    // `:status` is a pseudo-header after regular? No: it is still before any
    // regular field, so it fails the defined-pseudo gate.
    err(&status, HeaderError::UndefinedPseudo);

    let mut foo = valid_https();
    foo.push(h(b":foo", b"bar"));
    err(&foo, HeaderError::UndefinedPseudo);
}

#[test]
fn uppercase_field_names_are_rejected() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b"Host", b"a"),
    ];
    err(&headers, HeaderError::UppercaseFieldName);
}

#[test]
fn invalid_field_name_and_value_bytes_are_rejected() {
    let bad_name = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b"a", b"y"),
        h(b"bad name", b"y"),
    ];
    err(&bad_name, HeaderError::InvalidFieldName);

    for bad in [&b"a\0b"[..], b"a\rb", b"a\nb"] {
        let headers = vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b":authority", b"a"),
            h(b"x", bad),
        ];
        err(&headers, HeaderError::InvalidFieldValue);
    }
}

#[test]
fn field_values_follow_rfc9110_field_content() {
    // RFC 9110 §5.5 field-content: HTAB, SP, VCHAR (0x21..=0x7e), and
    // obs-text (0x80..=0xff). Every other control byte is prohibited.
    let with_value = |value: &[u8]| {
        vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b":authority", b"a"),
            h(b"x", value),
        ]
    };
    for value in [&b"\t"[..], b" ", b"visible-!~", b"\x80\xff", b"a b\tc"] {
        let request = ok(&with_value(value));
        assert_eq!(request.method, b"GET".to_vec());
    }
    for value in [&b"\0"[..], b"\x01", b"\x0b", b"\r", b"\n", b"\x1f", b"\x7f"] {
        err(&with_value(value), HeaderError::InvalidFieldValue);
    }
}

#[test]
fn context_derivation_stops_at_header_count_limit() {
    // Finding 1: derivation must not scan an oversized list. A `:authority`
    // only past the configured count cannot flip the bit, because the oversized
    // list is rejected on count anyway; derivation work stays within the bound.
    let mut limits = Limits::default_limits();
    limits.max_headers = 2;
    let headers = vec![
        h(b"x", b"one"),
        h(b"y", b"two"),
        h(b":authority", b"past-the-limit"),
    ];
    assert!(!derive_header_context(&headers, &limits).uri_has_authority);
}

#[test]
fn host_only_non_http_cannot_be_promoted_to_authority() {
    // Task 80 finding 3 / Task 82: `host` alone does not create authority for a
    // non-HTTP scheme. Since no caller bit is accepted any more, the derived
    // authority presence is false and the request is rejected.
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b"host", b"a"),
    ];
    assert!(!derive_header_context(&headers, &Limits::default_limits()).uri_has_authority);
    assert_eq!(
        validate_headers(&headers, &Limits::default_limits()),
        HeaderResult::Err(HeaderError::AuthorityNotAllowed)
    );
}

#[test]
fn connection_specific_fields_are_rejected() {
    for name in [
        &b"connection"[..],
        b"keep-alive",
        b"proxy-connection",
        b"transfer-encoding",
        b"upgrade",
    ] {
        let headers = vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b":authority", b"a"),
            h(name, b"x"),
        ];
        err(&headers, HeaderError::ConnectionSpecific);
    }
}

#[test]
fn te_value_must_be_exactly_trailers() {
    let with_te = |value: &[u8]| {
        vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b":authority", b"a"),
            h(b"te", value),
        ]
    };
    err(&with_te(b"gzip"), HeaderError::InvalidTe);
    err(&with_te(b"trailers, deflate"), HeaderError::InvalidTe);
    err(&with_te(b"trailers;q=1"), HeaderError::InvalidTe);
    err(&with_te(b"deflate"), HeaderError::InvalidTe);
    // `te: trailers` exactly.
    let request = ok(&with_te(b"trailers"));
    assert_eq!(request.method, b"GET".to_vec());
}

#[test]
fn invalid_method_and_scheme_are_rejected() {
    let bad_method = vec![
        h(b":method", b"G T"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
    ];
    err(&bad_method, HeaderError::InvalidMethod);

    let bad_scheme = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"1http"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
    ];
    err(&bad_scheme, HeaderError::InvalidScheme);
}

#[test]
fn path_form_rules_are_enforced() {
    let empty = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b""),
        h(b":authority", b"a"),
    ];
    err(&empty, HeaderError::InvalidPath);

    let star_get = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"*"),
        h(b":authority", b"a"),
    ];
    err(&star_get, HeaderError::InvalidPath);

    let star_options = vec![
        h(b":method", b"OPTIONS"),
        h(b":scheme", b"https"),
        h(b":path", b"*"),
        h(b":authority", b"a"),
    ];
    let request = ok(&star_options);
    assert_eq!(request.path, PathForm::Asterisk);

    let non_origin = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"a"),
        h(b":authority", b"a"),
    ];
    err(&non_origin, HeaderError::InvalidPath);
}

#[test]
fn protocol_on_non_connect_is_rejected() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
        h(b":protocol", b"websocket"),
    ];
    err(&headers, HeaderError::InvalidProtocol);
}

// ---------------------------------------------------------------------------
// Authority / Host compatibility and the non-HTTP derivation rule
// ---------------------------------------------------------------------------

#[test]
fn authority_syntax_rules_are_enforced() {
    let with_authority = |value: &[u8]| {
        vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b":authority", value),
        ]
    };
    err(&with_authority(b""), HeaderError::EmptyAuthority);
    err(&with_authority(b"bad host"), HeaderError::InvalidAuthority);
    err(&with_authority(b":443"), HeaderError::InvalidAuthority);
    err(&with_authority(b"a:"), HeaderError::InvalidAuthority);
    err(&with_authority(b"a:4x"), HeaderError::InvalidAuthority);
    err(
        &with_authority(b"user@example.com"),
        HeaderError::AuthorityUserinfo,
    );

    // Accepted forms (reg-name + numeric port, bracketed IP-literal).
    for value in [&b"a:443"[..], b"[::1]:443", b"[v1.foo]"] {
        let request = ok(&with_authority(value));
        assert_eq!(request.authority.as_deref(), Some(value));
    }
}

#[test]
fn host_syntax_rules_are_enforced() {
    let with_host = |value: &[u8]| {
        vec![
            h(b":method", b"GET"),
            h(b":scheme", b"https"),
            h(b":path", b"/a"),
            h(b"host", value),
        ]
    };
    err(&with_host(b""), HeaderError::EmptyAuthority);
    err(&with_host(b"bad host"), HeaderError::InvalidHost);
    err(&with_host(b"a:"), HeaderError::InvalidHost);
    err(&with_host(b"a:4x"), HeaderError::InvalidHost);

    // HTTP accepts host alone.
    let request = ok(&with_host(b"a"));
    assert_eq!(request.authority, None);
}

#[test]
fn duplicate_host_is_rejected() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b"host", b"a"),
        h(b"host", b"a"),
    ];
    err(&headers, HeaderError::DuplicateHost);
}

#[test]
fn http_requires_authority_or_host() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
    ];
    err(&headers, HeaderError::MissingAuthority);
}

#[test]
fn authority_and_host_must_match() {
    let headers = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"good.example"),
        h(b"host", b"evil.example"),
    ];
    err(&headers, HeaderError::AuthorityHostMismatch);

    // Matching values are accepted.
    let matching = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"https"),
        h(b":path", b"/a"),
        h(b":authority", b"good.example"),
        h(b"host", b"good.example"),
    ];
    let request = ok(&matching);
    assert_eq!(request.authority.as_deref(), Some(&b"good.example"[..]));
}

#[test]
fn non_http_scheme_rejects_authority_and_host() {
    // Task 82: authority presence comes from the headers. A non-HTTP request
    // carrying `:authority` is accepted (tested elsewhere); `host` alone is
    // rejected with AuthorityNotAllowed.
    let ftp_host = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b"host", b"a"),
    ];
    err(&ftp_host, HeaderError::AuthorityNotAllowed);

    // With `:authority` present, the derived presence is true, so the ordinary
    // authority/host compatibility rule applies instead of the presence gate:
    // differing values are an AuthorityHostMismatch.
    let ftp_both = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
        h(b"host", b"b"),
    ];
    err(&ftp_both, HeaderError::AuthorityHostMismatch);
}

#[test]
fn non_http_authority_is_derived_from_headers_not_caller() {
    // Task 82: authority presence is a property of the ordered headers.
    // `validate_headers` accepts no caller bit, so the same valid non-HTTP
    // request with `:authority` is accepted, and `derive_header_context` (the
    // documented adapter helper) agrees it has authority.
    let ftp_authority = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b":authority", b"a"),
    ];
    assert!(derive_header_context(&ftp_authority, &Limits::default_limits()).uri_has_authority);
    match validate_headers(&ftp_authority, &Limits::default_limits()) {
        HeaderResult::Ok(request) => assert_eq!(request.authority.as_deref(), Some(&b"a"[..])),
        other => panic!("non-HTTP :authority must be accepted, got {:?}", other),
    }

    // `host` alone derives no authority and is rejected.
    let ftp_host = vec![
        h(b":method", b"GET"),
        h(b":scheme", b"ftp"),
        h(b":path", b"/a"),
        h(b"host", b"a"),
    ];
    assert!(!derive_header_context(&ftp_host, &Limits::default_limits()).uri_has_authority);
    assert_eq!(
        validate_headers(&ftp_host, &Limits::default_limits()),
        HeaderResult::Err(HeaderError::AuthorityNotAllowed)
    );
}

// ---------------------------------------------------------------------------
// US-030: CONNECT and extended CONNECT recognition
// ---------------------------------------------------------------------------

#[test]
fn ordinary_connect_is_unsupported_but_well_formed() {
    let headers = vec![
        h(b":method", b"CONNECT"),
        h(b":authority", b"example.com:443"),
    ];
    let request = ok(&headers);
    assert_eq!(request.method, b"CONNECT".to_vec());
    assert_eq!(request.path, PathForm::Connect);
    assert_eq!(request.scheme, None);
    assert_eq!(request.authority.as_deref(), Some(&b"example.com:443"[..]));
    assert_eq!(request.protocol, None);
}

#[test]
fn ordinary_connect_authority_and_host_must_match() {
    // Task 110 amendment: the ordinary CONNECT branch also compares `host` with
    // `:authority`, so a syntactically valid conflict is AuthorityHostMismatch.
    let conflict = vec![
        h(b":method", b"CONNECT"),
        h(b":authority", b"a:443"),
        h(b"host", b"b"),
    ];
    err(&conflict, HeaderError::AuthorityHostMismatch);

    // A matching `host` still yields the valid CONNECT interpretation.
    let matching = vec![
        h(b":method", b"CONNECT"),
        h(b":authority", b"a:443"),
        h(b"host", b"a:443"),
    ];
    let request = ok(&matching);
    assert_eq!(request.path, PathForm::Connect);
    assert_eq!(request.authority.as_deref(), Some(&b"a:443"[..]));
}

#[test]
fn malformed_connect_forms_are_distinguishable() {
    let with_scheme = vec![
        h(b":method", b"CONNECT"),
        h(b":scheme", b"https"),
        h(b":authority", b"example.com:443"),
    ];
    err(&with_scheme, HeaderError::InvalidConnect);

    let with_path = vec![
        h(b":method", b"CONNECT"),
        h(b":path", b"/a"),
        h(b":authority", b"example.com:443"),
    ];
    err(&with_path, HeaderError::InvalidConnect);

    let missing_authority = vec![h(b":method", b"CONNECT")];
    err(&missing_authority, HeaderError::InvalidConnect);

    // Syntactically valid authority missing its port.
    let missing_port = vec![h(b":method", b"CONNECT"), h(b":authority", b"a")];
    err(&missing_port, HeaderError::InvalidConnect);

    // Malformed port syntax is an authority error, distinguishable from the
    // form errors above.
    let bad_port = vec![h(b":method", b"CONNECT"), h(b":authority", b"a:")];
    err(&bad_port, HeaderError::InvalidAuthority);

    let non_digit_port = vec![h(b":method", b"CONNECT"), h(b":authority", b"a:4x")];
    err(&non_digit_port, HeaderError::InvalidAuthority);
}

#[test]
fn extended_connect_is_unsupported_but_well_formed() {
    let headers = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":path", b"/chat"),
        h(b":authority", b"server.example.com"),
    ];
    let request = ok(&headers);
    assert_eq!(request.method, b"CONNECT".to_vec());
    assert_eq!(request.path, PathForm::Origin(b"/chat".to_vec()));
    assert_eq!(request.protocol.as_deref(), Some(&b"websocket"[..]));
    assert_eq!(request.scheme.as_deref(), Some(&b"https"[..]));
}

#[test]
fn malformed_extended_connect_forms_are_rejected() {
    let missing_scheme = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":path", b"/chat"),
        h(b":authority", b"server.example.com"),
    ];
    err(&missing_scheme, HeaderError::InvalidExtendedConnect);

    let missing_path = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":authority", b"server.example.com"),
    ];
    err(&missing_path, HeaderError::InvalidExtendedConnect);

    let asterisk_path = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":path", b"*"),
        h(b":authority", b"server.example.com"),
    ];
    err(&asterisk_path, HeaderError::InvalidExtendedConnect);

    let authority_mismatch = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":path", b"/chat"),
        h(b":authority", b"good.example"),
        h(b"host", b"evil.example"),
    ];
    err(&authority_mismatch, HeaderError::AuthorityHostMismatch);

    let bad_authority = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":path", b"/chat"),
        h(b":authority", b"bad host"),
    ];
    err(&bad_authority, HeaderError::InvalidAuthority);
}

// ---------------------------------------------------------------------------
// US-028/US-032: numeric bounds (bounded work)
// ---------------------------------------------------------------------------

#[test]
fn numeric_limits_are_enforced() {
    let mut limits = Limits::default_limits();
    limits.max_headers = 0;
    assert_eq!(
        validate_headers(&[h(b"x", b"y")], &limits),
        HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderCount))
    );

    let mut limits = Limits::default_limits();
    limits.max_header_name_bytes = 0;
    assert_eq!(
        validate_headers(&[h(b"x", b"y")], &limits),
        HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderNameBytes))
    );

    let mut limits = Limits::default_limits();
    limits.max_header_value_bytes = 0;
    assert_eq!(
        validate_headers(&[h(b"x", b"y")], &limits),
        HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderValueBytes))
    );

    // name + value + 32 bytes per field (RFC 9114 §4.2.2): 1 + 1 + 32 = 34.
    let mut limits = Limits::default_limits();
    limits.max_header_section_bytes = 33;
    assert_eq!(
        validate_headers(&[h(b"x", b"y")], &limits),
        HeaderResult::Err(HeaderError::Limit(LimitKind::HeaderSectionBytes))
    );

    let mut limits = Limits::default_limits();
    limits.max_method_bytes = 2;
    assert_eq!(
        validate_headers(
            &[
                h(b":method", b"GET"),
                h(b":scheme", b"https"),
                h(b":path", b"/")
            ],
            &limits
        ),
        HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes))
    );
}

#[test]
fn over_limit_protocol_is_reported_as_method_bytes() {
    let mut limits = Limits::default_limits();
    limits.max_method_bytes = 7;
    let headers = vec![
        h(b":method", b"CONNECT"),
        h(b":protocol", b"websocket"),
        h(b":scheme", b"https"),
        h(b":path", b"/chat"),
        h(b":authority", b"good.example"),
    ];
    assert_eq!(
        validate_headers(&headers, &limits),
        HeaderResult::Err(HeaderError::Limit(LimitKind::MethodBytes))
    );
}
