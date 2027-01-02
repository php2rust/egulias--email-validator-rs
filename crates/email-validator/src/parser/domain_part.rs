//! The domain part, after `@`; `IDRightPart` is the same parser for the
//! right part of a Message-ID, with other invalid tokens.
//!
//! Upstream: egulias/email-validator src/Parser/DomainPart.php src/Parser/IDRightPart.php

use php2rs_compatibility_tools::value::PhpString;

use crate::email_lexer::{EmailLexer, Token, types};
use crate::parser::comment::{Comment, CommentStrategy};
use crate::parser::domain_literal::DomainLiteral;
use crate::parser::{check_consecutive_dots, current_type_in, parse_fws};
use crate::php::{self, Warnings};
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `DomainPart::DOMAIN_MAX_LENGTH`.
pub const DOMAIN_MAX_LENGTH: usize = 253;

/// `DomainPart::LABEL_MAX_LENGTH`.
pub const LABEL_MAX_LENGTH: usize = 63;

/// `DomainPart`, or `IDRightPart` when made with [`DomainPart::id_right`].
#[derive(Debug, Default)]
#[expect(clippy::struct_field_names, reason = "upstream's property names")]
pub struct DomainPart {
    warnings: Warnings,
    domain_part: PhpString,
    label: Vec<u8>,
    id_right: bool,
}

impl DomainPart {
    /// `new DomainPart($lexer)`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `new IDRightPart($lexer)`.
    #[must_use]
    pub fn id_right() -> Self {
        Self {
            id_right: true,
            ..Self::default()
        }
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `domainPart()`.
    #[must_use]
    pub const fn domain_part(&self) -> &PhpString {
        &self.domain_part
    }

    /// `parse()`.
    pub fn parse(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        lexer.clear_recorded();
        lexer.start_recording();

        lexer.move_next();

        let domain_checks = self.perform_domain_start_checks(lexer);
        if domain_checks.is_invalid() {
            return domain_checks;
        }

        if lexer.current.is_a(&[types::S_AT]) {
            return EmailResult::invalid(Reason::ConsecutiveAt, lexer.current.value.clone());
        }

        let result = self.do_parse_domain_part(lexer);
        if result.is_invalid() {
            return result;
        }

        let end = Self::check_end_of_domain(lexer);
        if end.is_invalid() {
            return end;
        }

        lexer.stop_recording();
        self.domain_part = lexer.get_accumulated_values();

        if self.domain_part.len() > DOMAIN_MAX_LENGTH {
            return EmailResult::invalid(Reason::DomainTooLong, lexer.current.value.clone());
        }

        EmailResult::Valid
    }

    /// `checkEndOfDomain()`.
    fn check_end_of_domain(lexer: &EmailLexer) -> EmailResult {
        let prev = lexer.get_previous();
        if prev.is_a(&[types::S_DOT]) {
            return EmailResult::invalid(Reason::DotAtEnd, lexer.current.value.clone());
        }
        if prev.is_a(&[types::S_HYPHEN]) {
            return EmailResult::invalid(
                Reason::DomainHyphened("Hypen found at the end of the domain".into()),
                prev.value.clone(),
            );
        }

        if lexer.current.is_a(&[types::S_SP]) {
            return EmailResult::invalid(Reason::CrlfAtTheEnd, prev.value.clone());
        }

        EmailResult::Valid
    }

    /// `performDomainStartChecks()`.
    fn perform_domain_start_checks(&mut self, lexer: &EmailLexer) -> EmailResult {
        let invalid_tokens = Self::check_invalid_tokens_after_at(lexer);
        if invalid_tokens.is_invalid() {
            return invalid_tokens;
        }

        let missing_domain = Self::check_empty_domain(lexer);
        if missing_domain.is_invalid() {
            return missing_domain;
        }

        if lexer.current.is_a(&[types::S_OPENPARENTHESIS]) {
            self.warnings.add(Warning::DeprecatedComment);
        }

        EmailResult::Valid
    }

    /// `checkEmptyDomain()`.
    fn check_empty_domain(lexer: &EmailLexer) -> EmailResult {
        let there_is_no_domain = lexer.current.is_a(&[types::S_EMPTY])
            || (lexer.current.is_a(&[types::S_SP]) && !lexer.is_next_token(types::GENERIC));

        if there_is_no_domain {
            return EmailResult::invalid(Reason::NoDomainPart, lexer.current.value.clone());
        }

        EmailResult::Valid
    }

    /// `checkInvalidTokensAfterAT()`.
    fn check_invalid_tokens_after_at(lexer: &EmailLexer) -> EmailResult {
        if lexer.current.is_a(&[types::S_DOT]) {
            return EmailResult::invalid(Reason::DotAtStart, lexer.current.value.clone());
        }
        if lexer.current.is_a(&[types::S_HYPHEN]) {
            return EmailResult::invalid(
                Reason::DomainHyphened("After AT".into()),
                lexer.current.value.clone(),
            );
        }

        EmailResult::Valid
    }

    /// `parseComments()`.
    fn parse_comments(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut comment_parser = Comment::new(CommentStrategy::domain());
        let result = comment_parser.parse(lexer);
        self.warnings = self.warnings.spread(comment_parser.get_warnings());

        result
    }

    /// `doParseDomainPart()`.
    fn do_parse_domain_part(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut tld_missing = true;
        let mut has_comments = false;
        let mut can_parse_domain_literal = true;
        let mut domain = Vec::<u8>::new();
        loop {
            let prev = lexer.get_previous().clone();

            let not_allowed_chars = Self::check_not_allowed_chars(&lexer.current);
            if not_allowed_chars.is_invalid() {
                return not_allowed_chars;
            }

            let is_comment_token = if lexer.current.is_a(&[types::S_OPENPARENTHESIS])
                || lexer.current.is_a(&[types::S_CLOSEPARENTHESIS])
            {
                has_comments = true;
                let comments_result = self.parse_comments(lexer);

                // Invalid comment parsing
                if comments_result.is_invalid() {
                    return comments_result;
                }

                lexer.current.is_a(&[types::S_CLOSEPARENTHESIS])
            } else {
                false
            };

            let dots_result = check_consecutive_dots(lexer);
            if dots_result.is_invalid() {
                return dots_result;
            }

            if lexer.current.is_a(&[types::S_OPENBRACKET]) {
                if !can_parse_domain_literal {
                    return EmailResult::invalid(
                        Reason::ExpectingAtext("OPENBRACKET not after AT".into()),
                        lexer.current.value.clone(),
                    );
                }

                let literal_result = self.parse_domain_literal(lexer);

                self.add_tld_warnings(tld_missing);
                if literal_result.is_invalid() {
                    return literal_result;
                }
                lexer.move_next();
                if !lexer.current.is_a(&[types::S_EMPTY]) {
                    return EmailResult::invalid(
                        Reason::ExpectingAtext("Unexpected data after domain literal".into()),
                        lexer.current.value.clone(),
                    );
                }
                return literal_result;
            }

            // upstream makes this check again after the white space, where the
            // result is the same: the token did not change
            if domain.len() + lexer.current.value.len() > DOMAIN_MAX_LENGTH {
                return EmailResult::invalid(Reason::DomainTooLong, lexer.current.value.clone());
            }

            if !is_comment_token {
                can_parse_domain_literal = false;
            }

            let label_check = self.check_label_length(lexer, false);
            if label_check.is_invalid() {
                return label_check;
            }

            let fws_result = parse_fws(lexer, &mut self.warnings);
            if fws_result.is_invalid() {
                return fws_result;
            }

            domain.extend_from_slice(lexer.current.value.as_bytes());

            if lexer.current.is_a(&[types::S_DOT]) && lexer.is_next_token(types::GENERIC) {
                tld_missing = false;
            }

            let exceptions_result = self.check_domain_part_exceptions(lexer, &prev, has_comments);
            if exceptions_result.is_invalid() {
                return exceptions_result;
            }
            lexer.move_next();

            if lexer.current.is_a(&[types::S_EMPTY]) {
                break;
            }
        }

        let label_check = self.check_label_length(lexer, true);
        if label_check.is_invalid() {
            return label_check;
        }
        self.add_tld_warnings(tld_missing);

        self.domain_part = PhpString::from(domain);

        EmailResult::Valid
    }

    /// `checkNotAllowedChars($token)`.
    fn check_not_allowed_chars(token: &Token) -> EmailResult {
        if token.is_a(&[types::S_BACKSLASH, types::S_SLASH]) {
            return EmailResult::invalid(Reason::CharNotAllowed, token.value.clone());
        }

        EmailResult::Valid
    }

    /// `parseDomainLiteral()`.
    fn parse_domain_literal(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        if !lexer.find(types::S_CLOSEBRACKET) {
            return EmailResult::invalid(
                Reason::ExpectingDomainLiteralClose,
                lexer.current.value.clone(),
            );
        }

        let mut domain_literal_parser = DomainLiteral::new();
        let result = domain_literal_parser.parse(lexer);
        self.warnings = self.warnings.spread(domain_literal_parser.get_warnings());

        result
    }

    /// `checkDomainPartExceptions($prev, $hasComments)`.
    fn check_domain_part_exceptions(
        &self,
        lexer: &EmailLexer,
        prev: &Token,
        has_comments: bool,
    ) -> EmailResult {
        if lexer.current.is_a(&[types::S_OPENBRACKET]) && prev.type_ != Some(types::S_AT) {
            return EmailResult::invalid(
                Reason::ExpectingAtext("OPENBRACKET not after AT".into()),
                lexer.current.value.clone(),
            );
        }

        if lexer.current.is_a(&[types::S_HYPHEN]) && lexer.is_next_token(types::S_DOT) {
            return EmailResult::invalid(
                Reason::DomainHyphened("Hypen found near DOT".into()),
                lexer.current.value.clone(),
            );
        }

        if lexer.current.is_a(&[types::S_BACKSLASH]) && lexer.is_next_token(types::GENERIC) {
            return EmailResult::invalid(
                Reason::ExpectingAtext("Escaping following \"ATOM\"".into()),
                lexer.current.value.clone(),
            );
        }

        self.validate_tokens(lexer, has_comments)
    }

    /// `validateTokens($hasComments)` (`IDRightPart` refuses other tokens).
    fn validate_tokens(&self, lexer: &EmailLexer, has_comments: bool) -> EmailResult {
        let invalid = if self.id_right {
            current_type_in(
                lexer,
                &[
                    types::S_DQUOTE,
                    types::S_SQUOTE,
                    types::S_BACKTICK,
                    types::S_SEMICOLON,
                    types::S_GREATERTHAN,
                    types::S_LOWERTHAN,
                ],
            )
        } else {
            let comment_tokens: &[i64] = if has_comments {
                &[types::S_OPENPARENTHESIS, types::S_CLOSEPARENTHESIS]
            } else {
                &[]
            };
            !current_type_in(lexer, &[types::GENERIC, types::S_HYPHEN, types::S_DOT])
                && !current_type_in(lexer, comment_tokens)
        };

        if invalid {
            let mut description = b"Invalid token in domain: ".to_vec();
            description.extend_from_slice(lexer.current.value.as_bytes());
            return EmailResult::invalid(
                Reason::ExpectingAtext(PhpString::from(description)),
                lexer.current.value.clone(),
            );
        }

        EmailResult::Valid
    }

    /// `checkLabelLength($isEndOfDomain)`.
    fn check_label_length(&mut self, lexer: &EmailLexer, is_end_of_domain: bool) -> EmailResult {
        if lexer.current.is_a(&[types::S_DOT]) || is_end_of_domain {
            if Self::is_label_too_long(&self.label) {
                return EmailResult::invalid(Reason::LabelTooLong, lexer.current.value.clone());
            }
            self.label.clear();
        }
        if !lexer.current.is_a(&[types::S_DOT]) {
            self.label.extend_from_slice(lexer.current.value.as_bytes());
        }

        EmailResult::Valid
    }

    /// `isLabelTooLong($label)`.
    fn is_label_too_long(label: &[u8]) -> bool {
        if label.len() > DOMAIN_MAX_LENGTH {
            return true;
        }

        if !label.is_ascii() {
            return php::idn_label_too_long(label);
        }

        label.len() > LABEL_MAX_LENGTH
    }

    /// `addTLDWarnings($isTLDMissing)`.
    fn add_tld_warnings(&mut self, is_tld_missing: bool) {
        if is_tld_missing {
            self.warnings.add(Warning::Tld);
        }
    }
}
