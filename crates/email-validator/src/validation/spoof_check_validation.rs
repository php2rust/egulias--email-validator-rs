//! Validation that the address is not written in a mix of scripts that
//! can fool a reader (`Spoofchecker::SINGLE_SCRIPT`).
//!
//! Upstream: egulias/email-validator src/Validation/Extra/SpoofCheckValidation.php

use crate::email_lexer::EmailLexer;
use crate::php::Warnings;
use crate::result::InvalidEmail;
use crate::spoof;
use crate::validation::EmailValidation;

/// `SpoofCheckValidation`: refuses an address that mixes scripts, such as Latin
/// and Cyrillic letters that look alike.
#[derive(Debug, Default, Clone)]
pub struct SpoofCheckValidation {
    error: Option<InvalidEmail>,
}

impl SpoofCheckValidation {
    /// `new SpoofCheckValidation()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmailValidation for SpoofCheckValidation {
    fn is_valid(&mut self, email: &[u8], _lexer: &mut EmailLexer) -> bool {
        if spoof::is_suspicious_single_script(email) {
            self.error = Some(InvalidEmail::Spoof);
        }

        self.error.is_none()
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone()
    }

    fn get_warnings(&self) -> Warnings {
        Warnings::new()
    }
}
