//! A comment in parentheses, with the strategy of the part it is in.
//!
//! Upstream: egulias/email-validator src/Parser/Comment.php src/Parser/CommentStrategy/CommentStrategy.php src/Parser/CommentStrategy/LocalComment.php src/Parser/CommentStrategy/DomainComment.php

use std::mem;

use php2rs_compatibility_tools::value::PhpString;

use crate::email_lexer::{EmailLexer, types};
use crate::parser::is_unfolded_crlf;
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `CommentStrategy`: `LocalComment` or `DomainComment`.
#[derive(Debug)]
pub enum CommentStrategy {
    /// `LocalComment`, with its warnings.
    Local(Warnings),
    /// `DomainComment`, with `hasNonCommentOutsideParenthesis`: whether the
    /// loop saw a token outside the parentheses.
    Domain(bool),
}

impl CommentStrategy {
    /// `new LocalComment()`.
    #[must_use]
    pub const fn local() -> Self {
        Self::Local(Warnings::new())
    }

    /// `new DomainComment()`.
    #[must_use]
    pub const fn domain() -> Self {
        Self::Domain(false)
    }

    /// `exitCondition($lexer, $openedParenthesis)`: `true` to go on.
    #[must_use]
    pub fn exit_condition(&mut self, lexer: &EmailLexer, opened_parenthesis: i64) -> bool {
        match self {
            Self::Local(_) => !lexer.is_next_token(types::S_AT),
            Self::Domain(has_non_comment_outside_parenthesis) => {
                if opened_parenthesis == 0 && !lexer.current.is_a(&[types::S_CLOSEPARENTHESIS]) {
                    *has_non_comment_outside_parenthesis = true;
                }

                !(opened_parenthesis == 0
                    && lexer.is_next_token_any(&[types::S_DOT, types::S_OPENBRACKET]))
            }
        }
    }

    /// `endOfLoopValidations($lexer)`.
    pub fn end_of_loop_validations(&mut self, lexer: &EmailLexer) -> EmailResult {
        match self {
            Self::Local(warnings) => {
                if !lexer.is_next_token(types::S_AT) {
                    return EmailResult::invalid(
                        Reason::ExpectingAtext(
                            "ATEX is not expected after closing comments".into(),
                        ),
                        lexer.current.value.clone(),
                    );
                }
                warnings.add(Warning::CfwsNearAt);
            }
            Self::Domain(state) => {
                let has_non_comment_outside_parenthesis = mem::take(state);

                // test for end of string
                if !lexer.is_next_token_any(&[types::S_DOT, types::S_OPENBRACKET]) {
                    return EmailResult::invalid(
                        Reason::ExpectingAtext("DOT not found near CLOSEPARENTHESIS".into()),
                        lexer.current.value.clone(),
                    );
                }

                if lexer.is_next_token(types::S_OPENBRACKET) && has_non_comment_outside_parenthesis
                {
                    return EmailResult::invalid(
                        Reason::ExpectingAtext("OPENBRACKET not after AT".into()),
                        lexer.current.value.clone(),
                    );
                }
            }
        }
        EmailResult::Valid
    }

    /// `getWarnings()`.
    #[must_use]
    pub fn get_warnings(&self) -> Warnings {
        match self {
            Self::Local(warnings) => warnings.clone(),
            Self::Domain(_) => Warnings::new(),
        }
    }
}

/// `Comment`.
#[derive(Debug)]
#[expect(clippy::struct_field_names, reason = "upstream's property names")]
pub struct Comment {
    warnings: Warnings,
    opened_parenthesis: i64,
    comment_strategy: CommentStrategy,
}

impl Comment {
    /// `new Comment($lexer, $commentStrategy)`.
    #[must_use]
    pub const fn new(comment_strategy: CommentStrategy) -> Self {
        Self {
            warnings: Warnings::new(),
            opened_parenthesis: 0,
            comment_strategy,
        }
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `parse()`.
    pub fn parse(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        if lexer.current.is_a(&[types::S_OPENPARENTHESIS]) {
            self.opened_parenthesis += 1;
            if Self::no_closing_parenthesis(lexer) {
                return EmailResult::invalid(Reason::UnclosedComment, lexer.current.value.clone());
            }
        }

        if lexer.current.is_a(&[types::S_CLOSEPARENTHESIS]) {
            return EmailResult::invalid(Reason::UnOpenedComment, lexer.current.value.clone());
        }

        self.warnings.add(Warning::Comment);

        let mut more_tokens = true;
        while self
            .comment_strategy
            .exit_condition(lexer, self.opened_parenthesis)
            && more_tokens
        {
            if lexer.current.is_a(&[types::S_LF, types::S_CR]) || is_unfolded_crlf(lexer) {
                return EmailResult::invalid(Reason::CrlfX2, lexer.current.value.clone());
            }

            if lexer.is_next_token(types::S_OPENPARENTHESIS) {
                self.opened_parenthesis += 1;
            }
            self.warn_escaping(lexer);
            if lexer.is_next_token(types::S_CLOSEPARENTHESIS) {
                self.opened_parenthesis -= 1;
            }
            more_tokens = lexer.move_next();
        }

        if self.opened_parenthesis >= 1 {
            return EmailResult::invalid(Reason::UnclosedComment, lexer.current.value.clone());
        }
        if self.opened_parenthesis < 0 {
            return EmailResult::invalid(Reason::UnOpenedComment, lexer.current.value.clone());
        }

        let final_validations = self.comment_strategy.end_of_loop_validations(lexer);

        self.warnings = self.warnings.spread(&self.comment_strategy.get_warnings());

        final_validations
    }

    /// `warnEscaping()`.
    fn warn_escaping(&mut self, lexer: &EmailLexer) {
        // Backslash found
        if !lexer.current.is_a(&[types::S_BACKSLASH]) {
            return;
        }

        if !lexer.is_next_token_any(&[types::S_SP, types::S_HTAB, types::C_DEL]) {
            return;
        }

        self.warnings.add(Warning::QuotedPart(
            type_string(lexer.get_previous().type_),
            type_string(lexer.current.type_),
        ));
    }

    /// `noClosingParenthesis()`.
    fn no_closing_parenthesis(lexer: &EmailLexer) -> bool {
        !lexer.find(types::S_CLOSEPARENTHESIS)
    }
}

/// A token type in a string (`"$type"`; `null` is `''`).
fn type_string(type_: Option<i64>) -> PhpString {
    type_.map_or_else(
        || PhpString::from(""),
        |type_| PhpString::from(type_.to_string()),
    )
}
