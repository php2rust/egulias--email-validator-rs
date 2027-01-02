//! An unofficial Rust port of
//! [egulias/email-validator](https://github.com/egulias/EmailValidator) 4.0.5:
//! validates email addresses and Message-IDs (RFC 5321, 5322 and 6530), with
//! optional DNS and look-alike checks.
//!
//! ```
//! use php2rs_egulias_email_validator::validation::RfcValidation;
//! use php2rs_egulias_email_validator::{EmailValidator, Reason};
//!
//! let mut validator = EmailValidator::new();
//! assert!(validator.is_valid(b"user@example.com", &mut RfcValidation::new()));
//!
//! assert!(!validator.is_valid(b"user@", &mut RfcValidation::new()));
//! let error = validator.get_error().expect("an error");
//! assert_eq!(error.reason(), Reason::NoDomainPart);
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/egulias--email-validator-rs/blob/main/docs/differences.md
//!
//! [`EmailValidator`] runs an [`validation::EmailValidation`] over an
//! address: [`validation::RfcValidation`],
//! [`validation::NoRfcWarningsValidation`],
//! [`validation::MessageIdValidation`], [`validation::DnsCheckValidation`],
//! [`validation::SpoofCheckValidation`] or several of them with
//! [`validation::MultipleValidationWithAnd`].
//!
//! Upstream: none

// Links the std lock that once_cell (through hickory-proto) asks for.
#[cfg(feature = "dns")]
use critical_section as _;

pub mod email_lexer;
pub mod email_parser;
pub mod email_validator;
pub mod message_id_parser;
pub mod parser;
pub mod php;
pub mod result;
pub mod spoof;
pub mod validation;
pub mod warning;

pub use email_lexer::EmailLexer;
pub use email_validator::EmailValidator;
pub use php::Warnings;
pub use result::{EmailResult, InvalidEmail, MultipleErrors, Reason};
pub use warning::Warning;
