//! The address parsers: `Parser`, the base of `EmailParser` and
//! `MessageIDParser`, and the part parsers they run.
//!
//! Upstream: egulias/email-validator src/Parser.php src/Parser/PartParser.php

pub mod comment;
pub mod domain_literal;
pub mod domain_part;
pub mod double_quote;
pub mod folding_white_space;
pub mod local_part;

use crate::email_lexer::{EmailLexer, types};
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};

/// What a subclass of `Parser` adds: its three steps.
pub(crate) trait ParserSteps {
    /// `preLeftParsing()`.
    fn pre_left_parsing(&mut self, lexer: &mut EmailLexer) -> EmailResult;
    /// `parseLeftFromAt()`.
    fn parse_left_from_at(&mut self, lexer: &mut EmailLexer) -> EmailResult;
    /// `parseRightFromAt()`.
    fn parse_right_from_at(&mut self, lexer: &mut EmailLexer) -> EmailResult;
}

/// `Parser::parse($str)`.
///
/// # Errors
///
/// The message of the exception PHP throws (only `setInput()` can fail).
pub(crate) fn parse(
    steps: &mut impl ParserSteps,
    lexer: &mut EmailLexer,
    input: &[u8],
) -> Result<EmailResult, String> {
    lexer.set_input(input).map_err(|error| error.to_string())?;

    if lexer.has_invalid_tokens() {
        return Ok(EmailResult::invalid(
            Reason::ExpectingAtext("Invalid tokens found".into()),
            lexer.current.value.clone(),
        ));
    }

    let pre_parsing_result = steps.pre_left_parsing(lexer);
    if pre_parsing_result.is_invalid() {
        return Ok(pre_parsing_result);
    }

    let local_part_result = steps.parse_left_from_at(lexer);
    if local_part_result.is_invalid() {
        return Ok(local_part_result);
    }

    let domain_part_result = steps.parse_right_from_at(lexer);
    if domain_part_result.is_invalid() {
        return Ok(domain_part_result);
    }

    Ok(EmailResult::Valid)
}

/// `Parser::hasAtToken()`: moves two tokens on and says whether the
/// current one is NOT `@` (upstream's name says the opposite).
pub(crate) fn has_at_token(lexer: &mut EmailLexer) -> bool {
    lexer.move_next();
    lexer.move_next();

    !lexer.current.is_a(&[types::S_AT])
}

/// `PartParser::parseFWS()`.
pub(crate) fn parse_fws(lexer: &EmailLexer, warnings: &mut Warnings) -> EmailResult {
    let mut folding_ws = folding_white_space::FoldingWhiteSpace::new();
    let result_fws = folding_ws.parse(lexer, false);
    // the spread renumbers the warnings, so upstream makes it only for new ones
    if result_fws.is_valid() && !folding_ws.get_warnings().is_empty() {
        *warnings = warnings.spread(folding_ws.get_warnings());
    }
    result_fws
}

/// Whether the current token is a CRLF with no space or tab after it, so
/// that it does not fold the line (`Comment`, `DoubleQuote` and
/// `DomainLiteral` have this condition).
pub(crate) fn is_unfolded_crlf(lexer: &EmailLexer) -> bool {
    lexer.current.is_a(&[types::CRLF]) && !lexer.is_next_token_any(&[types::S_SP, types::S_HTAB])
}

/// `PartParser::checkConsecutiveDots()`.
pub(crate) fn check_consecutive_dots(lexer: &EmailLexer) -> EmailResult {
    if lexer.current.is_a(&[types::S_DOT]) && lexer.is_next_token(types::S_DOT) {
        return EmailResult::invalid(Reason::ConsecutiveDot, lexer.current.value.clone());
    }

    EmailResult::Valid
}

/// `PartParser::escaped()`.
pub(crate) fn escaped(lexer: &EmailLexer) -> bool {
    lexer.get_previous().is_a(&[types::S_BACKSLASH]) && !lexer.current.is_a(&[types::GENERIC])
}

/// Whether the current token's type is one of `types` (`isset($a[$type])`
/// on a table keyed by types; a token without a type is in none).
pub(crate) fn current_type_in(lexer: &EmailLexer, types: &[i64]) -> bool {
    lexer
        .current
        .type_
        .is_some_and(|type_| types.contains(&type_))
}
