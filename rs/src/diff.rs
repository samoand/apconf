//! What changed between two configurations.

use crate::ConfigMap;
use serde_json::Value;

/// The keys that differ between a new and an old configuration.
/// Objects are compared key by key, so each map holds only the
/// part of a nested object that differs.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ConfigDiff {
    /// Keys in both whose values differ, with the new value.
    pub changed: ConfigMap,
    /// Keys only the new configuration has.
    pub added: ConfigMap,
    /// Keys only the old configuration has.
    pub removed: ConfigMap,
}

impl ConfigDiff {
    /// True when `key` changed, was added or was removed.
    pub fn contains(&self, key: &str) -> bool {
        self.changed.contains_key(key)
            || self.added.contains_key(key)
            || self.removed.contains_key(key)
    }

    /// True when nothing differs.
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty()
            && self.added.is_empty()
            && self.removed.is_empty()
    }
}

/// The difference between `new` and `old`.
pub fn config_diff(new: &ConfigMap, old: &ConfigMap) -> ConfigDiff {
    let mut diff = ConfigDiff::default();
    for (key, value) in new {
        match (value, old.get(key)) {
            (Value::Object(a), Some(Value::Object(b))) => {
                let nested = config_diff(a, b);
                let parts = [
                    (&mut diff.changed, nested.changed),
                    (&mut diff.added, nested.added),
                    (&mut diff.removed, nested.removed),
                ];
                for (into, part) in parts {
                    if !part.is_empty() {
                        into.insert(key.clone(), Value::Object(part));
                    }
                }
            }
            (_, Some(was)) if was == value => {}
            (_, Some(_)) => {
                diff.changed.insert(key.clone(), value.clone());
            }
            (_, None) => {
                diff.added.insert(key.clone(), value.clone());
            }
        }
    }
    for (key, value) in old {
        if !new.contains_key(key) {
            diff.removed.insert(key.clone(), value.clone());
        }
    }
    diff
}
