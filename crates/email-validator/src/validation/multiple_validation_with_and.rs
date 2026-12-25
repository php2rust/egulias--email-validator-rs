//! Several validations that must all pass.
//!
//! Upstream: egulias/email-validator src/Validation/MultipleValidationWithAnd.php src/Validation/Exception/EmptyValidationList.php

use std::error::Error;
use std::fmt;

use crate::email_lexer::EmailLexer;
use crate::php::Warnings;
use crate::result::{InvalidEmail, MultipleErrors};
use crate::validation::EmailValidation;

/// `STOP_ON_ERROR` and `ALLOW_ALL_ERRORS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// `STOP_ON_ERROR` (0): stop at the first validation that fails.
    StopOnError,
    /// `ALLOW_ALL_ERRORS` (1): run every validation.
    #[default]
    AllowAllErrors,
}

/// `EmptyValidationList`, an `InvalidArgumentException`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyValidationList;

impl fmt::Display for EmptyValidationList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Empty validation list is not allowed")
    }
}

impl Error for EmptyValidationList {}

/// `MultipleValidationWithAnd`, over validations that may borrow for
/// `'a`.
pub struct MultipleValidationWithAnd<'a> {
    validations: Vec<Box<dyn EmailValidation + 'a>>,
    mode: Mode,
    warnings: Warnings,
    error: Option<MultipleErrors>,
}

impl fmt::Debug for MultipleValidationWithAnd<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MultipleValidationWithAnd")
            .field("validations", &self.validations.len())
            .field("mode", &self.mode)
            .field("warnings", &self.warnings)
            .field("error", &self.error)
            .finish()
    }
}

impl<'a> MultipleValidationWithAnd<'a> {
    /// `new MultipleValidationWithAnd($validations, $mode)`.
    ///
    /// # Errors
    ///
    /// `EmptyValidationList` for an empty list.
    pub fn new(
        validations: Vec<Box<dyn EmailValidation + 'a>>,
        mode: Mode,
    ) -> Result<Self, EmptyValidationList> {
        if validations.is_empty() {
            return Err(EmptyValidationList);
        }

        Ok(Self {
            validations,
            mode,
            warnings: Warnings::new(),
            error: None,
        })
    }

    /// `processError($validation)`: like PHP, asks the validation for its
    /// error twice (to test it, then for its reason).
    fn process_error(error: &mut Option<MultipleErrors>, validation: &dyn EmailValidation) {
        if validation.get_error().is_some()
            && let Some(validation_error) = validation.get_error()
        {
            error
                .get_or_insert_with(MultipleErrors::new)
                .add_reason(validation_error.reason());
        }
    }

    /// `shouldStop($result)`.
    fn should_stop(&self, result: bool) -> bool {
        !result && self.mode == Mode::StopOnError
    }
}

impl EmailValidation for MultipleValidationWithAnd<'_> {
    fn is_valid(&mut self, email: &[u8], lexer: &mut EmailLexer) -> bool {
        let mut result = true;
        for index in 0..self.validations.len() {
            let Some(validation) = self.validations.get_mut(index) else {
                break;
            };
            php2rs_doctrine_lexer::AbstractLexer::reset(lexer);
            let validation_result = validation.is_valid(email, lexer);
            result = result && validation_result;
            self.warnings = self.warnings.spread(&validation.get_warnings());
            if !validation_result {
                Self::process_error(&mut self.error, validation.as_ref());
            }

            if self.should_stop(result) {
                break;
            }
        }

        result
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone().map(InvalidEmail::MultipleErrors)
    }

    fn get_warnings(&self) -> Warnings {
        self.warnings.clone()
    }
}
