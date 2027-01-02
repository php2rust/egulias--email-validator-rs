//! Port of `DNSCheckValidationTest`. The tests that resolve real domains
//! (`ietf.org`, `example.com`) need feature `dns` and a network with DNS:
//! they are `#[ignore]`d, run them with `cargo test --features dns --
//! --ignored`.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Validation/DNSCheckValidationTest.php

use php2rs_egulias_email_validator::validation::dns_check_validation::DNS_AAAA;
use php2rs_egulias_email_validator::validation::{
    DnsCheckValidation, DnsGetRecord, DnsRecord, DnsRecords, EmailValidation,
};
use php2rs_egulias_email_validator::{EmailLexer, InvalidEmail, Reason};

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

/// The wrapper of `testNullMxRecordNextToOtherMxRecords`: a mail server and
/// a null MX record, and no AAAA record.
struct NullMxNextToMx;

impl DnsGetRecord for NullMxNextToMx {
    fn get_records(&self, host: &str, type_: i64) -> DnsRecords {
        if type_ == DNS_AAAA {
            return DnsRecords::new(Vec::new(), false);
        }

        let record = |target: &str| {
            DnsRecord(vec![
                ("host".into(), host.into()),
                ("class".into(), "IN".into()),
                ("ttl".into(), "752".into()),
                ("type".into(), "MX".into()),
                ("pri".into(), "10".into()),
                ("target".into(), target.into()),
            ])
        };
        DnsRecords::new(vec![record("mail.example.net"), record("")], false)
    }
}

#[test]
fn testNullMxRecordNextToOtherMxRecords() {
    let mut validation = DnsCheckValidation::new(Box::new(NullMxNextToMx));

    assert!(validation.is_valid(b"example@example.net", &mut EmailLexer::new()));
    assert_eq!(None, validation.get_error());
}

#[cfg(feature = "dns")]
#[test]
#[ignore = "asks the system's DNS servers"]
fn testValidDNS() {
    for row in provider("Validation/DNSCheckValidationTest::validEmailsProvider") {
        let valid_email = bytes(&row[0]);
        let mut validation = DnsCheckValidation::default();
        assert!(
            validation.is_valid(&valid_email, &mut EmailLexer::new()),
            "{:?}: {:?}",
            String::from_utf8_lossy(&valid_email),
            validation.get_error()
        );
    }
}

#[cfg(feature = "dns")]
#[test]
#[ignore = "asks the system's DNS servers"]
fn testInvalidDNS() {
    let mut validation = DnsCheckValidation::default();
    assert!(!validation.is_valid(b"example@invalid.example.com", &mut EmailLexer::new()));
}

#[cfg(feature = "dns")]
#[test]
#[ignore = "asks the system's DNS servers"]
fn testDomainAcceptsNoMailError() {
    let mut validation = DnsCheckValidation::default();
    let expected_error = InvalidEmail::new(Reason::DomainAcceptsNoMail, "");
    let is_valid_result = validation.is_valid(b"nullmx@example.com", &mut EmailLexer::new());
    assert_eq!(Some(expected_error), validation.get_error());
    assert!(!is_valid_result);
}

#[cfg(feature = "dns")]
#[test]
#[ignore = "asks the system's DNS servers"]
fn testNoDNSError() {
    let mut validation = DnsCheckValidation::default();
    let expected_error = InvalidEmail::new(Reason::NoDnsRecord, "");
    validation.is_valid(b"example@invalid.example.com", &mut EmailLexer::new());
    assert_eq!(Some(expected_error), validation.get_error());
}
