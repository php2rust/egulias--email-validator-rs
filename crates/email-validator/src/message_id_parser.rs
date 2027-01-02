//! The parser of a Message-ID: id-left `@` id-right.
//!
//! Upstream: egulias/email-validator src/MessageIDParser.php

use std::mem;

use php2rs_compatibility_tools::value::PhpString;

use crate::email_lexer::EmailLexer;
use crate::email_parser::add_long_email_warning;
use crate::parser::domain_part::DomainPart;
use crate::parser::local_part::LocalPart;
use crate::parser::{self, ParserSteps};
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};

/// `MessageIDParser::EMAILID_MAX_LENGTH`.
pub const EMAILID_MAX_LENGTH: usize = 254;

/// `MessageIDParser`: splits a Message-ID into its left part and its right
/// part.
#[derive(Debug)]
pub struct MessageIdParser<'a> {
    lexer: &'a mut EmailLexer,
    warnings: Warnings,
    domain_part: PhpString,
    local_part: PhpString,
}

impl<'a> MessageIdParser<'a> {
    /// `new MessageIDParser($lexer)`.
    pub fn new(lexer: &'a mut EmailLexer) -> Self {
        Self {
            lexer,
            warnings: Warnings::new(),
            domain_part: PhpString::from(""),
            local_part: PhpString::from(""),
        }
    }

    /// `parse($str)`.
    ///
    /// # Errors
    ///
    /// The message of the exception PHP would throw (see
    /// [`EmailLexer::set_input`]).
    pub fn parse(&mut self, input: &[u8]) -> Result<EmailResult, String> {
        let mut steps = Steps {
            warnings: Warnings::new(),
            domain_part: PhpString::from(""),
            local_part: PhpString::from(""),
        };
        mem::swap(&mut steps.warnings, &mut self.warnings);
        let result = parser::parse(&mut steps, self.lexer, input);
        self.warnings = steps.warnings;
        self.domain_part = steps.domain_part;
        self.local_part = steps.local_part;
        let result = result?;

        add_long_email_warning(
            &mut self.warnings,
            &self.local_part,
            &self.domain_part,
            EMAILID_MAX_LENGTH,
        );

        Ok(result)
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `getRightPart()`.
    #[must_use]
    pub const fn get_right_part(&self) -> &PhpString {
        &self.domain_part
    }

    /// `getLeftPart()`.
    #[must_use]
    pub const fn get_left_part(&self) -> &PhpString {
        &self.local_part
    }
}

struct Steps {
    warnings: Warnings,
    domain_part: PhpString,
    local_part: PhpString,
}

impl ParserSteps for Steps {
    fn pre_left_parsing(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        if !parser::has_at_token(lexer) {
            return EmailResult::invalid(Reason::NoLocalPart, lexer.current.value.clone());
        }

        EmailResult::Valid
    }

    fn parse_left_from_at(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut local_part_parser = LocalPart::id_left();
        let local_part_result = local_part_parser.parse(lexer);
        self.local_part = local_part_parser.local_part().clone();
        self.warnings = local_part_parser.get_warnings().spread(&self.warnings);

        local_part_result
    }

    fn parse_right_from_at(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut domain_part_parser = DomainPart::id_right();
        let domain_part_result = domain_part_parser.parse(lexer);
        self.domain_part = domain_part_parser.domain_part().clone();
        self.warnings = domain_part_parser.get_warnings().spread(&self.warnings);

        domain_part_result
    }
}
