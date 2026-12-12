//! Port of `DNSCheckValidationTest`: the tests that do not ask a real DNS
//! server. Upstream's other tests resolve real domains (`ietf.org`,
//! `example.com`); the port has no resolver of its own.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/DNSCheckValidationTest.php

use email_validator::validation::{
    DnsCheckValidation, DnsGetRecord, DnsRecord, DnsRecords, EmailValidation,
};
use email_validator::{EmailLexer, InvalidEmail, Reason};

use crate::common::{bytes, encode_error, provider};

/// A `DNSGetRecordWrapper` subclass that always gives the same answer.
struct Wrapper(DnsRecords);

impl DnsGetRecord for Wrapper {
    fn get_records(&self, _host: &str, _type: i64) -> DnsRecords {
        self.0.clone()
    }
}

/// A wrapper that fails the test if the validation asks it anything.
struct NotAsked;

impl DnsGetRecord for NotAsked {
    fn get_records(&self, host: &str, _type: i64) -> DnsRecords {
        panic!("asked the records of {host}");
    }
}

#[test]
fn testLocalOrReservedDomainError() {
    for row in provider("Validation/DNSCheckValidationTest::localOrReservedEmailsProvider") {
        let local_or_reserved_emails = bytes(&row[0]);
        let mut validation = DnsCheckValidation::new(Box::new(NotAsked));
        let expected_error = InvalidEmail::new(
            Reason::LocalOrReservedDomain,
            local_or_reserved_emails.as_slice(),
        );
        validation.is_valid(&local_or_reserved_emails, &mut EmailLexer::new());
        assert_eq!(
            encode_error(Some(&expected_error)),
            encode_error(validation.get_error().as_ref())
        );
    }
}

#[test]
fn testUnableToGetDNSRecord() {
    // UnableToGetDNSRecord raises on network errors (e.g. timeout) that we
    // can't emulate in tests (for sure), but we can simulate with the
    // wrapper helper
    let wrapper = Wrapper(DnsRecords::new(Vec::new(), true));

    let mut validation = DnsCheckValidation::new(Box::new(wrapper));
    let expected_error = InvalidEmail::new(Reason::UnableToGetDnsRecord, "");
    validation.is_valid(b"example@invalid.example.com", &mut EmailLexer::new());
    assert_eq!(Some(expected_error), validation.get_error());
}

#[test]
fn testMissingTypeKey() {
    // upstream's records are `['host' => 'test']`: one record, the string
    // 'test', which has no 'type' key; here a record with only a host
    let record = DnsRecord(vec![("host".into(), "test".into())]);
    let wrapper = Wrapper(DnsRecords::new(vec![record], false));

    let mut validation = DnsCheckValidation::new(Box::new(wrapper));
    let expected_error = InvalidEmail::new(Reason::NoDnsRecord, "");
    validation.is_valid(b"example@invalid.example.com", &mut EmailLexer::new());
    assert_eq!(Some(expected_error), validation.get_error());
}
