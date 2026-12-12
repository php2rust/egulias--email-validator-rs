//! Port of egulias/email-validator 4.0.5: validates email addresses and
//! Message-IDs against RFC 5321, RFC 5322 and RFC 6530.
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
