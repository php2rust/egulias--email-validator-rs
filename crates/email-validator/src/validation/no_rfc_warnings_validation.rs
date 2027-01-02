//! RFC validation that also refuses an address with warnings.
//!
//! Upstream: egulias/email-validator src/Validation/NoRFCWarningsValidation.php

use crate::email_lexer::EmailLexer;
use crate::php::Warnings;
use crate::result::{InvalidEmail, Reason};
use crate::validation::{EmailValidation, RfcValidation};

/// `NoRFCWarningsValidation`: the syntax of the RFCs, and a warning is an error
/// too.
#[derive(Debug, Default, Clone)]
pub struct NoRfcWarningsValidation {
    parent: RfcValidation,
    error: Option<InvalidEmail>,
}

impl NoRfcWarningsValidation {
    /// `new NoRFCWarningsValidation()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmailValidation for NoRfcWarningsValidation {
    fn is_valid(&mut self, email: &[u8], lexer: &mut EmailLexer) -> bool {
        if !self.parent.is_valid(email, lexer) {
            return false;
        }

        if self.get_warnings().is_empty() {
            return true;
        }

        self.error = Some(InvalidEmail::new(Reason::RfcWarnings, ""));

        false
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone().or_else(|| self.parent.get_error())
    }

    fn get_warnings(&self) -> Warnings {
        self.parent.get_warnings()
    }
}
