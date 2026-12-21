//! Reads the YAML files of profile directories into one tree.

use crate::load::documents;
use crate::{ApconfError, ConfigMap};
use minijinja::Environment;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Every document in the `*.yaml` files under `dirs`, as
/// `kind -> name -> document`.  Each file is rendered as a Jinja2
/// template with `template_params` first.  A document with no
/// `kind` or no `metadata.name` is passed over, as is a file whose
/// name starts with a dot.
///
/// Documents that share a kind and a name are merged: objects key
/// by key, lists end to end.  Any other two values must be equal.
/// Files are read in the order of their paths.
pub fn process_yaml_dirs(
    dirs: &[PathBuf],
    template_params: &Value,
) -> Result<ConfigMap, ApconfError> {
    let env = Environment::new();
    let mut all = ConfigMap::new();
    for dir in dirs {
        let mut files = Vec::new();
        yaml_files(dir, &mut files)?;
        files.sort();
        for path in files {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| ApconfError::Io(path.clone(), e))?;
            let rendered = env
                .render_str(&text, template_params)
                .map_err(|e| {
                    ApconfError::Template(path.clone(), e.to_string())
                })?;
            let docs = documents(&rendered).map_err(|e| {
                ApconfError::Yaml(path.clone(), e.to_string())
            })?;
            for doc in docs {
                add_document(&mut all, doc)?;
            }
        }
    }
    Ok(all)
}

/// The `*.yaml` files under `dir`, at any depth.
fn yaml_files(
    dir: &Path,
    found: &mut Vec<PathBuf>,
) -> Result<(), ApconfError> {
    let io = |e| ApconfError::Io(dir.to_path_buf(), e);
    for entry in std::fs::read_dir(dir).map_err(io)? {
        let path = entry.map_err(io)?.path();
        if path.is_dir() {
            yaml_files(&path, found)?;
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str());
        let wanted = name.is_some_and(|n| {
            n.ends_with(".yaml") && !n.starts_with('.')
        });
        if wanted {
            found.push(path);
        }
    }
    Ok(())
}

fn add_document(
    all: &mut ConfigMap,
    doc: Value,
) -> Result<(), ApconfError> {
    let kind = doc.get("kind").and_then(Value::as_str);
    let name = doc
        .get("metadata")
        .and_then(|m| m.get("name"))
        .and_then(Value::as_str);
    let (Some(kind), Some(name)) = (kind, name) else {
        return Ok(());
    };
    let (kind, name) = (kind.to_string(), name.to_string());
    let of_kind = all
        .entry(kind)
        .or_insert_with(|| Value::Object(ConfigMap::new()));
    let Value::Object(of_kind) = of_kind else {
        return Ok(());
    };
    match of_kind.get_mut(&name) {
        Some(held) => merge(held, doc, &name),
        None => {
            of_kind.insert(name, doc);
            Ok(())
        }
    }
}

/// Merge `from` into `into`, the value at `key`.
fn merge(
    into: &mut Value,
    from: Value,
    key: &str,
) -> Result<(), ApconfError> {
    match (into, from) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, value) in b {
                match a.get_mut(&key) {
                    Some(held) => merge(held, value, &key)?,
                    None => {
                        a.insert(key, value);
                    }
                }
            }
            Ok(())
        }
        (Value::Array(a), Value::Array(b)) => {
            a.extend(b);
            Ok(())
        }
        (a, b) if *a == b => Ok(()),
        _ => Err(ApconfError::Conflict(key.to_string())),
    }
}
