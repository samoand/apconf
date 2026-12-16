//! A preprocessor that renames keys and rewrites their values.

use crate::ConfigMap;
use serde_json::Value;

/// A preprocessor for every key `key_filter` accepts, at any
/// depth: the key becomes `key_transformer(key)` and its value
/// `value_transformer(value)`.  The new value is processed in its
/// turn.  With `keep_filt_keys` false, the original key is taken
/// out.
pub fn preprocessor<F, K, V>(
    key_filter: F,
    key_transformer: K,
    value_transformer: V,
    keep_filt_keys: bool,
) -> impl Fn(&mut ConfigMap)
where
    F: Fn(&str) -> bool,
    K: Fn(&str) -> String,
    V: Fn(&Value) -> Value,
{
    move |config: &mut ConfigMap| {
        let rules = Rules {
            key_filter: &key_filter,
            key_transformer: &key_transformer,
            value_transformer: &value_transformer,
            keep_filt_keys,
        };
        rules.object(config);
    }
}

struct Rules<'r> {
    key_filter: &'r dyn Fn(&str) -> bool,
    key_transformer: &'r dyn Fn(&str) -> String,
    value_transformer: &'r dyn Fn(&Value) -> Value,
    keep_filt_keys: bool,
}

impl Rules<'_> {
    fn value(&self, value: &mut Value) {
        match value {
            Value::Object(map) => self.object(map),
            Value::Array(items) => {
                for item in items {
                    self.value(item);
                }
            }
            _ => {}
        }
    }

    fn object(&self, map: &mut ConfigMap) {
        let mut made: Vec<(String, Value)> = Vec::new();
        let mut filtered: Vec<String> = Vec::new();
        for (key, value) in map.iter_mut() {
            if (self.key_filter)(key) {
                let mut new_value = (self.value_transformer)(value);
                self.value(&mut new_value);
                made.push(((self.key_transformer)(key), new_value));
                filtered.push(key.clone());
            } else {
                self.value(value);
            }
        }
        for (key, value) in made {
            map.insert(key, value);
        }
        if !self.keep_filt_keys {
            for key in &filtered {
                map.shift_remove(key);
            }
        }
    }
}
