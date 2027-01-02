//! The parser of an address: local part `@` domain part.
//!
//! Upstream: egulias/email-validator src/EmailParser.php

use std::mem;

use php2rs_compatibility_tools::value::PhpString;

use crate::email_lexer::EmailLexer;
use crate::parser::domain_part::DomainPart;
use crate::parser::local_part::LocalPart;
use crate::parser::{self, ParserSteps};
use crate::php::Warnings;
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `EmailParser::EMAIL_MAX_LENGTH`: in bytes; a longer address gets a warning.
pub const EMAIL_MAX_LENGTH: usize = 254;

/// `EmailParser`: splits an address into its local part and its domain part.
#[derive(Debug)]
pub struct EmailParser<'a> {
    lexer: &'a mut EmailLexer,
    warnings: Warnings,
    domain_part: PhpString,
    local_part: PhpString,
}

impl<'a> EmailParser<'a> {
    /// `new EmailParser($lexer)`.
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
            EMAIL_MAX_LENGTH,
        );

        Ok(result)
    }

    /// `getWarnings()`.
    #[must_use]
    pub const fn get_warnings(&self) -> &Warnings {
        &self.warnings
    }

    /// `getDomainPart()`.
    #[must_use]
    pub const fn get_domain_part(&self) -> &PhpString {
        &self.domain_part
    }

    /// `getLocalPart()`.
    #[must_use]
    pub const fn get_local_part(&self) -> &PhpString {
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
        let mut local_part_parser = LocalPart::new();
        let local_part_result = local_part_parser.parse(lexer);
        self.local_part = local_part_parser.local_part().clone();
        self.warnings = local_part_parser.get_warnings().spread(&self.warnings);

        local_part_result
    }

    fn parse_right_from_at(&mut self, lexer: &mut EmailLexer) -> EmailResult {
        let mut domain_part_parser = DomainPart::new();
        let domain_part_result = domain_part_parser.parse(lexer);
        self.domain_part = domain_part_parser.domain_part().clone();
        self.warnings = domain_part_parser.get_warnings().spread(&self.warnings);

        domain_part_result
    }
}

/// `addLongEmailWarning($localPart, $parsedDomainPart)`.
pub(crate) fn add_long_email_warning(
    warnings: &mut Warnings,
    local_part: &PhpString,
    domain_part: &PhpString,
    max_length: usize,
) {
    if local_part.len() + 1 + domain_part.len() > max_length {
        warnings.add(Warning::EmailTooLong);
    }
}
