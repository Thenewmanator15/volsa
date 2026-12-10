//! Numbers in a kept file too large to be read, such as `1e999`, or a whole number past what
//! 64 bits hold. JSON can hold them and its reader cannot, so one would make the whole file
//! unreadable. Read this way, each is marked, and the file's own reading leaves out the entry
//! that holds it and keeps the rest; anything else that does not read still makes the file one
//! that is not understood.

use std::borrow::Cow;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Read;

/// What a number too large to be read is read as: a string no file of Volsa's holds.
const MARK: &str = "\u{0}a number too large to be read";

/// Read a kept file as [`super::read`] does, with every number too large to be read marked,
/// and `prune` given what was read to leave out what holds a mark ([`holds_mark`]) before it is
/// read as a `T`.
pub(crate) fn read_marking_past_range<T: DeserializeOwned>(
    file: &Path,
    understood: impl FnOnce(&T) -> bool,
    prune: impl FnOnce(&mut Value),
) -> Read<T> {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Read::Missing,
        Err(_) => return Read::NotUnderstood,
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Read::NotUnderstood;
    };
    let Ok(mut value) = serde_json::from_str::<Value>(&marked(text)) else {
        return Read::NotUnderstood;
    };
    prune(&mut value);
    match serde_json::from_value::<T>(value) {
        Ok(held) if understood(&held) => Read::Held(held),
        _ => Read::NotUnderstood,
    }
}

/// Whether a number of JSON is too large to be read: one with a fraction or an exponent past
/// the largest 64-bit number, or a whole number past what 64 bits hold, signed or not.
fn too_large(number: &str) -> bool {
    let whole = !number.contains(['.', 'e', 'E']);
    if whole {
        return number.parse::<i64>().is_err() && number.parse::<u64>().is_err();
    }
    number.parse::<f64>().is_ok_and(f64::is_infinite)
}

/// Whether a value read is, or holds, a number too large to be read.
pub(crate) fn holds_mark(value: &Value) -> bool {
    match value {
        Value::String(text) => text == MARK,
        Value::Array(all) => all.iter().any(holds_mark),
        Value::Object(all) => all.values().any(holds_mark),
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}

/// `text`, JSON, with each number outside its strings that is too large to be read written as
/// the mark.
fn marked(text: &str) -> Cow<'_, str> {
    let (mut out, mut last) = (String::new(), 0);
    let (mut in_string, mut escaped) = (false, false);
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if in_string {
            (in_string, escaped) = (escaped || c != '"', !escaped && c == '\\');
            continue;
        }
        match c {
            '"' => in_string = true,
            '-' | '0'..='9' => {
                let mut end = at + 1;
                let in_number =
                    |(_, c): &&(usize, char)| matches!(c, '-' | '+' | '.' | 'e' | 'E' | '0'..='9');
                while let Some(&(next, _)) = chars.peek().filter(in_number) {
                    end = next + 1;
                    chars.next();
                }
                let number = text.get(at..end).unwrap_or_default();
                if too_large(number) {
                    out.push_str(text.get(last..at).unwrap_or_default());
                    out.push_str(&serde_json::to_string(MARK).unwrap_or_default());
                    last = end;
                }
            }
            _ => {}
        }
    }
    if last == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(text.get(last..).unwrap_or_default());
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numbers_too_large_outside_strings_are_marked() {
        let text = r#"{"a": 1e999, "b": [-1E+999, 2.5e3], "c": "1e999 \" 1e999", "d": 1e308}"#;
        let value: Value = serde_json::from_str(&marked(text)).expect("reads");
        assert!(holds_mark(&value["a"]) && holds_mark(&value["b"]));
        assert_eq!(value["b"][1], 2500.0);
        assert_eq!(value["c"], "1e999 \" 1e999");
        assert_eq!(value["d"], 1e308);
        assert!(matches!(marked("{\"a\": 1}"), Cow::Borrowed(_)));
        let whole =
            r#"{"a": 18446744073709551616, "b": -9223372036854775809, "c": 18446744073709551615}"#;
        let value: Value = serde_json::from_str(&marked(whole)).expect("reads");
        assert!(holds_mark(&value["a"]) && holds_mark(&value["b"]));
        assert_eq!(value["c"], u64::MAX);
    }
}
