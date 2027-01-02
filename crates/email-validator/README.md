<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-egulias-email-validator

An unofficial Rust port of
[egulias/email-validator](https://github.com/egulias/EmailValidator) 4.0.5:
validates email addresses and Message-IDs (RFC 5321, 5322 and 6530), with
optional DNS and look-alike checks.

[Documentation](https://docs.rs/php2rs-egulias-email-validator) ·
[Source](https://github.com/php2rust/egulias--email-validator-rs/tree/main/crates/email-validator) ·
[Original PHP package](https://github.com/egulias/EmailValidator)

```toml
[dependencies]
php2rs-egulias-email-validator = "0.1.0"
```

```rust
use php2rs_egulias_email_validator::validation::RfcValidation;
use php2rs_egulias_email_validator::{EmailValidator, Reason};

let mut validator = EmailValidator::new();
assert!(validator.is_valid(b"user@example.com", &mut RfcValidation::new()));

assert!(!validator.is_valid(b"user@", &mut RfcValidation::new()));
let error = validator.get_error().expect("an error");
assert_eq!(error.reason(), Reason::NoDomainPart);
```

Not affiliated with or endorsed by the EmailValidator project. MIT, as the
original: see LICENSE and LICENSE-UPSTREAM for the licenses and copyright
notices.

## Contract

What is ported and checked against PHP 8.4 with ICU 78.3 (the upstream
tests, and 963 inputs recorded with `scripts/record.sh email_validator`:
the strings of the test providers and generated ones, with the tokens,
the parser's parts and warnings, and the answer of each validation):

| Upstream | Rust | Notes |
| --- | --- | --- |
| `EmailLexer` | `email_lexer::EmailLexer` | doctrine/lexer's `AbstractLexer`. `find()` returns `false` where PHP throws. |
| `EmailParser`, `MessageIDParser` | `email_parser::EmailParser`, `message_id_parser::MessageIdParser` | `parse()` returns `Err` with the message where PHP throws. |
| `Parser\*` | `parser::*` | `IDLeftPart` and `IDRightPart` are `LocalPart::id_left()` and `DomainPart::id_right()`; the comment strategies are `CommentStrategy::{Local, Domain}`. |
| `EmailValidator` | `EmailValidator` | |
| `Validation\RFCValidation`, `NoRFCWarningsValidation`, `MessageIDValidation`, `MultipleValidationWithAnd` | `validation::*` | `EmailValidation` is a trait. `MultipleValidationWithAnd::new()` returns `Err(EmptyValidationList)` where PHP throws. |
| `Validation\Extra\SpoofCheckValidation` | `validation::SpoofCheckValidation` | `Spoofchecker::SINGLE_SCRIPT` from UTS #39 on `icu_properties` (`spoof` module). |
| `Validation\DNSCheckValidation`, `DNSRecords`, `DNSGetRecordWrapper` | `validation::{DnsCheckValidation, DnsRecords, DnsGetRecord, DnsGetRecordWrapper}` | `DnsCheckValidation::new()` takes the `DnsGetRecord` to ask. With the `dns` feature, `DnsGetRecordWrapper` asks the system's DNS servers (hickory-resolver) like `dns_get_record()`, and `DnsCheckValidation::default()` uses it. |
| `Result\*`, `Result\Reason\*` | `result::{EmailResult, InvalidEmail, MultipleErrors, Reason}` | One enum variant per class; `Reason::Custom` for an application's own reason. |
| `Warning\*` | `warning::Warning`, `php::Warnings` | One variant per class; `Warnings` keeps PHP's integer keys (`$w[CODE] = ...`, `[...$a, ...$b]`). |

PHP functions without a php-value equivalent are in the `php` module:
`mb_detect_encoding(..., 'auto', true)`, `mb_convert_encoding()` from
Windows-1252 (`encoding_rs`) and `idn_to_ascii()` (`idna`: UTS #46
nontransitional, with the Bidi and `ContextJ` checks ICU's `IDNA_DEFAULT`
leaves out).

The `DNSCheckValidationTest` tests that resolve real domains
(`testValidDNS`, `testInvalidDNS`, `testNoDNSError`,
`testDomainAcceptsNoMailError`) need the `dns` feature and a network, so
they are `#[ignore]`d: run them with
`cargo test --features dns -- --ignored`.

The known differences from PHP are in
[docs/differences.md](https://github.com/php2rust/egulias--email-validator-rs/blob/main/docs/differences.md).

Not applicable: the tests upstream marks skipped or incomplete, and
`IsEmailFunctionTests` (PHPUnit does not collect it, and its data file is
not in the package).
