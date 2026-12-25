//! The port against PHP's answers on every recorded input: the test
//! providers' strings and generated ones (`scripts/record.sh
//! email_validator`): the lexer's tokens, the parser's parts, warnings and
//! result, and the answers of the RFC, no-RFC-warnings, Message-ID and
//! spoof check validations.
//!
//! Upstream: none

use php2rs_doctrine_lexer::AbstractLexer;
use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::email_parser::EmailParser;
use php2rs_egulias_email_validator::php::idn_label_too_long;
use php2rs_egulias_email_validator::validation::{
    EmailValidation, MessageIdValidation, NoRfcWarningsValidation, RfcValidation,
    SpoofCheckValidation,
};
use serde_json::{Value, json};

use crate::common::{encode_bytes, encode_warnings, outcomes, run};

/// Each input's tokens, as PHP's `while ($lexer->lookahead !== null)
/// $lexer->moveNext()` sees them.
#[test]
fn lexer_tokens_match_php() {
    for (input, outcome) in outcomes() {
        let mut lexer = EmailLexer::new();
        lexer.set_input(input.as_slice()).unwrap();
        let mut tokens = Vec::new();
        while lexer.lookahead().is_some() {
            lexer.move_next();
            tokens.push(json!([
                encode_bytes(lexer.current.value.as_bytes()),
                lexer.current.type_,
                lexer.current.position,
            ]));
        }
        assert_eq!(
            outcome["tokens"],
            Value::Array(tokens),
            "tokens of {input:?}"
        );
        assert_eq!(
            outcome["invalid_tokens"],
            json!(lexer.has_invalid_tokens()),
            "invalid tokens of {input:?}"
        );
    }
}

/// Each input's parse: result, parts and warnings.
#[test]
fn email_parser_matches_php() {
    for (input, outcome) in outcomes() {
        let mut lexer = EmailLexer::new();
        let mut parser = EmailParser::new(&mut lexer);
        let result = parser.parse(input).unwrap();
        let actual = json!({
            "valid": result.is_valid(),
            "code": result.code(),
            "description": encode_bytes(result.description().as_bytes()),
            "local": encode_bytes(parser.get_local_part().as_bytes()),
            "domain": encode_bytes(parser.get_domain_part().as_bytes()),
            "warnings": encode_warnings(parser.get_warnings()),
        });
        assert_eq!(outcome["parser"], actual, "parse of {input:?}");
    }
}

#[test]
fn rfc_validation_matches_php() {
    for (input, outcome) in outcomes() {
        let actual = run(&mut RfcValidation::new(), input);
        assert_eq!(outcome["rfc"], actual, "RFCValidation of {input:?}");
    }
}

#[test]
fn no_rfc_warnings_validation_matches_php() {
    for (input, outcome) in outcomes() {
        let actual = run(&mut NoRfcWarningsValidation::new(), input);
        assert_eq!(
            outcome["no_rfc_warnings"], actual,
            "NoRFCWarningsValidation of {input:?}"
        );
    }
}

#[test]
fn message_id_validation_matches_php() {
    for (input, outcome) in outcomes() {
        let actual = run(&mut MessageIdValidation::new(), input);
        assert_eq!(
            outcome["message_id"], actual,
            "MessageIDValidation of {input:?}"
        );
    }
}

#[test]
fn spoof_check_validation_matches_php() {
    for (input, outcome) in outcomes() {
        let actual = run(&mut SpoofCheckValidation::new(), input);
        assert_eq!(
            outcome["spoof"], actual,
            "SpoofCheckValidation of {input:?}"
        );
    }
}

/// `reset()` puts the lexer back where a new one starts.
#[test]
fn reset_lexer_answers_like_a_new_one() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("a@b.c").unwrap();
    lexer.move_next();
    lexer.move_next();
    AbstractLexer::reset(&mut lexer);
    let mut validation = RfcValidation::new();
    assert!(validation.is_valid(b"example@example.com", &mut lexer));
}

/// `idn_to_ascii()`'s `IDNA_ERROR_LABEL_TOO_LONG` for generated labels
/// (`scripts/record.sh idn_labels`), many of them with other errors.
#[test]
fn long_idn_labels_match_php() {
    let data: Value = serde_json::from_str(include_str!("data/idn_labels.json")).unwrap();
    let labels = data["labels"].as_array().unwrap();
    assert!(labels.len() >= 1500);
    let differ: Vec<&Value> = labels
        .iter()
        .filter(|row| {
            let label = row[0].as_str().unwrap();
            row[1] != idn_label_too_long(label.as_bytes())
        })
        .collect();
    assert!(differ.is_empty(), "{} differ: {differ:?}", differ.len());
}
