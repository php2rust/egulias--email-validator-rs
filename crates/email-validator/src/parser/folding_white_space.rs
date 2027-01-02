//! Folding white space between tokens.
//!
//! Upstream: egulias/email-validator src/Parser/FoldingWhiteSpace.php

use crate::email_lexer::{EmailLexer, types};
use crate::parser::{current_type_in, escaped};
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `FoldingWhiteSpace::FWS_TYPES`.
pub const FWS_TYPES: [i64; 5] = [
    types::S_SP,
    types::S_HTAB,
    types::S_CR,
    types::S_LF,
    types::CRLF,
];

/// `FoldingWhiteSpace`.
#[derive(Debug, Default)]
pub struct FoldingWhiteSpace {
    warnings: Warnings,
}

impl FoldingWhiteSpace {
    /// `new FoldingWhiteSpace($lexer)`.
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

    /// `isFWSType($type)`, for the type of the current token.
    #[must_use]
    pub fn is_fws_type(lexer: &EmailLexer) -> bool {
        current_type_in(lexer, &FWS_TYPES)
    }

    /// `parse($allowAtextAfterFWS)`.
    pub fn parse(&mut self, lexer: &EmailLexer, allow_atext_after_fws: bool) -> EmailResult {
        if !Self::is_fws(lexer) {
            return EmailResult::Valid;
        }

        let previous = lexer.get_previous().clone();

        let result_crlf = Self::check_crlf_in_fws(lexer);
        if result_crlf.is_invalid() {
            return result_crlf;
        }

        if lexer.current.is_a(&[types::S_CR]) {
            return EmailResult::invalid(Reason::CrNoLf, lexer.current.value.clone());
        }

        if lexer.is_next_token(types::GENERIC)
            && !previous.is_a(&[types::S_AT])
            && !allow_atext_after_fws
        {
            return EmailResult::invalid(Reason::AtextAfterCfws, lexer.current.value.clone());
        }

        if lexer.current.is_a(&[types::S_LF]) || lexer.current.is_a(&[types::C_NUL]) {
            return EmailResult::invalid(Reason::ExpectingCtext, lexer.current.value.clone());
        }

        if lexer.is_next_token(types::S_AT) || previous.is_a(&[types::S_AT]) {
            self.warnings.add(Warning::CfwsNearAt);
        } else {
            self.warnings.add(Warning::CfwsWithFws);
        }

        EmailResult::Valid
    }

    /// `checkCRLFInFWS()`.
    fn check_crlf_in_fws(lexer: &EmailLexer) -> EmailResult {
        if !lexer.current.is_a(&[types::CRLF]) {
            return EmailResult::Valid;
        }

        if !lexer.is_next_token_any(&[types::S_SP, types::S_HTAB]) {
            return EmailResult::invalid(Reason::CrlfX2, lexer.current.value.clone());
        }

        // upstream repeats the condition above here (CRLFAtTheEnd): it
        // cannot be true

        EmailResult::Valid
    }

    /// `isFWS()`.
    #[must_use]
    pub fn is_fws(lexer: &EmailLexer) -> bool {
        if escaped(lexer) {
            return false;
        }

        Self::is_fws_type(lexer)
    }
}
