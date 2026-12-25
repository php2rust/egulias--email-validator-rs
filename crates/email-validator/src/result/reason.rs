//! Why an address is invalid: one variant per class of `Result\Reason`.
//!
//! Upstream: egulias/email-validator src/Result/Reason/Reason.php src/Result/Reason/DetailedReason.php src/Result/Reason/AtextAfterCFWS.php src/Result/Reason/CRLFAtTheEnd.php src/Result/Reason/CRLFX2.php src/Result/Reason/CRNoLF.php src/Result/Reason/CharNotAllowed.php src/Result/Reason/CommaInDomain.php src/Result/Reason/CommentsInIDRight.php src/Result/Reason/ConsecutiveAt.php src/Result/Reason/ConsecutiveDot.php src/Result/Reason/DomainAcceptsNoMail.php src/Result/Reason/DomainHyphened.php src/Result/Reason/DomainTooLong.php src/Result/Reason/DotAtEnd.php src/Result/Reason/DotAtStart.php src/Result/Reason/EmptyReason.php src/Result/Reason/ExceptionFound.php src/Result/Reason/ExpectingATEXT.php src/Result/Reason/ExpectingCTEXT.php src/Result/Reason/ExpectingDTEXT.php src/Result/Reason/ExpectingDomainLiteralClose.php src/Result/Reason/LabelTooLong.php src/Result/Reason/LocalOrReservedDomain.php src/Result/Reason/NoDNSRecord.php src/Result/Reason/NoDomainPart.php src/Result/Reason/NoLocalPart.php src/Result/Reason/RFCWarnings.php src/Result/Reason/SpoofEmail.php src/Result/Reason/UnOpenedComment.php src/Result/Reason/UnableToGetDNSRecord.php src/Result/Reason/UnclosedComment.php src/Result/Reason/UnclosedQuotedString.php src/Result/Reason/UnusualElements.php

use php2rs_compatibility_tools::value::PhpString;

/// `Reason`: a variant per class. The `DetailedReason` subclasses
/// (`DomainHyphened`, `ExpectingATEXT`) keep their details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// `AtextAfterCFWS`.
    AtextAfterCfws,
    /// `CRLFAtTheEnd`.
    CrlfAtTheEnd,
    /// `CRLFX2`.
    CrlfX2,
    /// `CRNoLF`.
    CrNoLf,
    /// `CharNotAllowed`.
    CharNotAllowed,
    /// `CommaInDomain`.
    CommaInDomain,
    /// `CommentsInIDRight`.
    CommentsInIdRight,
    /// `ConsecutiveAt`.
    ConsecutiveAt,
    /// `ConsecutiveDot`.
    ConsecutiveDot,
    /// `DomainAcceptsNoMail`.
    DomainAcceptsNoMail,
    /// `DomainHyphened` with its details (its description leaves them out).
    DomainHyphened(String),
    /// `DomainTooLong`.
    DomainTooLong,
    /// `DotAtEnd`.
    DotAtEnd,
    /// `DotAtStart`.
    DotAtStart,
    /// `EmptyReason`.
    Empty,
    /// `ExceptionFound`: the exception's message.
    ExceptionFound(String),
    /// `ExpectingATEXT` with its details.
    ExpectingAtext(PhpString),
    /// `ExpectingCTEXT`.
    ExpectingCtext,
    /// `ExpectingDTEXT`.
    ExpectingDtext,
    /// `ExpectingDomainLiteralClose`.
    ExpectingDomainLiteralClose,
    /// `LabelTooLong`.
    LabelTooLong,
    /// `LocalOrReservedDomain`.
    LocalOrReservedDomain,
    /// `NoDNSRecord`.
    NoDnsRecord,
    /// `NoDomainPart`.
    NoDomainPart,
    /// `NoLocalPart`.
    NoLocalPart,
    /// `RFCWarnings`.
    RfcWarnings,
    /// `Result\Reason\SpoofEmail`.
    SpoofEmail,
    /// `UnOpenedComment`.
    UnOpenedComment,
    /// `UnableToGetDNSRecord` (a `NoDNSRecord`).
    UnableToGetDnsRecord,
    /// `UnclosedComment`.
    UnclosedComment,
    /// `UnclosedQuotedString`.
    UnclosedQuotedString,
    /// `UnusualElements` with the element found.
    UnusualElements(PhpString),
    /// A `Reason` class of the application: its short class name, code
    /// and description.
    Custom {
        /// The class's short name.
        class: &'static str,
        /// `code()`.
        code: i64,
        /// `description()`.
        description: String,
    },
}

impl Reason {
    /// `code()`.
    #[must_use]
    pub const fn code(&self) -> i64 {
        match self {
            Self::AtextAfterCfws => 133,
            Self::CrlfAtTheEnd => 149,
            Self::CrlfX2 => 148,
            Self::CrNoLf => 150,
            Self::CharNotAllowed => 1,
            Self::CommaInDomain => 200,
            Self::CommentsInIdRight => 400,
            Self::ConsecutiveAt => 128,
            Self::ConsecutiveDot => 132,
            Self::DomainAcceptsNoMail => 154,
            Self::DomainHyphened(_) => 144,
            Self::DomainTooLong => 244,
            Self::DotAtEnd => 142,
            Self::DotAtStart => 141,
            Self::Empty => 0,
            Self::ExceptionFound(_) => 999,
            Self::ExpectingAtext(_) | Self::ExpectingDomainLiteralClose => 137,
            Self::ExpectingCtext => 139,
            Self::ExpectingDtext => 129,
            Self::LabelTooLong => 245,
            Self::LocalOrReservedDomain => 153,
            Self::NoDnsRecord => 5,
            Self::NoDomainPart => 131,
            Self::NoLocalPart => 130,
            Self::RfcWarnings => 997,
            Self::SpoofEmail => 298,
            Self::UnOpenedComment => 152,
            Self::UnableToGetDnsRecord => 3,
            Self::UnclosedComment => 146,
            Self::UnclosedQuotedString => 145,
            Self::UnusualElements(_) => 201,
            Self::Custom { code, .. } => *code,
        }
    }

    /// `description()`.
    #[must_use]
    pub fn description(&self) -> PhpString {
        let text = match self {
            Self::AtextAfterCfws => "ATEXT found after CFWS",
            Self::CrlfAtTheEnd => "CRLF at the end",
            Self::CrlfX2 => "CR  LF tokens found twice",
            Self::CrNoLf => "Missing LF after CR",
            Self::CharNotAllowed => "Character not allowed",
            Self::CommaInDomain => "Comma ',' is not allowed in domain part",
            Self::CommentsInIdRight => "Comments are not allowed in IDRight for message-id",
            Self::ConsecutiveAt => "@ found after another @",
            Self::ConsecutiveDot => "Concecutive DOT found",
            Self::DomainAcceptsNoMail => "Domain accepts no mail (Null MX, RFC7505)",
            Self::DomainHyphened(_) => "S_HYPHEN found in domain",
            Self::DomainTooLong => "Domain is longer than 253 characters",
            Self::DotAtEnd => "Dot at the end",
            Self::DotAtStart => "Starts with a DOT",
            Self::Empty => "Empty reason",
            Self::ExceptionFound(message) => message,
            Self::ExpectingAtext(details) => {
                let mut description = b"Expecting ATEXT (Printable US-ASCII). Extended: ".to_vec();
                description.extend_from_slice(details.as_bytes());
                return PhpString::from(description);
            }
            Self::ExpectingCtext => "Expecting CTEXT",
            Self::ExpectingDtext => "Expecting DTEXT",
            Self::ExpectingDomainLiteralClose => "Closing bracket ']' for domain literal not found",
            Self::LabelTooLong => "Domain \"label\" is longer than 63 characters",
            Self::LocalOrReservedDomain => "Local, mDNS or reserved domain (RFC2606, RFC6762)",
            Self::NoDnsRecord => "No MX or A DNS record was found for this email",
            Self::NoDomainPart => "No domain part found",
            Self::NoLocalPart => "No local part",
            Self::RfcWarnings => "Warnings found after validating",
            Self::SpoofEmail => "The email contains mixed UTF8 chars that makes it suspicious",
            Self::UnOpenedComment => {
                "Missing opening comment parentheses - https://tools.ietf.org/html/rfc5322#section-3.2.2"
            }
            Self::UnableToGetDnsRecord => "Unable to get DNS records for the host",
            Self::UnclosedComment => "No closing comment token found",
            Self::UnclosedQuotedString => "Unclosed quoted string",
            Self::UnusualElements(element) => {
                let mut description = b"Unusual element found, wourld render invalid in majority of cases. Element found: ".to_vec();
                description.extend_from_slice(element.as_bytes());
                return PhpString::from(description);
            }
            Self::Custom { description, .. } => description,
        };
        PhpString::from(text)
    }

    /// The class's short name (`(new ReflectionClass($reason))->getShortName()`).
    #[must_use]
    pub const fn class(&self) -> &'static str {
        match self {
            Self::AtextAfterCfws => "AtextAfterCFWS",
            Self::CrlfAtTheEnd => "CRLFAtTheEnd",
            Self::CrlfX2 => "CRLFX2",
            Self::CrNoLf => "CRNoLF",
            Self::CharNotAllowed => "CharNotAllowed",
            Self::CommaInDomain => "CommaInDomain",
            Self::CommentsInIdRight => "CommentsInIDRight",
            Self::ConsecutiveAt => "ConsecutiveAt",
            Self::ConsecutiveDot => "ConsecutiveDot",
            Self::DomainAcceptsNoMail => "DomainAcceptsNoMail",
            Self::DomainHyphened(_) => "DomainHyphened",
            Self::DomainTooLong => "DomainTooLong",
            Self::DotAtEnd => "DotAtEnd",
            Self::DotAtStart => "DotAtStart",
            Self::Empty => "EmptyReason",
            Self::ExceptionFound(_) => "ExceptionFound",
            Self::ExpectingAtext(_) => "ExpectingATEXT",
            Self::ExpectingCtext => "ExpectingCTEXT",
            Self::ExpectingDtext => "ExpectingDTEXT",
            Self::ExpectingDomainLiteralClose => "ExpectingDomainLiteralClose",
            Self::LabelTooLong => "LabelTooLong",
            Self::LocalOrReservedDomain => "LocalOrReservedDomain",
            Self::NoDnsRecord => "NoDNSRecord",
            Self::NoDomainPart => "NoDomainPart",
            Self::NoLocalPart => "NoLocalPart",
            Self::RfcWarnings => "RFCWarnings",
            Self::SpoofEmail => "SpoofEmail",
            Self::UnOpenedComment => "UnOpenedComment",
            Self::UnableToGetDnsRecord => "UnableToGetDNSRecord",
            Self::UnclosedComment => "UnclosedComment",
            Self::UnclosedQuotedString => "UnclosedQuotedString",
            Self::UnusualElements(_) => "UnusualElements",
            Self::Custom { class, .. } => class,
        }
    }
}
