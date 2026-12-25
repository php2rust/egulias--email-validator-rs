//! The recorded PHP answers (`tests/data/email_validator.json`, from
//! `scripts/record.sh email_validator`) and the same JSON shape for the
//! port's values, so that a test compares them as PHPUnit's
//! `assertEquals()` compares objects: class and properties.
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::OnceLock;
use std::{fs, str};

use php2rs_egulias_email_validator::validation::EmailValidation;
use php2rs_egulias_email_validator::{EmailLexer, InvalidEmail, Reason, Warning, Warnings};
use serde_json::{Map, Value, json};

/// The recording.
pub fn data() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/email_validator.json"
        );
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    })
}

/// The rows of a data provider, named `Class::method` (with the test
/// class's path below `tests/EmailValidator/`).
pub fn provider(name: &str) -> &'static [Value] {
    data()["providers"][name]
        .as_array()
        .unwrap_or_else(|| panic!("no provider {name}"))
}

/// The outcomes of every recorded input, by input.
pub fn outcomes() -> &'static BTreeMap<Vec<u8>, Value> {
    static OUTCOMES: OnceLock<BTreeMap<Vec<u8>, Value>> = OnceLock::new();
    OUTCOMES.get_or_init(|| {
        data()["outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|outcome| (bytes(&outcome["input"]), outcome.clone()))
            .collect()
    })
}

/// A recorded string: a JSON string, `{"hex": ...}` for bytes that are
/// not UTF-8, or an integer (PHP turns it into a string for a `string`
/// parameter).
pub fn bytes(value: &Value) -> Vec<u8> {
    match value {
        Value::String(string) => string.as_bytes().to_vec(),
        Value::Number(number) => number.to_string().into_bytes(),
        Value::Object(object) => {
            let hex = object["hex"].as_str().unwrap();
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        }
        _ => panic!("not a string: {value}"),
    }
}

/// A string as the recorder writes it.
pub fn encode_bytes(bytes: &[u8]) -> Value {
    if let Ok(string) = str::from_utf8(bytes) {
        return Value::String(string.to_owned());
    }
    let mut hex = String::new();
    for byte in bytes {
        write!(hex, "{byte:02x}").unwrap();
    }
    json!({ "hex": hex })
}

/// An object as the recorder writes it.
fn object(class: &str, props: &Map<String, Value>) -> Value {
    json!({ "class": class, "props": props })
}

/// A PHP array of integer keys as the recorder writes it: a list when the
/// keys are 0, 1, 2..., else `{"map": [[key, value], ...]}`.
fn array(entries: Vec<(i64, Value)>) -> Value {
    let is_list = entries
        .iter()
        .enumerate()
        .all(|(i, (key, _))| i64::try_from(i).is_ok_and(|i| i == *key));
    if is_list {
        Value::Array(entries.into_iter().map(|(_, value)| value).collect())
    } else {
        json!({
            "map": entries
                .into_iter()
                .map(|(key, value)| json!([key, value]))
                .collect::<Vec<_>>()
        })
    }
}

/// A `Warning` object.
pub fn encode_warning(warning: &Warning) -> Value {
    let mut props = Map::new();
    props.insert("message".into(), encode_bytes(warning.message().as_bytes()));
    props.insert("rfcNumber".into(), json!(warning.rfc_number()));
    object(warning.class(), &props)
}

/// A warnings array.
pub fn encode_warnings(warnings: &Warnings) -> Value {
    array(
        warnings
            .iter()
            .map(|(key, warning)| (*key, encode_warning(warning)))
            .collect(),
    )
}

/// A `Reason` object.
pub fn encode_reason(reason: &Reason) -> Value {
    let mut props = Map::new();
    match reason {
        Reason::DomainHyphened(details) => {
            props.insert("detailedDescription".into(), json!(details));
        }
        Reason::ExpectingAtext(details) => {
            props.insert(
                "detailedDescription".into(),
                encode_bytes(details.as_bytes()),
            );
        }
        Reason::UnusualElements(element) => {
            props.insert("element".into(), encode_bytes(element.as_bytes()));
        }
        _ => {}
    }
    object(reason.class(), &props)
}

/// An `InvalidEmail` object, or `null`.
pub fn encode_error(error: Option<&InvalidEmail>) -> Value {
    let Some(error) = error else {
        return Value::Null;
    };
    let mut props = Map::new();
    match error {
        InvalidEmail::Invalid { reason, token } => {
            props.insert("reason".into(), encode_reason(reason));
            props.insert("token".into(), encode_bytes(token.as_bytes()));
        }
        InvalidEmail::MultipleErrors(errors) => {
            props.insert(
                "reasons".into(),
                array(
                    errors
                        .get_reasons()
                        .iter()
                        .map(|(code, reason)| (*code, encode_reason(reason)))
                        .collect(),
                ),
            );
        }
        InvalidEmail::Spoof => {
            props.insert("reason".into(), encode_reason(&Reason::SpoofEmail));
            props.insert("token".into(), json!(""));
        }
    }
    object(error.class(), &props)
}

/// `$validation->isValid($email, new EmailLexer())`, then what PHP's
/// recorder writes of the validation: valid, error, warnings.
pub fn run(validation: &mut dyn EmailValidation, input: &[u8]) -> Value {
    let valid = validation.is_valid(input, &mut EmailLexer::new());
    json!({
        "valid": valid,
        "error": encode_error(validation.get_error().as_ref()),
        "warnings": encode_warnings(&validation.get_warnings()),
    })
}
