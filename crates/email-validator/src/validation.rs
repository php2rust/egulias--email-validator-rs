//! The validations an address can go through.
//!
//! Upstream: egulias/email-validator src/Validation/EmailValidation.php

pub mod dns_check_validation;
#[cfg(feature = "dns")]
pub mod dns_get_record_wrapper;
pub mod message_id_validation;
pub mod multiple_validation_with_and;
pub mod no_rfc_warnings_validation;
pub mod rfc_validation;
pub mod spoof_check_validation;

pub use dns_check_validation::{DnsCheckValidation, DnsGetRecord, DnsRecord, DnsRecords};
#[cfg(feature = "dns")]
pub use dns_get_record_wrapper::DnsGetRecordWrapper;
pub use message_id_validation::MessageIdValidation;
pub use multiple_validation_with_and::{EmptyValidationList, Mode, MultipleValidationWithAnd};
pub use no_rfc_warnings_validation::NoRfcWarningsValidation;
pub use rfc_validation::RfcValidation;
pub use spoof_check_validation::SpoofCheckValidation;

use crate::email_lexer::EmailLexer;
use crate::php::Warnings;
use crate::result::InvalidEmail;

/// `EmailValidation`: one way to check an address.
pub trait EmailValidation {
    /// `isValid($email, $emailLexer)`.
    fn is_valid(&mut self, email: &[u8], lexer: &mut EmailLexer) -> bool;

    /// `getError()`.
    fn get_error(&self) -> Option<InvalidEmail>;

    /// `getWarnings()`.
    fn get_warnings(&self) -> Warnings;
}
