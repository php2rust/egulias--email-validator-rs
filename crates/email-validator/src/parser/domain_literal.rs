//! A domain literal: `[` address `]`, with the IPv4 and IPv6 checks.
//!
//! Upstream: egulias/email-validator src/Parser/DomainLiteral.php

use std::sync::OnceLock;

use php2rs_compatibility_tools::regex::Pcre;

use crate::email_lexer::{EmailLexer, types};
use crate::parser::{current_type_in, is_unfolded_crlf, parse_fws};
use crate::php::{self, Warnings};
use crate::result::{EmailResult, Reason};
use crate::warning::Warning;

/// `DomainLiteral::IPV4_REGEX`.
pub const IPV4_REGEX: &[u8] = br"/\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/";

/// The pattern of `checkIPV6Tag()`'s `preg_grep()`.
pub const IPV6_GROUP_REGEX: &[u8] = b"/^[0-9A-Fa-f]{0,4}$/";

/// `DomainLiteral::OBSOLETE_WARNINGS`.
pub const OBSOLETE_WARNINGS: [i64; 4] = [
    types::INVALID,
    types::C_DEL,
    types::S_LF,
    types::S_BACKSLASH,
];

static IPV4: OnceLock<Option<Pcre>> = OnceLock::new();
static IPV6_GROUP: OnceLock<Option<Pcre>> = OnceLock::new();

/// `DomainLiteral`.
#[derive(Debug, Default)]
pub struct DomainLiteral {
    warnings: Warnings,
}

impl DomainLiteral {
    /// `new DomainLiteral($lexer)`.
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
        self.add_tag_warnings(lexer);

        let mut ipv6_tag = false;
        let mut address_literal = Vec::new();

        loop {
            if lexer.current.is_a(&[types::C_NUL]) {
                return EmailResult::invalid(Reason::ExpectingDtext, lexer.current.value.clone());
            }

            if is_unfolded_crlf(lexer) {
                return EmailResult::invalid(Reason::CrlfX2, lexer.current.value.clone());
            }

            self.add_obsolete_warnings(lexer);

            if lexer.is_next_token_any(&[types::S_OPENBRACKET, types::S_OPENBRACKET]) {
                return EmailResult::invalid(Reason::ExpectingDtext, lexer.current.value.clone());
            }

            if lexer.is_next_token_any(&[types::S_HTAB, types::S_SP, types::CRLF]) {
                self.warnings.add(Warning::CfwsWithFws);
                parse_fws(lexer, &mut self.warnings);
            }

            if lexer.is_next_token(types::S_CR) {
                return EmailResult::invalid(Reason::CrNoLf, lexer.current.value.clone());
            }

            if lexer.current.is_a(&[types::S_BACKSLASH]) {
                return EmailResult::invalid(
                    Reason::UnusualElements(lexer.current.value.clone()),
                    lexer.current.value.clone(),
                );
            }
            if lexer.current.is_a(&[types::S_IPV6TAG]) {
                ipv6_tag = true;
            }

            if lexer.current.is_a(&[types::S_CLOSEBRACKET]) {
                break;
            }

            address_literal.extend_from_slice(lexer.current.value.as_bytes());

            if !lexer.move_next() {
                break;
            }
        }

        // Encapsulate
        address_literal.retain(|byte| *byte != b'[');
        let is_address_literal_ipv4 = self.check_ipv4_tag(&address_literal);

        if !is_address_literal_ipv4 {
            return EmailResult::Valid;
        }

        let address_literal = Self::convert_ipv4_to_ipv6(&address_literal);

        if !ipv6_tag {
            self.warnings.add(Warning::DomainLiteral);
            return EmailResult::Valid;
        }

        self.warnings.add(Warning::AddressLiteral);

        self.check_ipv6_tag(lexer, &address_literal, 8);

        EmailResult::Valid
    }

    /// `checkIPV6Tag($addressLiteral, $maxGroups)`.
    pub fn check_ipv6_tag(
        &mut self,
        lexer: &EmailLexer,
        address_literal: &[u8],
        max_groups: usize,
    ) {
        let mut max_groups = max_groups;
        if lexer.get_previous().is_a(&[types::S_COLON]) {
            self.warnings.add(Warning::Ipv6ColonEnd);
        }

        let ipv6 = address_literal.get(5..).unwrap_or_default();
        // Daniel Marschall's new IPv6 testing strategy
        let matches_ip: Vec<&[u8]> = ipv6.split(|byte| *byte == b':').collect();
        let group_count = matches_ip.len();
        let colons = find(ipv6, b"::");

        let group_pattern = php::pattern(&IPV6_GROUP, IPV6_GROUP_REGEX);
        if matches_ip
            .iter()
            .any(|group| php::preg_match(group_pattern, group) != Some(true))
        {
            self.warnings.add(Warning::Ipv6BadChar);
        }

        let Some(colons) = colons else {
            // We need exactly the right number of groups
            if group_count != max_groups {
                self.warnings.add(Warning::Ipv6GroupCount);
            }
            return;
        };

        if Some(colons) != rfind(ipv6, b"::") {
            self.warnings.add(Warning::Ipv6DoubleColon);
            return;
        }

        if colons == 0 || Some(colons) == ipv6.len().checked_sub(2) {
            // RFC 4291 allows :: at the start or end of an address
            // with 7 other groups in addition
            max_groups += 1;
        }

        if group_count > max_groups {
            self.warnings.add(Warning::Ipv6MaxGroups);
        } else if group_count == max_groups {
            self.warnings.add(Warning::Ipv6Deprecated);
        }
    }

    /// `convertIPv4ToIPv6($addressLiteralIPv4)`.
    #[must_use]
    pub fn convert_ipv4_to_ipv6(address_literal_ipv4: &[u8]) -> Vec<u8> {
        // Extract IPv4 part from the end of the address-literal (if there is one)
        if let Some(matched) = ipv4_match(address_literal_ipv4) {
            let index = rfind(address_literal_ipv4, matched).unwrap_or(0);
            // There's a match but it is at the start
            if index > 0 {
                // Convert IPv4 part to IPv6 format for further testing
                let mut converted = address_literal_ipv4[..index].to_vec();
                converted.extend_from_slice(b"0:0");
                return converted;
            }
        }

        address_literal_ipv4.to_vec()
    }

    /// `checkIPV4Tag($addressLiteral)`.
    fn check_ipv4_tag(&mut self, address_literal: &[u8]) -> bool {
        // Extract IPv4 part from the end of the address-literal (if there is one)
        if let Some(matched) = ipv4_match(address_literal) {
            let index = rfind(address_literal, matched);
            // There's a match but it is at the start
            if index == Some(0) {
                self.warnings.add(Warning::AddressLiteral);
                return false;
            }
        }

        true
    }

    /// `addObsoleteWarnings()`.
    fn add_obsolete_warnings(&mut self, lexer: &EmailLexer) {
        if current_type_in(lexer, &OBSOLETE_WARNINGS) {
            self.warnings.add(Warning::ObsoleteDtext);
        }
    }

    /// `addTagWarnings()`.
    fn add_tag_warnings(&mut self, lexer: &EmailLexer) {
        if lexer.is_next_token(types::S_COLON) {
            self.warnings.add(Warning::Ipv6ColonStart);
        }
        if lexer.is_next_token(types::S_IPV6TAG) {
            let mut lexer = lexer.clone();
            lexer.move_next();
            if lexer.is_next_token(types::S_DOUBLECOLON) {
                self.warnings.add(Warning::Ipv6ColonStart);
            }
        }
    }
}

/// `preg_match(IPV4_REGEX, $subject, $matches)`: `$matches[0]`.
fn ipv4_match(subject: &[u8]) -> Option<&[u8]> {
    let pattern = php::pattern(&IPV4, IPV4_REGEX)?;
    let groups = pattern.captures_from(subject, 0).ok()??;
    let (start, end) = (*groups.first()?)?;
    subject.get(start..end)
}

/// `strpos($haystack, $needle)`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// `strrpos($haystack, $needle)`.
fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(haystack.len());
    }
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}
