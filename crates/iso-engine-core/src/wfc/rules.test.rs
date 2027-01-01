use super::*;

const IDS: [&str; 6] = [
    "tree",
    "tree_3",
    "house",
    "bush",
    "large_rock",
    "pier_x_reverse",
];
const CLUSTER_JSON: &str = r#"{ "schemaVersion": 2, "emptyWeight": 40.0,
    "weights": { "bush": 3.0 },
    "clusters": { "shrubs": { "members": ["bush"], "scale": 4.0, "threshold": 0.5,
                              "inside": 6.0, "outside": 0.05 } } }"#;
const NEEDED: [&str; 4] = ["house", "bush", "large_rock", "pier_x_reverse"];

fn wfc_json() -> &'static str {
    r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": {
            "house": 1.0,
            "bush": 1.0,
            "large_rock": 1.0,
            "pier_x_reverse": 1.0
        }
    }"#
}

#[test]
fn parses_valid_rules() {
    let parsed = WfcRules::parse(wfc_json(), &IDS, &NEEDED).expect("valid wfc content");
    assert_eq!(parsed.empty_weight, 380.0);
    assert_eq!(parsed.weight_of("house"), 1.0);
    assert_eq!(parsed.weight_of("bush"), 1.0);
    assert_eq!(
        parsed.weight_of("tree"),
        0.0,
        "what the rules do not list never grows"
    );
}

#[test]
fn rejects_an_unsupported_schema_version() {
    let json = wfc_json().replace("\"schemaVersion\": 2", "\"schemaVersion\": 3");
    let error = WfcRules::parse(&json, &IDS, &NEEDED).unwrap_err();
    assert_eq!(
        error,
        WfcError::UnsupportedSchema {
            found: 3,
            expected: WFC_SCHEMA_VERSION,
        }
    );
}

#[test]
fn rejects_malformed_json() {
    let error = WfcRules::parse("{ nope", &IDS, &NEEDED).unwrap_err();
    assert!(matches!(error, WfcError::Json(_)));
}

#[test]
fn rejects_a_non_positive_empty_weight() {
    for empty in [0.0, -1.0] {
        let json = format!(
            r#"{{ "schemaVersion": 2, "emptyWeight": {empty}, "weights": {{ "house": 1.0 }} }}"#
        );
        let error = WfcRules::parse(&json, &IDS, &[]).unwrap_err();
        assert_eq!(error, WfcError::InvalidEmptyWeight { found: empty });
    }
}

#[test]
fn rejects_a_negative_weight() {
    for weight in [-2.0, -0.5] {
        let json = format!(
            r#"{{ "schemaVersion": 2, "emptyWeight": 380.0, "weights": {{ "house": {weight} }} }}"#
        );
        let error = WfcRules::parse(&json, &IDS, &[]).unwrap_err();
        assert_eq!(
            error,
            WfcError::InvalidWeight {
                blueprint: "house".to_owned(),
            }
        );
    }
}

#[test]
fn accepts_a_zero_weight_to_keep_a_blueprint_out_of_the_solve() {
    let json = r#"{ "schemaVersion": 2, "emptyWeight": 380.0, "weights": { "house": 0.0 } }"#;
    let wfc = WfcRules::parse(json, &IDS, &[]).unwrap();
    assert_eq!(wfc.weight_of("house"), 0.0);
}

#[test]
fn rejects_a_blueprint_the_game_does_not_have() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "castle": 1.0 }
    }"#;
    let error = WfcRules::parse(json, &IDS, &[]).unwrap_err();
    assert_eq!(
        error,
        WfcError::UnknownBlueprint {
            blueprint: "castle".to_owned(),
        }
    );
}

#[test]
fn rejects_a_missing_weight_for_a_blueprint_that_needs_one() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "house": 1.0 }
    }"#;
    let error = WfcRules::parse(json, &IDS, &NEEDED).unwrap_err();
    assert_eq!(
        error,
        WfcError::MissingBlueprint {
            blueprint: "bush".to_owned(),
        }
    );
}

#[test]
fn rejects_a_max_per_chunk_key_that_matches_nothing() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "house": 1.0 },
        "maxPerChunk": { "castle": 1 }
    }"#;
    let error = WfcRules::parse(json, &IDS, &[]).unwrap_err();
    assert_eq!(
        error,
        WfcError::UnknownCapKey {
            key: "castle".to_owned(),
        }
    );
}

#[test]
fn rejects_a_max_per_chunk_below_one() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "house": 1.0 },
        "maxPerChunk": { "house": 0 }
    }"#;
    let error = WfcRules::parse(json, &IDS, &[]).unwrap_err();
    assert_eq!(
        error,
        WfcError::InvalidCap {
            key: "house".to_owned(),
            found: 0.0,
        }
    );
}

#[test]
fn rejects_a_family_with_an_unknown_member() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "house": 1.0 },
        "families": { "office": ["house", "bush", "spaceship"] }
    }"#;
    let error = WfcRules::parse(json, &IDS, &[]).unwrap_err();
    assert_eq!(
        error,
        WfcError::UnknownBlueprint {
            blueprint: "spaceship".to_owned(),
        }
    );
}

#[test]
fn rejects_a_blueprint_in_two_families() {
    let json = r#"{
        "schemaVersion": 2,
        "emptyWeight": 380.0,
        "weights": { "house": 1.0 },
        "families": { "a": ["house"], "b": ["house"] }
    }"#;
    let error = WfcRules::parse(json, &IDS, &[]).unwrap_err();
    assert_eq!(
        error,
        WfcError::BlueprintInTwoFamilies {
            blueprint: "house".to_owned(),
            first: "a".to_owned(),
            second: "b".to_owned(),
        }
    );
}

#[test]
fn a_cluster_rule_parses_and_rejects_bad_content() {
    let wfc = WfcRules::parse(CLUSTER_JSON, &IDS, &[]).expect("valid cluster rule");
    assert_eq!(wfc.clusters["shrubs"].members, vec!["bush".to_owned()]);
    for (patch, expected) in [
        (r#""members": ["nothing"]"#, "UnknownClusterMember"),
        (r#""members": []"#, "InvalidCluster"),
        (r#""scale": 0.0"#, "InvalidCluster"),
        (r#""threshold": 1.5"#, "InvalidCluster"),
    ] {
        let key = patch.split(':').next().expect("key");
        let start = CLUSTER_JSON.find(key).expect("key present");
        let end = CLUSTER_JSON[start..]
            .find(&[',', '}'][..])
            .map(|at| start + at)
            .expect("end");
        let (head, tail) = CLUSTER_JSON.split_at(start);
        let json = format!("{head}{patch}{}", &tail[end - start..]);
        let error = WfcRules::parse(&json, &IDS, &[]).expect_err("rejected");
        assert!(
            format!("{error:?}").contains(expected),
            "{patch}: {error:?}"
        );
    }
}

#[test]
fn every_wfc_error_names_what_it_found() {
    let s = |text: &str| text.to_owned();
    let cases = [
        (WfcError::Json(s("boom")), "boom"),
        (
            WfcError::UnsupportedSchema {
                found: 7,
                expected: 1,
            },
            "7",
        ),
        (WfcError::InvalidEmptyWeight { found: 0.5 }, "0.5"),
        (WfcError::InvalidWeight { blueprint: s("bp") }, "bp"),
        (WfcError::UnknownBlueprint { blueprint: s("bp") }, "bp"),
        (WfcError::MissingBlueprint { blueprint: s("bp") }, "bp"),
        (WfcError::UnknownCapKey { key: s("key") }, "key"),
        (
            WfcError::InvalidCap {
                key: s("key"),
                found: -1.0,
            },
            "key",
        ),
        (
            WfcError::UnknownClusterMember {
                key: s("key"),
                blueprint: s("bp"),
            },
            "bp",
        ),
        (WfcError::InvalidCluster { key: s("key") }, "key"),
        (WfcError::EmptyFamily { family: s("fam") }, "fam"),
        (
            WfcError::BlueprintInTwoFamilies {
                blueprint: s("bp"),
                first: s("one"),
                second: s("two"),
            },
            "two",
        ),
        (
            WfcError::FamilyCollidesWithBlueprint { family: s("fam") },
            "fam",
        ),
    ];
    for (error, needle) in cases {
        assert!(error.to_string().contains(needle), "{error:?}");
    }
}

#[test]
fn rejects_families_that_could_never_work() {
    let parse = |families: &str| {
        let json = format!(
            r#"{{ "schemaVersion": 2, "emptyWeight": 1.0, "weights": {{}}, "families": {families} }}"#
        );
        WfcRules::parse(&json, &IDS, &[]).unwrap_err()
    };
    let empty = |family: &str| WfcError::EmptyFamily {
        family: family.to_owned(),
    };
    assert_eq!(parse(r#"{ "": ["house"] }"#), empty(""));
    assert_eq!(parse(r#"{ "homes": [] }"#), empty("homes"));
    assert!(matches!(
        parse(r#"{ "house": ["bush"] }"#),
        WfcError::FamilyCollidesWithBlueprint { .. }
    ));
}

#[test]
fn a_clump_blends_over_its_edge() {
    let rule = ClusterRule {
        members: vec!["bush".to_owned()],
        scale: 4.0,
        threshold: 0.5,
        inside: 3.0,
        outside: 1.0,
    };
    assert_eq!((rule.factor(0.2, 0.1), rule.factor(0.9, 0.1)), (1.0, 3.0));
    assert!((rule.factor(0.5, 0.1) - 2.0).abs() < 1e-9);
    assert!(rule.factor(0.6, 1.0) < rule.factor(0.6, 0.1));
    assert_eq!(WfcConfig::default(), WfcConfig::DEFAULT);
}
