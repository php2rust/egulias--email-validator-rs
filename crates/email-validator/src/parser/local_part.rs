//! The local part, before `@`; `IDLeftPart` is the same parser for the
//! left part of a Message-ID, where comments are not allowed.
//!
//! Upstream: egulias/email-validator src/Parser/LocalPart.php src/Parser/IDLeftPart.php

use php2rs_compatibility_tools::value::PhpString;

use crate::email_lexer::{EmailLexer, Token, types};
use crate::parser::comment::{Comment, CommentStrategy};
use crate::parser::current_type_in;
use crate::parser::double_quote::DoubleQuote;
use crate::parser::folding_white_space::FoldingWhiteSpace;
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};
use crate::warning::{LOCAL_PART_LENGTH, Warning};

/// `LocalPart::INVALID_TOKENS`.
pub const INVALID_TOKENS: [i64; 8] = [
    types::S_COMMA,
    types::S_CLOSEBRACKET,
    types::S_OPENBRACKET,
    types::S_GREATERTHAN,
    types::S_LOWERTHAN,
    types::S_COLON,
    types::S_SEMICOLON,
    types::INVALID,
];

/// `LocalPart`, or `IDLeftPart` when made with [`LocalPart::id_left`].
#[derive(Debug, Default)]
#[expect(clippy::struct_field_names, reason = "upstream's property names")]
pub struct LocalPart {
    warnings: Warnings,
    local_part: PhpString,
    id_left: bool,
}

impl LocalPart {
    /// `new LocalPart($lexer)`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `new IDLeftPart($lexer)`.
    #[must_use]
    pub fn id_left() -> Self {
        Self {
            id_left: true,
            ..Self::default()
        }
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `localPart()`.
    #[must_use]
    pub const fn local_part(&self) -> &PhpString {
        &self.local_part
    }

    /// `parse()`.
    pub fn parse(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        lexer.clear_recorded();
        lexer.start_recording();

        let mut last_non_fws = lexer.get_previous().clone();

        while !lexer.current.is_a(&[types::S_AT]) && !lexer.current.is_a(&[types::S_EMPTY]) {
            if Self::has_dot_at_start(lexer, &last_non_fws) {
                return EmailResult::invalid(Reason::DotAtStart, lexer.current.value.clone());
            }

            if lexer.current.is_a(&[types::S_DQUOTE]) {
                let dquote_parsing_result = self.parse_double_quote(lexer);

                // Invalid double quote parsing
                if dquote_parsing_result.is_invalid() {
                    return dquote_parsing_result;
                }
            }

            if lexer.current.is_a(&[types::S_OPENPARENTHESIS])
                || lexer.current.is_a(&[types::S_CLOSEPARENTHESIS])
            {
                let comments_result = self.parse_comments(lexer);

                // Invalid comment parsing
                if comments_result.is_invalid() {
                    return comments_result;
                }
            }

            if lexer.current.is_a(&[types::S_DOT])
                && (lexer.is_next_token(types::S_DOT) || last_non_fws.is_a(&[types::S_DOT]))
            {
                return EmailResult::invalid(Reason::ConsecutiveDot, lexer.current.value.clone());
            }

            if lexer.current.is_a(&[types::S_DOT]) && lexer.is_next_token(types::S_AT) {
                return EmailResult::invalid(Reason::DotAtEnd, lexer.current.value.clone());
            }

            let result_escaping = Self::validate_escaping(lexer);
            if result_escaping.is_invalid() {
                return result_escaping;
            }

            let result_token = Self::validate_tokens(lexer);
            if result_token.is_invalid() {
                return result_token;
            }

            let result_fws = self.parse_local_fws(lexer, &mut last_non_fws);
            if result_fws.is_invalid() {
                return result_fws;
            }

            lexer.move_next();
        }

        if lexer.current.is_a(&[types::S_AT]) && last_non_fws.is_a(&[types::S_DOT]) {
            return EmailResult::invalid(Reason::DotAtEnd, last_non_fws.value);
        }

        lexer.stop_recording();
        let accumulated = lexer.get_accumulated_values();
        let bytes = accumulated.as_bytes();
        let end = bytes
            .iter()
            .rposition(|byte| *byte != b'@')
            .map_or(0, |i| i + 1);
        self.local_part = PhpString::from(&bytes[..end]);
        if self.local_part.len() > LOCAL_PART_LENGTH {
            self.warnings.add(Warning::LocalTooLong);
        }

        EmailResult::Valid
    }

    /// `validateTokens($hasComments)`.
    fn validate_tokens(lexer: &EmailLexer) -> EmailResult {
        if current_type_in(lexer, &INVALID_TOKENS) {
            return EmailResult::invalid(
                Reason::ExpectingAtext("Invalid token found".into()),
                lexer.current.value.clone(),
            );
        }

        EmailResult::Valid
    }

    /// `parseLocalFWS($lastNonFWS)`.
    fn parse_local_fws(&mut self, lexer: &EmailLexer, last_non_fws: &mut Token) -> EmailResult {
        if !FoldingWhiteSpace::is_fws(lexer) {
            *last_non_fws = lexer.current.clone();
            return EmailResult::Valid;
        }

        let mut folding_ws = FoldingWhiteSpace::new();
        let allow_atext_after_fws = last_non_fws.is_a(&[types::S_EMPTY, types::S_DOT, types::S_AT]);
        let result_fws = folding_ws.parse(lexer, allow_atext_after_fws);
        if result_fws.is_valid() && !folding_ws.get_warnings().is_empty() {
            self.warnings = self.warnings.spread(folding_ws.get_warnings());
        }
        result_fws
    }

    /// `hasDotAtStart($lastNonFWS)`.
    fn has_dot_at_start(lexer: &EmailLexer, last_non_fws: &Token) -> bool {
        lexer.current.is_a(&[types::S_DOT]) && last_non_fws.is_a(&[types::S_EMPTY])
    }

    /// `parseDoubleQuote()`.
    fn parse_double_quote(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut dquote_parser = DoubleQuote::new();
        let parse_again = dquote_parser.parse(lexer);
        self.warnings = self.warnings.spread(dquote_parser.get_warnings());

        parse_again
    }

    /// `parseComments()` (`IDLeftPart` refuses comments).
    fn parse_comments(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        if self.id_left {
            return EmailResult::invalid(Reason::CommentsInIdRight, lexer.current.value.clone());
        }

        let mut comment_parser = Comment::new(CommentStrategy::local());
        let result = comment_parser.parse(lexer);
        self.warnings = self.warnings.spread(comment_parser.get_warnings());

        result
    }

    /// `validateEscaping()`.
    fn validate_escaping(lexer: &EmailLexer) -> EmailResult {
        // Backslash found
        if !lexer.current.is_a(&[types::S_BACKSLASH]) {
            return EmailResult::Valid;
        }

        if lexer.is_next_token(types::GENERIC) {
            return EmailResult::invalid(
                Reason::ExpectingAtext("Found ATOM after escaping".into()),
                lexer.current.value.clone(),
            );
        }

        EmailResult::Valid
    }
}
