//! Documents of one kind and name are merged.

use apconf::{process_yaml_dirs, ApconfError};
use serde_json::json;
use std::path::PathBuf;

/// A directory under the build's temporary files holding `files`.
fn profile(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

const A: &str = "kind: Config\nmetadata: {name: n}\nspec:\n  \
                 items: [1]\n  at: {{ place }}\n";
const B: &str = "kind: Config\nmetadata: {name: n}\nspec:\n  \
                 items: [2]\n  more: true\n---\nno: kind\n";

#[test]
fn objects_merge_and_lists_join() {
    let dir = profile(
        "merge",
        &[("a.yaml", A), ("sub/b.yaml", B), (".hidden.yaml", "x: [")],
    );
    let all =
        process_yaml_dirs(&[dir], &json!({"place": "here"})).unwrap();
    assert_eq!(
        all["Config"]["n"]["spec"],
        json!({"items": [1, 2], "at": "here", "more": true})
    );
}

#[test]
fn two_values_for_one_key_conflict() {
    let other =
        "kind: Config\nmetadata: {name: n}\nspec: {at: there}\n";
    let dir = profile("conflict", &[("a.yaml", A), ("b.yaml", other)]);
    let made = process_yaml_dirs(&[dir], &json!({"place": "here"}));
    assert!(
        matches!(made, Err(ApconfError::Conflict(key)) if key == "at")
    );
}

const SCALARS: &str = "kind: Config
metadata: {name: s}
base: &base {x: 1, y: 2}
spec:
  <<: *base
  y: 3
  flags: [yes, Off, 'yes', true]
  ints: [017, 0x1f, 0b101, 1_000, 1:30, -7]
  texts: [0o17, 1e3, 08, 1.2.3, \"5\", !!str 5]
  floats: [1.5, .5, 1_0.5e+2, -2.]
  none: [~, null]
  empty:
";

#[test]
fn plain_scalars_are_read_as_yaml_1_1() {
    let dir = profile("scalars", &[("s.yaml", SCALARS)]);
    let all = process_yaml_dirs(&[dir], &json!({})).unwrap();
    assert_eq!(
        all["Config"]["s"]["spec"],
        json!({
            "x": 1,
            "y": 3,
            "flags": [true, false, "yes", true],
            "ints": [15, 31, 5, 1000, 90, -7],
            "texts": ["0o17", "1e3", "08", "1.2.3", "5", "5"],
            "floats": [1.5, 0.5, 1050.0, -2.0],
            "none": [null, null],
            "empty": null,
        })
    );
}
