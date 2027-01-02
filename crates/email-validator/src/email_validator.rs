//! The entry point: runs a validation over an address and keeps its
//! warnings and error.
//!
//! Upstream: egulias/email-validator src/EmailValidator.php

use crate::email_lexer::EmailLexer;
use crate::php::Warnings;
use crate::result::InvalidEmail;
use crate::validation::EmailValidation;

/// `EmailValidator`: checks an address with a validation and keeps the warnings
/// and the error.
#[derive(Debug, Default)]
pub struct EmailValidator {
    lexer: EmailLexer,
    warnings: Warnings,
    error: Option<InvalidEmail>,
}

impl EmailValidator {
    /// `new EmailValidator()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `isValid($email, $emailValidation)`: `email` is bytes, as a PHP string.
    /// The warnings and the error are those of the last call.
    pub fn is_valid(&mut self, email: &[u8], email_validation: &mut dyn EmailValidation) -> bool {
        let is_valid = email_validation.is_valid(email, &mut self.lexer);
        self.warnings = email_validation.get_warnings();
        self.error = email_validation.get_error();

        is_valid
    }

    /// `hasWarnings()`.
    #[must_use]
    pub const fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// `getWarnings()`: parts that are legal but unusual, such as a comment.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `getError()`: why the last address was not valid.
    #[must_use]
    pub const fn get_error(&self) -> Option<&InvalidEmail> {
        self.error.as_ref()
    }
}
