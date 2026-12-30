// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) Matthew & Contributors — Free Software (GNU GPLv3)

// 1p
use std::collections::BTreeMap;

// 2p
use lib_rs::json::{json_parse, json_stringify, json_stringify_pretty, JsonValue, JSON_MAX_DEPTH};

// 3p
// (none)

#[test]
fn parses_primitives_and_numbers() {
    assert_eq!(json_parse(" null "), Ok(JsonValue::Null));
    assert_eq!(json_parse("true"), Ok(JsonValue::Bool(true)));
    assert_eq!(json_parse("false"), Ok(JsonValue::Bool(false)));
    assert_eq!(json_parse("0"), Ok(JsonValue::Number(0.0)));
    assert_eq!(json_parse("-42.5"), Ok(JsonValue::Number(-42.5)));
    assert_eq!(json_parse("1.25e2"), Ok(JsonValue::Number(125.0)));
    assert_eq!(json_parse("1E-2"), Ok(JsonValue::Number(0.01)));
}

#[test]
fn parses_escapes_and_surrogate_pairs() {
    let input = r#""hello\n\t\"\\\/\b\f\u0041\uD834\uDD1E""#;
    let parsed = json_parse(input);
    assert_eq!(
        parsed,
        Ok(JsonValue::String("hello\n\t\"\\/\x08\x0C\u{0041}\u{1D11E}".to_string()))
    );
}

#[test]
fn parses_nested_object_and_roundtrips() {
    let input = r#"{
        "preset": "Ice Choir",
        "groups": [
            { "name": "main", "volume": 0.8, "enabled": true },
            { "name": "sub", "tags": null }
        ]
    }"#;
    let val = match json_parse(input) {
        Ok(v) => v,
        Err(e) => panic!("unexpected parse error: {e}"),
    };
    assert_eq!(val.get("preset").and_then(JsonValue::as_str), Some("Ice Choir"));
    assert_eq!(
        val.get("groups")
            .and_then(|g| g.index(0))
            .and_then(|o| o.get("volume"))
            .and_then(JsonValue::as_f64),
        Some(0.8)
    );

    let compact = json_stringify(&val);
    let pretty = json_stringify_pretty(&val, 2);
    assert_eq!(json_parse(&compact), Ok(val.clone()));
    assert_eq!(json_parse(&pretty), Ok(val));
}

#[test]
fn rejects_malformed_json_and_tracks_position() {
    assert!(json_parse("").is_err());
    assert!(json_parse("01").is_err());
    assert!(json_parse("[1, 2,]").is_err());
    assert!(json_parse(r#"{"a": 1,}"#).is_err());
    assert!(json_parse("true false").is_err());
    assert!(json_parse("\"line\nbreak\"").is_err());
    assert!(json_parse(r#""\uD800""#).is_err());
    assert!(json_parse(r#""\uDC00""#).is_err());

    let err = match json_parse("{\n  \"k\": @\n}") {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    };
    assert_eq!(err.line, 2);
    assert_eq!(err.col, 8);
}

#[test]
fn enforces_nesting_depth_limit() {
    let mut deep = String::new();
    for _ in 0..=(JSON_MAX_DEPTH + 1) {
        deep.push('[');
    }
    for _ in 0..=(JSON_MAX_DEPTH + 1) {
        deep.push(']');
    }
    assert!(json_parse(&deep).is_err());
}

#[test]
fn serializes_non_finite_number_as_null() {
    let mut map = BTreeMap::new();
    map.insert("bad".to_string(), JsonValue::Number(f64::NAN));
    let s = json_stringify(&JsonValue::Object(map));
    assert_eq!(s, r#"{"bad":null}"#);
}
