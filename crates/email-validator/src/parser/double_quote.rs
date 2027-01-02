//! A quoted string in the local part.
//!
//! Upstream: egulias/email-validator src/Parser/DoubleQuote.php

use crate::email_lexer::{EmailLexer, types};
use crate::parser::{current_type_in, escaped, is_unfolded_crlf};
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `DoubleQuote`.
#[derive(Debug, Default)]
pub struct DoubleQuote {
    warnings: Warnings,
}

impl DoubleQuote {
    /// `new DoubleQuote($lexer)`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            warnings: Warnings::new(),
        }
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `parse()`.
    pub fn parse(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let valid_quoted_string = self.check_dquote(lexer);
        if valid_quoted_string.is_invalid() {
            return valid_quoted_string;
        }

        let special = [types::S_CR, types::S_HTAB, types::S_LF];
        let invalid = [types::C_NUL, types::S_HTAB, types::S_CR, types::S_LF];

        let mut set_specials_warning = true;

        lexer.move_next();

        while !lexer.current.is_a(&[types::S_DQUOTE]) && !lexer.current.is_a(&[types::S_EMPTY]) {
            if is_unfolded_crlf(lexer) {
                return EmailResult::invalid(Reason::CrlfX2, lexer.current.value.clone());
            }

            if current_type_in(lexer, &special) && set_specials_warning {
                self.warnings.add(Warning::CfwsWithFws);
                set_specials_warning = false;
            }
            if lexer.current.is_a(&[types::S_BACKSLASH]) && lexer.is_next_token(types::S_DQUOTE) {
                lexer.move_next();
            }

            lexer.move_next();

            if !escaped(lexer) && current_type_in(lexer, &invalid) {
                return EmailResult::invalid(
                    Reason::ExpectingAtext("Expecting ATEXT between DQUOTE".into()),
                    lexer.current.value.clone(),
                );
            }
        }

        let prev = lexer.get_previous().clone();

        if prev.is_a(&[types::S_BACKSLASH]) {
            let valid_quoted_string = self.check_dquote(lexer);
            if valid_quoted_string.is_invalid() {
                return valid_quoted_string;
            }
        }

        if !lexer.is_next_token(types::S_AT) && !prev.is_a(&[types::S_BACKSLASH]) {
            return EmailResult::invalid(
                Reason::ExpectingAtext("Expecting ATEXT between DQUOTE".into()),
                lexer.current.value.clone(),
            );
        }

        EmailResult::Valid
    }

    /// `checkDQUOTE()`.
    fn check_dquote(&mut self, lexer: &EmailLexer) -> EmailResult {
        let previous = lexer.get_previous();

        if lexer.is_next_token(types::GENERIC) && previous.is_a(&[types::GENERIC]) {
            let description = "https://tools.ietf.org/html/rfc5322#section-3.2.4 - quoted string should be a unit";
            return EmailResult::invalid(
                Reason::ExpectingAtext(description.into()),
                lexer.current.value.clone(),
            );
        }

        if !lexer.find(types::S_DQUOTE) {
            return EmailResult::invalid(Reason::UnclosedQuotedString, lexer.current.value.clone());
        }

        self.warnings.add(Warning::QuotedString(
            previous.value.clone(),
            lexer.current.value.clone(),
        ));

        EmailResult::Valid
    }
}
