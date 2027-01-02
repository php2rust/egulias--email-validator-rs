# Differences from PHP

This is the complete list of the known differences between
`php2rs-egulias-email-validator` and `egulias/email-validator` 4.0.7. Each one has its
reason, and the test that fixes the behaviour of the port. "Types" in the last column
means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). 963 recorded addresses give the same results as PHP 8.4
(`tests/recorded_test.rs`). 12,000 more generated addresses gave the same results as PHP 8.3
in the review; they are not in the repository.
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `EmailLexer::find()` throws an `UnexpectedValueException` when the type is not ahead. | It returns `false`. | The package itself does not use the message. | `email_lexer_test.rs::testLexerSearchToken` |
| 2 | `new MultipleValidationWithAnd([])` throws `EmptyValidationList`, and `parse()` can throw. | They return `Err` with the same message. | Rust has no exceptions. | `multiple_validation_with_and_test.rs::testEmptyListIsNotAllowed` |
| 3 | Each reason, result and warning is a class. A program can add its own classes. | They are enums with one variant for each class. `Reason::Custom` holds the reason of a program. A program cannot add a warning. | Rust has no class hierarchy. | `multiple_errors_test.rs`, types |
| 4 | `new DNSCheckValidation()` always asks the DNS servers of the system. | `DnsCheckValidation::default()` does this only with the feature `dns`. Without it, the program gives a `DnsGetRecord` to `new()`. | The DNS client is a large dependency. | `dns_check_validation_test.rs` |
| 5 | `idn_to_ascii()` with `IDNA_DEFAULT` changes `ß` to `ss` and `ς` to `σ`, and removes the zero-width joiners, if PHP has ICU 75 or older. | `ß`, `ς` and the joiners stay (`xn--…`), as in PHP with ICU 76 or later. | The Rust crate `idna` has only this current rule of UTS #46. | None |
| 6 | `DNSCheckValidation` accepts a domain that breaks the Bidi or joiner rules of IDNA. | Such a domain is empty after the conversion, so the check fails. | The crate `idna` always checks these rules. | None |
| 7 | `SpoofCheckValidation` uses the `Spoofchecker` of ICU with the Unicode version of that ICU. | The check follows UTS #39 with the Unicode version of the crate `icu_properties`. | There is no Rust port of the ICU class. | `recorded_test.rs::spoof_check_validation_matches_php` |
