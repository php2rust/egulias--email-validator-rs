//! Port of `EmailParserTest`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/EmailParserTest.php

use php2rs_egulias_email_validator::EmailLexer;
use php2rs_egulias_email_validator::email_parser::EmailParser;

use crate::common::{bytes, provider};

#[test]
fn testGetParts() {
    for row in provider("EmailParserTest::emailPartsProvider") {
        let (email, local, domain) = (bytes(&row[0]), bytes(&row[1]), bytes(&row[2]));
        let mut lexer = EmailLexer::new();
        let mut parser = EmailParser::new(&mut lexer);
        parser.parse(&email).unwrap();
        assert_eq!(local, parser.get_local_part().as_bytes(), "{email:?}");
        assert_eq!(domain, parser.get_domain_part().as_bytes(), "{email:?}");
    }
}

#[test]
fn testMultipleEmailAddresses() {
    let mut lexer = EmailLexer::new();
    let mut parser = EmailParser::new(&mut lexer);
    parser
        .parse(b"some-local-part@some-random-but-large-domain-part.example.com")
        .unwrap();

    assert_eq!(b"some-local-part", parser.get_local_part().as_bytes());
    assert_eq!(
        b"some-random-but-large-domain-part.example.com",
        parser.get_domain_part().as_bytes()
    );

    parser
        .parse(b"another-local-part@another.example.com")
        .unwrap();

    assert_eq!(b"another-local-part", parser.get_local_part().as_bytes());
    assert_eq!(b"another.example.com", parser.get_domain_part().as_bytes());
}
