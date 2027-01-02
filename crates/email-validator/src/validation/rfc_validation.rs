//! RFC 5321/5322 validation: the address parses.
//!
//! Upstream: egulias/email-validator src/Validation/RFCValidation.php

use crate::email_lexer::EmailLexer;
use crate::email_parser::EmailParser;
use crate::php::Warnings;
use crate::result::{EmailResult, InvalidEmail, Reason};
use crate::validation::EmailValidation;

/// `RFCValidation`: the syntax of the RFCs. Unusual but legal addresses are
/// valid.
#[derive(Debug, Default, Clone)]
pub struct RfcValidation {
    warnings: Warnings,
    error: Option<InvalidEmail>,
}

impl RfcValidation {
    /// `new RFCValidation()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmailValidation for RfcValidation {
    fn is_valid(&mut self, email: &[u8], lexer: &mut EmailLexer) -> bool {
        let mut parser = EmailParser::new(lexer);
        match parser.parse(email) {
            Ok(result) => {
                self.warnings = parser.get_warnings().clone();
                if let EmailResult::Invalid(invalid) = result {
                    self.error = Some(invalid);
                    return false;
                }
            }
            Err(message) => {
                self.error = Some(InvalidEmail::new(Reason::ExceptionFound(message), ""));
                return false;
            }
        }

        true
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone()
    }

    fn get_warnings(&self) -> Warnings {
        self.warnings.clone()
    }
}
