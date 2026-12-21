//! A configuration read from the repository's test profiles.

use apconf::{preprocessor, ApconfError, Config, ConfigBuilder};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn config_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test_config")
}

/// `a   b  c` as the path `a/b/c`.
fn path_from_desc(value: &Value) -> Value {
    let parts: Vec<&str> =
        value.as_str().unwrap_or("").split_whitespace().collect();
    Value::String(parts.join("/"))
}

fn builder() -> ConfigBuilder {
    Config::builder(config_root(), &["crawl", "logging-py"])
        .template_params(json!({"project_root": "/proj", "proc_id": 7}))
        .preprocessor(preprocessor(
            |key| key == "log_path_desc",
            |_| "filename".to_string(),
            path_from_desc,
            false,
        ))
}

fn workers(config: &Config) -> &Value {
    &config.config()["crawler_config"]["spec"]["num_workers"]
}

#[test]
fn the_files_are_read_and_preprocessed() {
    let config = builder().load().unwrap();
    assert_eq!(workers(&config), &json!(30));
    let handler = &config.config()["logging_config"]["spec"]
        ["handlers"]["file_handler"];
    assert_eq!(
        handler["filename"],
        json!("/proj/artifacts/test/log/myapp.7.log")
    );
    assert!(handler.get("log_path_desc").is_none());
}

#[test]
fn a_reload_restores_what_the_files_hold() {
    let mut config = builder().load().unwrap();
    let mut changed = config.config().clone();
    changed["crawler_config"]["spec"]["num_workers"] = json!(31);
    let outcome = config.apply(changed).unwrap();
    assert!(outcome.accepted && outcome.deploy_errors.is_empty());
    assert_eq!(workers(&config), &json!(31));
    config.reload().unwrap();
    assert_eq!(workers(&config), &json!(30));
}

#[test]
fn a_validator_keeps_the_old_configuration() {
    let mut config = builder()
        .validator(|new, _, _| {
            new["crawler_config"]["spec"]["num_workers"] == json!(30)
        })
        .load()
        .unwrap();
    let mut changed = config.config().clone();
    changed["crawler_config"]["spec"]["num_workers"] = json!(31);
    let outcome = config.apply(changed).unwrap();
    assert!(!outcome.accepted);
    assert_eq!(workers(&config), &json!(30));
}

#[test]
fn a_deployer_gets_the_difference() {
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let mut config = builder()
        .deployer(move |_, _, diff| {
            if diff.contains("crawler_config") {
                count.fetch_add(1, Ordering::SeqCst);
            }
            Ok(())
        })
        .load()
        .unwrap();
    // The first load adds every key.
    assert_eq!(seen.load(Ordering::SeqCst), 1);
    let same = config.config().clone();
    config.apply(same).unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), 1);
    let mut changed = config.config().clone();
    changed["crawler_config"]["spec"]["num_workers"] = json!(31);
    config.apply(changed).unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), 2);
}

#[test]
fn a_deployer_added_after_loading_runs_at_the_next_apply() {
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let mut config = builder().load().unwrap();
    config.add_deployer(move |new, _, _| {
        count.store(
            new["crawler_config"]["spec"]["num_workers"]
                .as_u64()
                .unwrap() as usize,
            Ordering::SeqCst,
        );
        Ok(())
    });
    assert_eq!(seen.load(Ordering::SeqCst), 0);
    let mut changed = config.config().clone();
    changed["crawler_config"]["spec"]["num_workers"] = json!(31);
    config.apply(changed).unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), 31);
}

#[test]
fn a_failing_deployer_is_collected_or_stops_the_apply() {
    let failing = || builder().deployer(|_, _, _| Err("no".into()));
    let config = failing().load().unwrap();
    assert_eq!(workers(&config), &json!(30));
    let stopped = failing().raise_on_deployer_error(true).load();
    assert!(matches!(stopped, Err(ApconfError::Deploy(_))));
}

#[test]
fn a_missing_directory_is_refused() {
    let made = Config::builder(config_root(), &["nowhere"]).load();
    assert!(matches!(made, Err(ApconfError::MissingDir(_))));
}

#[test]
fn a_renamed_key_is_taken_out_at_every_depth() {
    let mut config = json!({
        "a_desc": {"b_desc": 1, "c": 2},
        "d": [{"e_desc": 3}],
    });
    let rename = preprocessor(
        |key| key.ends_with("_desc"),
        |key| key.trim_end_matches("_desc").to_string(),
        |value| value.clone(),
        false,
    );
    rename(config.as_object_mut().unwrap());
    assert_eq!(config, json!({"a": {"b": 1, "c": 2}, "d": [{"e": 3}]}));
}
