//! The outcome of a parse or a validation.
//!
//! Upstream: egulias/email-validator src/Result/Result.php src/Result/ValidEmail.php src/Result/InvalidEmail.php src/Result/MultipleErrors.php src/Result/SpoofEmail.php

pub mod reason;

use php2rs_compatibility_tools::value::PhpString;
pub use reason::Reason;

/// `Result`: `ValidEmail` or an `InvalidEmail`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailResult {
    /// `ValidEmail`.
    Valid,
    /// An `InvalidEmail` (or subclass).
    Invalid(InvalidEmail),
}

impl EmailResult {
    /// `new InvalidEmail($reason, $token)`.
    #[must_use]
    pub fn invalid(reason: Reason, token: impl Into<PhpString>) -> Self {
        Self::Invalid(InvalidEmail::new(reason, token))
    }

    /// `isValid()`.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        matches!(self, Self::Valid)
    }

    /// `isInvalid()`.
    #[must_use]
    pub const fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    /// `description()`.
    #[must_use]
    pub fn description(&self) -> PhpString {
        match self {
            Self::Valid => PhpString::from("Valid email"),
            Self::Invalid(invalid) => invalid.description(),
        }
    }

    /// `code()`.
    #[must_use]
    pub const fn code(&self) -> i64 {
        match self {
            Self::Valid => 0,
            Self::Invalid(invalid) => invalid.code(),
        }
    }
}

/// `InvalidEmail` and its subclasses `MultipleErrors` and `SpoofEmail`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidEmail {
    /// `new InvalidEmail($reason, $token)`.
    Invalid {
        /// `reason()`.
        reason: Reason,
        /// The token where the parse stopped.
        token: PhpString,
    },
    /// `MultipleErrors`.
    MultipleErrors(MultipleErrors),
    /// `Result\SpoofEmail`: reason `SpoofEmail`, token `''`.
    Spoof,
}

impl InvalidEmail {
    /// `new InvalidEmail($reason, $token)`.
    #[must_use]
    pub fn new(reason: Reason, token: impl Into<PhpString>) -> Self {
        Self::Invalid {
            reason,
            token: token.into(),
        }
    }

    /// The class's short name.
    #[must_use]
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Invalid { .. } => "InvalidEmail",
            Self::MultipleErrors(_) => "MultipleErrors",
            Self::Spoof => "SpoofEmail",
        }
    }

    /// `reason()`.
    #[must_use]
    pub fn reason(&self) -> Reason {
        match self {
            Self::Invalid { reason, .. } => reason.clone(),
            Self::MultipleErrors(errors) => errors.reason(),
            Self::Spoof => Reason::SpoofEmail,
        }
    }

    /// `description()`.
    #[must_use]
    pub fn description(&self) -> PhpString {
        match self {
            Self::Invalid { reason, token } => {
                let mut description = reason.description().as_bytes().to_vec();
                description.extend_from_slice(b" in char ");
                description.extend_from_slice(token.as_bytes());
                PhpString::from(description)
            }
            Self::MultipleErrors(errors) => errors.description(),
            Self::Spoof => {
                let mut description = Reason::SpoofEmail.description().as_bytes().to_vec();
                description.extend_from_slice(b" in char ");
                PhpString::from(description)
            }
        }
    }

    /// `code()`.
    #[must_use]
    pub const fn code(&self) -> i64 {
        match self {
            Self::Invalid { reason, .. } => reason.code(),
            Self::MultipleErrors(_) => 0,
            Self::Spoof => Reason::SpoofEmail.code(),
        }
    }
}

/// `MultipleErrors`: reasons keyed by their code, in insertion order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultipleErrors {
    reasons: Vec<(i64, Reason)>,
}

impl MultipleErrors {
    /// `new MultipleErrors()`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            reasons: Vec::new(),
        }
    }

    /// `addReason($reason)`: `$reasons[$reason->code()] = $reason`.
    pub fn add_reason(&mut self, reason: Reason) {
        let code = reason.code();
        if let Some(entry) = self.reasons.iter_mut().find(|(key, _)| *key == code) {
            entry.1 = reason;
        } else {
            self.reasons.push((code, reason));
        }
    }

    /// `getReasons()`.
    #[must_use]
    pub fn get_reasons(&self) -> &[(i64, Reason)] {
        &self.reasons
    }

    /// `reason()`: the first reason, or `EmptyReason`.
    #[must_use]
    pub fn reason(&self) -> Reason {
        self.reasons
            .first()
            .map_or(Reason::Empty, |(_, reason)| reason.clone())
    }

    /// `description()`: each reason's description and `PHP_EOL`.
    #[must_use]
    pub fn description(&self) -> PhpString {
        let mut description = Vec::new();
        for (_, reason) in &self.reasons {
            description.extend_from_slice(reason.description().as_bytes());
            description.push(b'\n');
        }
        PhpString::from(description)
    }
}
