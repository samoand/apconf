//! The difference between two configurations.

use apconf::{config_diff, ConfigMap};
use serde_json::{json, Value};

fn map(value: Value) -> ConfigMap {
    value.as_object().unwrap().clone()
}

/// `(changed, added, removed)` between `new` and `old`.
fn diff(new: Value, old: Value) -> (Value, Value, Value) {
    let d = config_diff(&map(new), &map(old));
    (
        Value::Object(d.changed),
        Value::Object(d.added),
        Value::Object(d.removed),
    )
}

#[test]
fn nothing_differs() {
    let same = json!({"a": 1, "b": 2});
    assert_eq!(
        diff(same.clone(), same),
        (json!({}), json!({}), json!({}))
    );
}

#[test]
fn a_value_changed() {
    assert_eq!(
        diff(json!({"a": 1, "b": 2}), json!({"a": 1, "b": 3})),
        (json!({"b": 2}), json!({}), json!({}))
    );
}

#[test]
fn a_nested_value_changed() {
    assert_eq!(
        diff(
            json!({"a": 1, "b": {"c": 2, "d": 3}}),
            json!({"a": 1, "b": {"c": 2, "d": 4}})
        ),
        (json!({"b": {"d": 3}}), json!({}), json!({}))
    );
}

#[test]
fn a_key_added_and_a_key_removed() {
    assert_eq!(
        diff(json!({"a": 1, "c": 3}), json!({"a": 1, "b": 2})),
        (json!({}), json!({"c": 3}), json!({"b": 2}))
    );
}

#[test]
fn nested_changes_and_removals() {
    assert_eq!(
        diff(
            json!({"a": 1, "b": {"c": 2, "d": {"e": 3, "f": 4}}}),
            json!({"a": 1, "b": {"c": 2, "d": {"e": 3, "f": 5}, "g": 6}})
        ),
        (
            json!({"b": {"d": {"f": 4}}}),
            json!({}),
            json!({"b": {"g": 6}})
        )
    );
}

#[test]
fn contains_and_is_empty() {
    let d = config_diff(
        &map(json!({"a": 1, "b": 2, "n": 1})),
        &map(json!({"a": 1, "b": 3, "o": 1})),
    );
    assert!(d.contains("b") && d.contains("n") && d.contains("o"));
    assert!(!d.contains("a") && !d.contains("z"));
    assert!(!d.is_empty());
    let same = map(json!({"a": 1}));
    assert!(config_diff(&same, &same).is_empty());
}
