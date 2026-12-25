//! `$this->getMockBuilder(EmailValidation::class)->getMock()` with
//! `willReturn()` answers and call counts for `expects()`, and the test's
//! `Dummy` reasons.
//!
//! Upstream: egulias/email-validator tests/EmailValidator/Dummy/DummyReason.php tests/EmailValidator/Dummy/AnotherDummyReason.php

use std::cell::Cell;

use php2rs_egulias_email_validator::validation::EmailValidation;
use php2rs_egulias_email_validator::{EmailLexer, InvalidEmail, Reason, Warnings};

/// `new DummyReason()`.
pub fn dummy_reason() -> Reason {
    Reason::Custom {
        class: "DummyReason",
        code: 0,
        description: "Dummy Reason".into(),
    }
}

/// `new AnotherDummyReason()`.
pub fn another_dummy_reason() -> Reason {
    Reason::Custom {
        class: "AnotherDummyReason",
        code: 1,
        description: "Dummy Reason".into(),
    }
}

/// How many times each method was called.
#[derive(Debug, Default)]
pub struct Calls {
    pub is_valid: Cell<usize>,
    pub get_warnings: Cell<usize>,
    pub get_error: Cell<usize>,
}

impl Calls {
    pub const fn is_valid(&self) -> usize {
        self.is_valid.get()
    }

    pub const fn get_warnings(&self) -> usize {
        self.get_warnings.get()
    }

    pub const fn get_error(&self) -> usize {
        self.get_error.get()
    }
}

/// A mocked `EmailValidation`, counting its calls in `calls`.
#[derive(Debug)]
pub struct MockValidation<'a> {
    pub is_valid: bool,
    pub warnings: Warnings,
    pub error: Option<InvalidEmail>,
    pub calls: &'a Calls,
}

impl<'a> MockValidation<'a> {
    pub const fn new(
        calls: &'a Calls,
        is_valid: bool,
        warnings: Warnings,
        error: Option<InvalidEmail>,
    ) -> Self {
        Self {
            is_valid,
            warnings,
            error,
            calls,
        }
    }
}

impl EmailValidation for MockValidation<'_> {
    fn is_valid(&mut self, _email: &[u8], _lexer: &mut EmailLexer) -> bool {
        self.calls.is_valid.set(self.calls.is_valid.get() + 1);
        self.is_valid
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.calls.get_error.set(self.calls.get_error.get() + 1);
        self.error.clone()
    }

    fn get_warnings(&self) -> Warnings {
        self.calls
            .get_warnings
            .set(self.calls.get_warnings.get() + 1);
        self.warnings.clone()
    }
}
