//! PHP behaviour the port needs and php-value does not give.
//!
//! The int-keyed warning arrays (`$w[CODE] = ...`, `[...$a, ...$b]`),
//! `mb_detect_encoding($v, 'auto', true)`, `mb_convert_encoding()` from
//! Windows-1252, and `idn_to_ascii()` with its `IDNA_ERROR_LABEL_TOO_LONG`.
//!
//! Upstream: none

use std::borrow::Cow;
use std::str;
use std::sync::OnceLock;

use icu_normalizer::uts46::Uts46MapperBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::{GeneralCategory, GeneralCategoryGroup};
use idna::punycode;
use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46};
use php2rs_compatibility_tools::regex::Pcre;

use crate::warning::Warning;

/// A PHP array of warnings with integer keys, in insertion order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Warnings {
    entries: Vec<(i64, Warning)>,
    next: i64,
}

impl Warnings {
    /// `[]`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next: 0,
        }
    }

    /// `$warnings[$key] = $warning`: replaces the value in place when the
    /// key is there, else appends it.
    pub fn set(&mut self, key: i64, warning: Warning) {
        if let Some(entry) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            entry.1 = warning;
            return;
        }
        self.entries.push((key, warning));
        if key >= self.next {
            self.next = key.saturating_add(1);
        }
    }

    /// `$warnings[$warning::CODE] = $warning`.
    pub fn add(&mut self, warning: Warning) {
        self.set(warning.class_code(), warning);
    }

    /// `[...$this, ...$other]`: the values of both, numbered from 0.
    #[must_use]
    pub fn spread(&self, other: &Self) -> Self {
        let mut spread = Self::new();
        for (_, warning) in self.entries.iter().chain(&other.entries) {
            spread.push(warning.clone());
        }
        spread
    }

    /// `$warnings[] = $warning`.
    pub fn push(&mut self, warning: Warning) {
        let key = self.next;
        self.set(key, warning);
    }

    /// `empty($warnings)`.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `count($warnings)`.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// The keys and values, in order.
    pub fn iter(&self) -> impl Iterator<Item = &(i64, Warning)> {
        self.entries.iter()
    }

    /// `array_keys($warnings)`.
    #[must_use]
    pub fn keys(&self) -> Vec<i64> {
        self.entries.iter().map(|(key, _)| *key).collect()
    }

    /// `isset($warnings[$key])`.
    #[must_use]
    pub fn contains_key(&self, key: i64) -> bool {
        self.entries.iter().any(|(k, _)| *k == key)
    }
}

impl FromIterator<(i64, Warning)> for Warnings {
    fn from_iter<I: IntoIterator<Item = (i64, Warning)>>(entries: I) -> Self {
        let mut warnings = Self::new();
        for (key, warning) in entries {
            warnings.set(key, warning);
        }
        warnings
    }
}

/// `mb_detect_encoding($value, 'auto', true) === 'UTF-8'`: the default
/// detect order is ASCII then UTF-8, so a string is "UTF-8" when it is
/// valid UTF-8 and not all ASCII (recorded: `''` and `'a'` are ASCII).
#[must_use]
pub const fn detects_as_utf8(value: &[u8]) -> bool {
    !value.is_ascii() && str::from_utf8(value).is_ok()
}

/// `mb_convert_encoding($value, 'UTF-8', 'Windows-1252')`: mbstring maps
/// the five bytes Windows-1252 leaves undefined to the C1 controls of the
/// same number, as the WHATWG decoder does (recorded).
#[must_use]
pub fn windows_1252_to_utf8(value: &[u8]) -> Vec<u8> {
    let (decoded, _) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(value);
    decoded.into_owned().into_bytes()
}

/// A compiled pattern of this crate, or `None` if `php_pcre` does not take
/// it (the tests compile every one).
pub fn pattern(cell: &'static OnceLock<Option<Pcre>>, source: &[u8]) -> Option<&'static Pcre> {
    cell.get_or_init(|| Pcre::new(source).ok()).as_ref()
}

/// `preg_match($pattern, $subject)`: `Some(true)` for 1, `Some(false)` for
/// 0, `None` for `false` (a subject that is not UTF-8 under `/u`).
#[must_use]
pub fn preg_match(pattern: Option<&Pcre>, subject: &[u8]) -> Option<bool> {
    pattern?.is_match(subject).ok()
}

/// `idn_to_ascii($host, IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46)`.
///
/// The ASCII form, or `None` (PHP's `false`) when UTS #46 finds an error.
/// The `idna` crate always processes as UTS #46 nontransitional and checks
/// the Bidi and `ContextJ` rules, which ICU's `IDNA_DEFAULT` does not.
#[must_use]
pub fn idn_to_ascii(host: &[u8]) -> Option<String> {
    Uts46::new()
        .to_ascii(
            host,
            AsciiDenyList::EMPTY,
            Hyphens::Check,
            DnsLength::VerifyAllowRootDot,
        )
        .ok()
        .map(Cow::into_owned)
}

/// `idn_to_ascii($label, IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46, $info)`
/// then `$info['errors'] & IDNA_ERROR_LABEL_TOO_LONG`: whether a label of
/// the converted name is longer than 63 bytes.
#[must_use]
pub fn idn_label_too_long(name: &[u8]) -> bool {
    let converted = Uts46::new().to_ascii(
        name,
        AsciiDenyList::EMPTY,
        Hyphens::Allow,
        DnsLength::Ignore,
    );
    if let Ok(ascii) = converted {
        return ascii.split('.').any(|label| label.len() > 63);
    }
    // ICU still measures the labels of a name with other errors: each
    // non-ASCII label of the mapped and normalized name as its Punycode form
    let name = String::from_utf8_lossy(name);
    let mapped: String = Uts46MapperBorrowed::new()
        .map_normalize(name.chars())
        .collect();
    mapped.split('.').any(label_too_long)
}

/// Whether a mapped label is longer than 63 bytes in its ASCII form. ICU
/// does not measure a label that starts with a combining mark, has a
/// disallowed character (here U+FFFD), or is `xn--` with Punycode that is
/// not valid or gives a text that the mapping would change.
fn label_too_long(label: &str) -> bool {
    let starts_with_mark = label.chars().next().is_some_and(|first| {
        GeneralCategoryGroup::Mark.contains(CodePointMapData::<GeneralCategory>::new().get(first))
    });
    if starts_with_mark || label.contains(char::REPLACEMENT_CHARACTER) {
        return false;
    }
    if let Some(encoded) = label.strip_prefix("xn--") {
        let Some(decoded) = punycode::decode_to_string(encoded) else {
            return false;
        };
        let mapped = Uts46MapperBorrowed::new();
        if decoded.is_ascii() || !mapped.map_normalize(decoded.chars()).eq(decoded.chars()) {
            return false;
        }
    }
    if label.is_ascii() {
        return label.len() > 63;
    }
    punycode::encode_str(label).is_some_and(|encoded| encoded.len() + 4 > 63)
}
