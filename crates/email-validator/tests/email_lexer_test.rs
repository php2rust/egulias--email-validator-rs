//! Port of `EmailLexerTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/EmailLexerTest.php

use php2rs_doctrine_lexer::AbstractLexer;
use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::email_lexer::types;

use crate::common::{bytes, provider};

#[test]
fn testLexerExtendsLib() {
    fn is_abstract_lexer<L: AbstractLexer>(_: &L) -> &'static str {
        L::CLASS
    }
    let lexer = EmailLexer::new();
    assert_eq!(
        "Egulias\\EmailValidator\\EmailLexer",
        is_abstract_lexer(&lexer)
    );
}

#[test]
fn testLexerTokens() {
    for row in provider("EmailLexerTest::getTokens") {
        let (input, token) = (bytes(&row[0]), row[1].as_i64().unwrap());
        let mut lexer = EmailLexer::new();
        lexer.set_input(input.as_slice()).unwrap();
        lexer.move_next();
        lexer.move_next();
        assert_eq!(Some(token), lexer.current.type_, "{input:?}");
    }
}

#[test]
fn testLexerParsesMultipleSpaces() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("  ").unwrap();
    lexer.move_next();
    lexer.move_next();
    assert_eq!(Some(types::S_SP), lexer.current.type_);
    lexer.move_next();
    assert_eq!(Some(types::S_SP), lexer.current.type_);
}

#[test]
fn testLexerParsesInvalidUTF8() {
    let rows = provider("EmailLexerTest::invalidUTF8CharsProvider");
    assert_ne!(0, rows.len());
    for row in rows {
        let char = bytes(&row[0]);
        let mut lexer = EmailLexer::new();
        lexer.set_input(char.as_slice()).unwrap();
        lexer.move_next();
        lexer.move_next();
        assert_eq!(Some(types::INVALID), lexer.current.type_, "{char:?}");
    }
}

#[test]
fn testLexerForTab() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("foo\tbar").unwrap();
    lexer.move_next();
    lexer.skip_until(types::S_HTAB);
    lexer.move_next();
    assert_eq!(Some(types::S_HTAB), lexer.current.type_);
}

#[test]
fn testLexerForUTF8() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("áÇ@bar.com").unwrap();
    lexer.move_next();
    lexer.move_next();
    assert_eq!(Some(types::GENERIC), lexer.current.type_);
    lexer.move_next();
    assert_eq!(Some(types::GENERIC), lexer.current.type_);
}

#[test]
fn testLexerSearchToken() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("foo\tbar").unwrap();
    lexer.move_next();
    assert!(lexer.find(types::S_HTAB));
}

#[test]
fn testRecordIsOffAtStart() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("foo-bar").unwrap();
    lexer.move_next();
    assert_eq!(b"", lexer.get_accumulated_values().as_bytes());
}

#[test]
fn testRecord() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("foo-bar").unwrap();
    lexer.start_recording();
    lexer.move_next();
    lexer.move_next();
    assert_eq!(b"foo", lexer.get_accumulated_values().as_bytes());
}

#[test]
fn testRecordAndClear() {
    let mut lexer = EmailLexer::new();
    lexer.set_input("foo-bar").unwrap();
    lexer.start_recording();
    lexer.move_next();
    lexer.move_next();
    lexer.clear_recorded();
    assert_eq!(b"", lexer.get_accumulated_values().as_bytes());
}
