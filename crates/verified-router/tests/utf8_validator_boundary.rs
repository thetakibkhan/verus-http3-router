//! Selected RFC 3629 boundary evidence for the trusted UTF-8 validator.
//!
//! `TCB.md` records the pinned Rust standard-library UTF-8 validator as a trusted component:
//! it is the executable counterpart of the Verus `is_valid_utf8` predicate, and equivalence
//! between the two is not proved. This file records the observed result of
//! `std::str::from_utf8` on one or more selected vectors for each named boundary class. It is
//! a spot-check table, not a proof and not a general-equivalence claim.

use std::str::from_utf8;

const ASCII: &str = "ascii";
const VALID_2: &str = "valid 2-byte";
const VALID_3: &str = "valid 3-byte";
const VALID_4: &str = "valid 4-byte";
const OVERLONG: &str = "overlong";
const SURROGATE: &str = "surrogate";
const ABOVE_MAX: &str = "above U+10FFFF";
const INVALID_CONT: &str = "invalid continuation";
const TRUNCATED: &str = "truncated";

const REQUIRED_CLASSES: &[&str] = &[
    ASCII,
    VALID_2,
    VALID_3,
    VALID_4,
    OVERLONG,
    SURROGATE,
    ABOVE_MAX,
    INVALID_CONT,
    TRUNCATED,
];

struct BoundaryCase {
    class: &'static str,
    bytes: &'static [u8],
    expect_valid: bool,
}

const RFC3629_BOUNDARIES: &[BoundaryCase] = &[
    BoundaryCase { class: ASCII, bytes: b"A", expect_valid: true },
    BoundaryCase { class: ASCII, bytes: b"hello", expect_valid: true },
    BoundaryCase { class: ASCII, bytes: &[0x7f], expect_valid: true },
    BoundaryCase { class: VALID_2, bytes: &[0xc2, 0x80], expect_valid: true },
    BoundaryCase { class: VALID_2, bytes: &[0xdf, 0xbf], expect_valid: true },
    BoundaryCase { class: VALID_3, bytes: &[0xe0, 0xa0, 0x80], expect_valid: true },
    BoundaryCase { class: VALID_3, bytes: &[0xed, 0x9f, 0xbf], expect_valid: true },
    BoundaryCase { class: VALID_3, bytes: &[0xee, 0x80, 0x80], expect_valid: true },
    BoundaryCase { class: VALID_3, bytes: &[0xef, 0xbf, 0xbf], expect_valid: true },
    BoundaryCase { class: VALID_4, bytes: &[0xf0, 0x90, 0x80, 0x80], expect_valid: true },
    BoundaryCase { class: VALID_4, bytes: &[0xf4, 0x8f, 0xbf, 0xbf], expect_valid: true },
    BoundaryCase {
        class: VALID_4,
        bytes: &[0x61, 0xc3, 0xa9, 0xe2, 0x82, 0xac, 0xf0, 0x9d, 0x84, 0x9e],
        expect_valid: true,
    },
    BoundaryCase { class: OVERLONG, bytes: &[0xc0, 0x80], expect_valid: false },
    BoundaryCase { class: OVERLONG, bytes: &[0xc1, 0xbf], expect_valid: false },
    BoundaryCase { class: OVERLONG, bytes: &[0xe0, 0x80, 0x80], expect_valid: false },
    BoundaryCase { class: OVERLONG, bytes: &[0xe0, 0x9f, 0xbf], expect_valid: false },
    BoundaryCase { class: OVERLONG, bytes: &[0xf0, 0x80, 0x80, 0x80], expect_valid: false },
    BoundaryCase { class: OVERLONG, bytes: &[0xf0, 0x8f, 0xbf, 0xbf], expect_valid: false },
    BoundaryCase { class: SURROGATE, bytes: &[0xed, 0xa0, 0x80], expect_valid: false },
    BoundaryCase { class: SURROGATE, bytes: &[0xed, 0xbf, 0xbf], expect_valid: false },
    BoundaryCase { class: ABOVE_MAX, bytes: &[0xf4, 0x90, 0x80, 0x80], expect_valid: false },
    BoundaryCase { class: ABOVE_MAX, bytes: &[0xf5, 0x80, 0x80, 0x80], expect_valid: false },
    BoundaryCase {
        class: ABOVE_MAX,
        bytes: &[0xf8, 0x88, 0x80, 0x80, 0x80],
        expect_valid: false,
    },
    BoundaryCase { class: ABOVE_MAX, bytes: &[0xfe], expect_valid: false },
    BoundaryCase { class: ABOVE_MAX, bytes: &[0xff], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0x80], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0xbf], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0xc2, 0x41], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0xe1, 0x41, 0x80], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0xe1, 0x80, 0x41], expect_valid: false },
    BoundaryCase { class: INVALID_CONT, bytes: &[0xf0, 0x90, 0x80, 0x41], expect_valid: false },
    BoundaryCase { class: TRUNCATED, bytes: &[0xc2], expect_valid: false },
    BoundaryCase { class: TRUNCATED, bytes: &[0xe0, 0xa0], expect_valid: false },
    BoundaryCase { class: TRUNCATED, bytes: &[0xe1, 0x80], expect_valid: false },
    BoundaryCase { class: TRUNCATED, bytes: &[0xf0], expect_valid: false },
    BoundaryCase { class: TRUNCATED, bytes: &[0xf0, 0x90, 0x80], expect_valid: false },
];

#[test]
fn boundary_vectors_match_pinned_std_validator() {
    for case in RFC3629_BOUNDARIES {
        let observed = from_utf8(case.bytes).is_ok();
        assert_eq!(
            observed, case.expect_valid,
            "class `{}` bytes {:02x?}: expected valid={}, pinned std::str::from_utf8 observed valid={}",
            case.class, case.bytes, case.expect_valid, observed
        );
    }
}

#[test]
fn every_named_boundary_class_is_covered() {
    for required in REQUIRED_CLASSES {
        assert!(
            RFC3629_BOUNDARIES.iter().any(|case| case.class == *required),
            "no vector recorded for boundary class: {required}"
        );
    }
}
