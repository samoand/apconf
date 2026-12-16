//! YAML documents as JSON values, with plain scalars resolved as
//! PyYAML's safe loader resolves them (YAML 1.1): `yes` and `off`
//! are booleans, `017` is octal, and a float has a dot.

use crate::ConfigMap;
use serde_json::{Number, Value};
use std::collections::HashMap;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser, Tag};
use yaml_rust2::scanner::{Marker, ScanError, TScalarStyle};

/// The documents of `text`.  A mapping key that is not a string is
/// written as its JSON text.
pub(crate) fn documents(text: &str) -> Result<Vec<Value>, ScanError> {
    let mut loader = Loader::default();
    Parser::new_from_str(text).load(&mut loader, true)?;
    Ok(loader.docs)
}

/// A mapping or sequence being read.
enum Open {
    Seq(usize, Vec<Value>),
    /// The entries read, and the key whose value comes next; a key
    /// is marked when it is the merge key `<<`.
    Map(usize, Vec<(Key, Value)>, Option<Key>),
}

struct Key {
    text: String,
    merge: bool,
}

#[derive(Default)]
struct Loader {
    open: Vec<Open>,
    anchors: HashMap<usize, Value>,
    docs: Vec<Value>,
}

impl Loader {
    /// A finished value: into what is open, or a document.
    fn put(&mut self, value: Value, anchor: usize, merge: bool) {
        if anchor != 0 {
            self.anchors.insert(anchor, value.clone());
        }
        match self.open.last_mut() {
            Some(Open::Seq(_, items)) => items.push(value),
            Some(Open::Map(_, entries, key)) => match key.take() {
                Some(key) => entries.push((key, value)),
                None => {
                    let text = match value {
                        Value::String(s) => s,
                        other => other.to_string(),
                    };
                    *key = Some(Key { text, merge });
                }
            },
            None => self.docs.push(value),
        }
    }
}

impl MarkedEventReceiver for Loader {
    fn on_event(&mut self, event: Event, _mark: Marker) {
        match event {
            Event::Scalar(text, style, anchor, tag) => {
                let plain = style == TScalarStyle::Plain;
                let merge = plain && tag.is_none() && text == "<<";
                let value = match (plain, &tag) {
                    (true, None) => resolve(&text),
                    (_, Some(tag)) if !is_str(tag) => resolve(&text),
                    _ => Value::String(text),
                };
                self.put(value, anchor, merge);
            }
            Event::Alias(anchor) => {
                let value = self
                    .anchors
                    .get(&anchor)
                    .cloned()
                    .unwrap_or(Value::Null);
                self.put(value, 0, false);
            }
            Event::SequenceStart(anchor, _) => {
                self.open.push(Open::Seq(anchor, Vec::new()));
            }
            Event::MappingStart(anchor, _) => {
                self.open.push(Open::Map(anchor, Vec::new(), None));
            }
            Event::SequenceEnd => {
                if let Some(Open::Seq(anchor, items)) = self.open.pop()
                {
                    self.put(Value::Array(items), anchor, false);
                }
            }
            Event::MappingEnd => {
                if let Some(Open::Map(anchor, entries, _)) =
                    self.open.pop()
                {
                    self.put(mapping(entries), anchor, false);
                }
            }
            _ => {}
        }
    }
}

fn is_str(tag: &Tag) -> bool {
    tag.suffix == "str"
}

/// The mapping of `entries`.  What a merge key brings comes first
/// and gives way to the mapping's own keys.
fn mapping(entries: Vec<(Key, Value)>) -> Value {
    let mut map = ConfigMap::new();
    let (merged, own): (Vec<_>, Vec<_>) =
        entries.into_iter().partition(|(key, _)| key.merge);
    for (_, value) in merged {
        let sources = match value {
            Value::Array(items) => items,
            other => vec![other],
        };
        for source in sources {
            if let Value::Object(source) = source {
                for (key, value) in source {
                    map.entry(key).or_insert(value);
                }
            }
        }
    }
    for (key, value) in own {
        map.insert(key.text, value);
    }
    Value::Object(map)
}

/// A plain scalar as YAML 1.1 reads it.
fn resolve(text: &str) -> Value {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Value::Null,
        "yes" | "Yes" | "YES" | "true" | "True" | "TRUE" | "on"
        | "On" | "ON" => return Value::Bool(true),
        "no" | "No" | "NO" | "false" | "False" | "FALSE" | "off"
        | "Off" | "OFF" => return Value::Bool(false),
        _ => {}
    }
    if let Some(int) = integer(text) {
        return Value::Number(int.into());
    }
    if let Some(number) = float(text).and_then(Number::from_f64) {
        return Value::Number(number);
    }
    Value::String(text.to_string())
}

/// `text` without its sign, and whether the sign is a minus.
fn signed(text: &str) -> (bool, &str) {
    match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    }
}

fn all(text: &str, ok: impl Fn(u8) -> bool) -> bool {
    !text.is_empty() && text.bytes().all(ok)
}

/// An integer: binary, octal (a leading zero), decimal, hexadecimal
/// or base sixty (`1:30`), with `_` between digits.
fn integer(text: &str) -> Option<i64> {
    let (minus, body) = signed(text);
    let radix = |digits: &str, radix| {
        i64::from_str_radix(&digits.replace('_', ""), radix).ok()
    };
    let value = if let Some(bits) = body.strip_prefix("0b") {
        all(bits, |b| matches!(b, b'0' | b'1' | b'_'))
            .then(|| radix(bits, 2))?
    } else if let Some(hex) = body.strip_prefix("0x") {
        all(hex, |b| b.is_ascii_hexdigit() || b == b'_')
            .then(|| radix(hex, 16))?
    } else if body == "0" {
        Some(0)
    } else if body.starts_with('0') {
        all(body, |b| matches!(b, b'0'..=b'7' | b'_'))
            .then(|| radix(body, 8))?
    } else if body.contains(':') {
        sixty(body)
    } else {
        let digits = body.as_bytes().first()?.is_ascii_digit()
            && all(body, |b| b.is_ascii_digit() || b == b'_');
        digits.then(|| radix(body, 10))?
    }?;
    Some(if minus { -value } else { value })
}

/// `1:30:00` in base sixty: a first part that starts with 1-9, and
/// parts of one or two digits below sixty.
fn sixty(body: &str) -> Option<i64> {
    let mut parts = body.split(':');
    let first = parts.next()?;
    let starts = matches!(first.as_bytes().first()?, b'1'..=b'9');
    if !starts || !all(first, |b| b.is_ascii_digit() || b == b'_') {
        return None;
    }
    let mut value: i64 = first.replace('_', "").parse().ok()?;
    for part in parts {
        if part.is_empty() || part.len() > 2 {
            return None;
        }
        let digit: i64 = part.parse().ok()?;
        if !all(part, |b| b.is_ascii_digit()) || digit >= 60 {
            return None;
        }
        value = value.checked_mul(60)?.checked_add(digit)?;
    }
    Some(value)
}

/// A float: digits with a dot, and an exponent only with its sign.
fn float(text: &str) -> Option<f64> {
    let (_, body) = signed(text);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    if let Some(exponent) = exponent {
        let (_, digits) = signed(exponent);
        let sign = exponent.starts_with(['-', '+']);
        if !sign || !all(digits, |b| b.is_ascii_digit()) {
            return None;
        }
    }
    let (whole, part) = mantissa.split_once('.')?;
    let digits =
        |s: &str| s.bytes().all(|b| b.is_ascii_digit() || b == b'_');
    let shaped = match whole.as_bytes().first() {
        // `.5`: no sign, and a digit after the dot.
        None => {
            body.starts_with('.')
                && text.starts_with('.')
                && part
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_digit)
                && digits(part)
        }
        Some(first) => {
            first.is_ascii_digit() && digits(whole) && digits(part)
        }
    };
    if !shaped {
        return None;
    }
    text.replace('_', "").parse().ok()
}
