//! PHP's `Spoofchecker` as `SpoofCheckValidation` uses it: only the
//! `SINGLE_SCRIPT` check (the restriction level check) at PHP's default
//! level, `HIGHLY_RESTRICTIVE`, with every character allowed.
//!
//! A text fails when its restriction level (UTS #39 "Unicode Security
//! Mechanisms", section 5.2) is less strict than highly restrictive: it is
//! not ASCII, its characters do not resolve to one script (section 5.1:
//! `Script_Extensions`, Common and Inherited left out, Han also counting as
//! Han with Bopomofo, Japanese and Korean, Hiragana and Katakana as
//! Japanese, Hangul as Korean, Bopomofo as Han with Bopomofo), and its
//! characters other than Latin ones do not resolve to Han with Bopomofo,
//! Japanese or Korean. Ill-formed UTF-8 is read with U+FFFD (a Common
//! character) for each bad sequence (recorded). Written from
//! UTS #39 and checked against PHP's answers on recorded inputs
//! (`scripts/record.sh spoof`), not from php-src or ICU; the same reading
//! as the `Spoofchecker` of the php2rust symfony/validator port.
//!
//! Upstream: none

use std::collections::BTreeSet;

use icu_properties::props::Script;
use icu_properties::script::ScriptWithExtensions;

/// A set of scripts; `None` stands for every script.
type Scripts = Option<BTreeSet<Script>>;

/// The scripts a character's `Script_Extensions` resolves to, augmented as
/// UTS #39 section 5.1 says; `None` (every script) for Common and
/// Inherited.
fn augmented_scripts(ch: char) -> Scripts {
    let extensions = ScriptWithExtensions::new().get_script_extensions_val(ch);
    if extensions.contains(&Script::Common) || extensions.contains(&Script::Inherited) {
        return None;
    }
    let mut scripts = BTreeSet::new();
    for script in extensions.iter() {
        scripts.insert(script);
        if script == Script::Han {
            scripts.extend([Script::HanWithBopomofo, Script::Japanese, Script::Korean]);
        } else if script == Script::Hiragana || script == Script::Katakana {
            scripts.insert(Script::Japanese);
        } else if script == Script::Hangul {
            scripts.insert(Script::Korean);
        } else if script == Script::Bopomofo {
            scripts.insert(Script::HanWithBopomofo);
        }
    }
    Some(scripts)
}

/// The resolved script set of some characters: the scripts all of them
/// are written in.
fn resolved(chars: impl Iterator<Item = char>) -> Scripts {
    let mut resolved: Scripts = None;
    for ch in chars {
        let Some(scripts) = augmented_scripts(ch) else {
            continue;
        };
        resolved = Some(match resolved {
            None => scripts,
            Some(current) => current.intersection(&scripts).copied().collect(),
        });
    }
    resolved
}

/// Whether a resolved script set is empty (no script for all characters).
fn is_empty(scripts: &Scripts) -> bool {
    scripts.as_ref().is_some_and(BTreeSet::is_empty)
}

/// `$checker->setChecks(Spoofchecker::SINGLE_SCRIPT)` then
/// `$checker->isSuspicious($text)`.
#[must_use]
pub fn is_suspicious_single_script(text: &[u8]) -> bool {
    let text = String::from_utf8_lossy(text);
    if text.is_ascii() || !is_empty(&resolved(text.chars())) {
        // ASCII or single script restrictive
        return false;
    }
    let extensions = ScriptWithExtensions::new();
    let without_latin = resolved(
        text.chars()
            .filter(|&ch| !extensions.has_script(ch, Script::Latin)),
    );
    // highly restrictive: Latin with Han and Bopomofo, Japanese or Korean
    !without_latin.as_ref().is_none_or(|set| {
        [Script::HanWithBopomofo, Script::Japanese, Script::Korean]
            .iter()
            .any(|script| set.contains(script))
    })
}
