//! What makes a valid address unusual: one variant per class of
//! `Warning`.
//!
//! Upstream: egulias/email-validator src/Warning/Warning.php src/Warning/AddressLiteral.php src/Warning/CFWSNearAt.php src/Warning/CFWSWithFWS.php src/Warning/Comment.php src/Warning/DeprecatedComment.php src/Warning/DomainLiteral.php src/Warning/EmailTooLong.php src/Warning/IPV6BadChar.php src/Warning/IPV6ColonEnd.php src/Warning/IPV6ColonStart.php src/Warning/IPV6Deprecated.php src/Warning/IPV6DoubleColon.php src/Warning/IPV6GroupCount.php src/Warning/IPV6MaxGroups.php src/Warning/LocalTooLong.php src/Warning/NoDNSMXRecord.php src/Warning/ObsoleteDTEXT.php src/Warning/QuotedPart.php src/Warning/QuotedString.php src/Warning/TLD.php

use std::fmt;

use php2rs_compatibility_tools::value::PhpString;

/// `LocalTooLong::LOCAL_PART_LENGTH`.
pub const LOCAL_PART_LENGTH: usize = 64;

/// `Warning`: a variant per class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// `AddressLiteral`.
    AddressLiteral,
    /// `CFWSNearAt`.
    CfwsNearAt,
    /// `CFWSWithFWS`.
    CfwsWithFws,
    /// `Warning\Comment`.
    Comment,
    /// `DeprecatedComment`.
    DeprecatedComment,
    /// `Warning\DomainLiteral`.
    DomainLiteral,
    /// `EmailTooLong`.
    EmailTooLong,
    /// `IPV6BadChar`.
    Ipv6BadChar,
    /// `IPV6ColonEnd`.
    Ipv6ColonEnd,
    /// `IPV6ColonStart`.
    Ipv6ColonStart,
    /// `IPV6Deprecated`.
    Ipv6Deprecated,
    /// `IPV6DoubleColon`.
    Ipv6DoubleColon,
    /// `IPV6GroupCount`.
    Ipv6GroupCount,
    /// `IPV6MaxGroups`.
    Ipv6MaxGroups,
    /// `LocalTooLong`.
    LocalTooLong,
    /// `NoDNSMXRecord`.
    NoDnsMxRecord,
    /// `ObsoleteDTEXT`.
    ObsoleteDtext,
    /// `QuotedPart`: the token types around the quoted part.
    QuotedPart(PhpString, PhpString),
    /// `QuotedString`: the token values around the quoted string.
    QuotedString(PhpString, PhpString),
    /// `TLD`.
    Tld,
}

impl Warning {
    /// The class's `CODE` constant (`static::CODE`).
    #[must_use]
    pub const fn class_code(&self) -> i64 {
        match self {
            Self::AddressLiteral => 12,
            Self::CfwsNearAt => 49,
            Self::CfwsWithFws => 18,
            Self::Comment => 17,
            Self::DeprecatedComment => 37,
            Self::DomainLiteral => 70,
            Self::EmailTooLong => 66,
            Self::Ipv6BadChar => 74,
            Self::Ipv6ColonEnd => 77,
            Self::Ipv6ColonStart => 76,
            Self::Ipv6Deprecated => 13,
            Self::Ipv6DoubleColon => 73,
            Self::Ipv6GroupCount => 72,
            Self::Ipv6MaxGroups => 75,
            Self::LocalTooLong => 64,
            Self::NoDnsMxRecord => 6,
            Self::ObsoleteDtext => 71,
            Self::QuotedPart(..) => 36,
            Self::QuotedString(..) => 11,
            Self::Tld => 9,
        }
    }

    /// `code()`: upstream returns `self::CODE`, `Warning`'s own `0`, for
    /// every warning.
    #[must_use]
    #[expect(clippy::unused_self, reason = "upstream's instance method")]
    pub const fn code(&self) -> i64 {
        0
    }

    /// `message()`.
    #[must_use]
    pub fn message(&self) -> PhpString {
        let text = match self {
            Self::AddressLiteral => "Address literal in domain part",
            Self::CfwsNearAt => "Deprecated folding white space near @",
            Self::CfwsWithFws => "Folding whites space followed by folding white space",
            Self::Comment => "Comments found in this email",
            Self::DeprecatedComment => "Deprecated comments",
            Self::DomainLiteral => "Domain Literal",
            Self::EmailTooLong => "Email is too long, exceeds 254",
            Self::Ipv6BadChar => "Bad char in IPV6 domain literal",
            Self::Ipv6ColonEnd => ":: found at the end of the domain literal",
            Self::Ipv6ColonStart => ":: found at the start of the domain literal",
            Self::Ipv6Deprecated => "Deprecated form of IPV6",
            Self::Ipv6DoubleColon => "Double colon found after IPV6 tag",
            Self::Ipv6GroupCount => "Group count is not IPV6 valid",
            Self::Ipv6MaxGroups => "Reached the maximum number of IPV6 groups allowed",
            Self::LocalTooLong => "Local part is too long, exceeds 64 chars (octets)",
            Self::NoDnsMxRecord => "No MX DSN record was found for this email",
            Self::ObsoleteDtext => "Obsolete DTEXT in domain literal",
            Self::QuotedPart(prev, post) => {
                return between(b"Deprecated Quoted String found between ", prev, post);
            }
            Self::QuotedString(prev, post) => {
                return between(b"Quoted String found between ", prev, post);
            }
            Self::Tld => "RFC5321, TLD",
        };
        PhpString::from(text)
    }

    /// `RFCNumber()`.
    #[must_use]
    pub const fn rfc_number(&self) -> i64 {
        match self {
            Self::AddressLiteral
            | Self::Ipv6Deprecated
            | Self::Ipv6MaxGroups
            | Self::NoDnsMxRecord => 5321,
            Self::DomainLiteral
            | Self::Ipv6BadChar
            | Self::Ipv6ColonEnd
            | Self::Ipv6ColonStart
            | Self::Ipv6DoubleColon
            | Self::Ipv6GroupCount
            | Self::LocalTooLong
            | Self::ObsoleteDtext => 5322,
            _ => 0,
        }
    }

    /// The class's short name.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        match self {
            Self::AddressLiteral => "AddressLiteral",
            Self::CfwsNearAt => "CFWSNearAt",
            Self::CfwsWithFws => "CFWSWithFWS",
            Self::Comment => "Comment",
            Self::DeprecatedComment => "DeprecatedComment",
            Self::DomainLiteral => "DomainLiteral",
            Self::EmailTooLong => "EmailTooLong",
            Self::Ipv6BadChar => "IPV6BadChar",
            Self::Ipv6ColonEnd => "IPV6ColonEnd",
            Self::Ipv6ColonStart => "IPV6ColonStart",
            Self::Ipv6Deprecated => "IPV6Deprecated",
            Self::Ipv6DoubleColon => "IPV6DoubleColon",
            Self::Ipv6GroupCount => "IPV6GroupCount",
            Self::Ipv6MaxGroups => "IPV6MaxGroups",
            Self::LocalTooLong => "LocalTooLong",
            Self::NoDnsMxRecord => "NoDNSMXRecord",
            Self::ObsoleteDtext => "ObsoleteDTEXT",
            Self::QuotedPart(..) => "QuotedPart",
            Self::QuotedString(..) => "QuotedString",
            Self::Tld => "TLD",
        }
    }
}

fn between(prefix: &[u8], prev: &PhpString, post: &PhpString) -> PhpString {
    let mut message = prefix.to_vec();
    message.extend_from_slice(prev.as_bytes());
    message.extend_from_slice(b" and ");
    message.extend_from_slice(post.as_bytes());
    PhpString::from(message)
}

/// `__toString()`.
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} rfc: {}internal code: {}",
            String::from_utf8_lossy(self.message().as_bytes()),
            self.rfc_number(),
            self.class_code()
        )
    }
}
