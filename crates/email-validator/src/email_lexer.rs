//! The tokens of an address: doctrine/lexer's `AbstractLexer` with the
//! address's character classes, the previous token and a recorder of the
//! values moved over.
//!
//! Upstream: egulias/email-validator src/EmailLexer.php

use std::cell::Cell;
use std::sync::OnceLock;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::PhpString;
use php2rs_doctrine_lexer::{AbstractLexer, LexerState, PcreError};

use crate::php;

/// A token: its value (the input's bytes), type and byte offset.
pub type Token = php2rs_doctrine_lexer::Token<i64, PhpString>;

// ASCII values
#[expect(missing_docs, reason = "upstream's ASCII names")]
/// The types of the tokens. Most are the character itself.
pub mod types {
    pub const S_EMPTY: i64 = -1;
    pub const C_NUL: i64 = 0;
    pub const S_HTAB: i64 = 9;
    pub const S_LF: i64 = 10;
    pub const S_CR: i64 = 13;
    pub const S_SP: i64 = 32;
    pub const EXCLAMATION: i64 = 33;
    pub const S_DQUOTE: i64 = 34;
    pub const NUMBER_SIGN: i64 = 35;
    pub const DOLLAR: i64 = 36;
    pub const PERCENTAGE: i64 = 37;
    pub const AMPERSAND: i64 = 38;
    pub const S_SQUOTE: i64 = 39;
    pub const S_OPENPARENTHESIS: i64 = 40;
    pub const S_CLOSEPARENTHESIS: i64 = 41;
    pub const ASTERISK: i64 = 42;
    pub const S_PLUS: i64 = 43;
    pub const S_COMMA: i64 = 44;
    pub const S_HYPHEN: i64 = 45;
    pub const S_DOT: i64 = 46;
    pub const S_SLASH: i64 = 47;
    pub const S_COLON: i64 = 58;
    pub const S_SEMICOLON: i64 = 59;
    pub const S_LOWERTHAN: i64 = 60;
    pub const S_EQUAL: i64 = 61;
    pub const S_GREATERTHAN: i64 = 62;
    pub const QUESTIONMARK: i64 = 63;
    pub const S_AT: i64 = 64;
    pub const S_OPENBRACKET: i64 = 91;
    pub const S_BACKSLASH: i64 = 92;
    pub const S_CLOSEBRACKET: i64 = 93;
    pub const CARET: i64 = 94;
    pub const S_UNDERSCORE: i64 = 95;
    pub const S_BACKTICK: i64 = 96;
    pub const S_OPENCURLYBRACES: i64 = 123;
    pub const S_PIPE: i64 = 124;
    pub const S_CLOSECURLYBRACES: i64 = 125;
    pub const S_TILDE: i64 = 126;
    pub const C_DEL: i64 = 127;
    pub const INVERT_QUESTIONMARK: i64 = 168;
    pub const INVERT_EXCLAMATION: i64 = 173;
    pub const GENERIC: i64 = 300;
    pub const S_IPV6TAG: i64 = 301;
    pub const INVALID: i64 = 302;
    pub const CRLF: i64 = 1310;
    pub const S_DOUBLECOLON: i64 = 5858;
    pub const ASCII_INVALID_FROM: i64 = 127;
    pub const ASCII_INVALID_TO: i64 = 199;
}

use types::{
    AMPERSAND, ASTERISK, C_NUL, CARET, CRLF, DOLLAR, EXCLAMATION, GENERIC, INVALID,
    INVERT_EXCLAMATION, INVERT_QUESTIONMARK, NUMBER_SIGN, PERCENTAGE, QUESTIONMARK, S_AT,
    S_BACKSLASH, S_BACKTICK, S_CLOSEBRACKET, S_CLOSECURLYBRACES, S_CLOSEPARENTHESIS, S_COLON,
    S_COMMA, S_CR, S_DOT, S_DOUBLECOLON, S_DQUOTE, S_EMPTY, S_EQUAL, S_GREATERTHAN, S_HTAB,
    S_HYPHEN, S_IPV6TAG, S_LF, S_LOWERTHAN, S_OPENBRACKET, S_OPENCURLYBRACES, S_OPENPARENTHESIS,
    S_PIPE, S_PLUS, S_SEMICOLON, S_SLASH, S_SP, S_SQUOTE, S_TILDE, S_UNDERSCORE,
};

/// `$charValue`: the types of the values that have one of their own.
const CHAR_VALUE: &[(&[u8], i64)] = &[
    (b"{", S_OPENCURLYBRACES),
    (b"}", S_CLOSECURLYBRACES),
    (b"(", S_OPENPARENTHESIS),
    (b")", S_CLOSEPARENTHESIS),
    (b"<", S_LOWERTHAN),
    (b">", S_GREATERTHAN),
    (b"[", S_OPENBRACKET),
    (b"]", S_CLOSEBRACKET),
    (b":", S_COLON),
    (b";", S_SEMICOLON),
    (b"@", S_AT),
    (b"\\", S_BACKSLASH),
    (b"/", S_SLASH),
    (b",", S_COMMA),
    (b".", S_DOT),
    (b"'", S_SQUOTE),
    (b"`", S_BACKTICK),
    (b"\"", S_DQUOTE),
    (b"-", S_HYPHEN),
    (b"::", S_DOUBLECOLON),
    (b" ", S_SP),
    (b"\t", S_HTAB),
    (b"\r", S_CR),
    (b"\n", S_LF),
    (b"\r\n", CRLF),
    (b"IPv6", S_IPV6TAG),
    (b"", S_EMPTY),
    // upstream's single-quoted '\0': a backslash and a zero
    (b"\\0", C_NUL),
    (b"*", ASTERISK),
    (b"!", EXCLAMATION),
    (b"&", AMPERSAND),
    (b"^", CARET),
    (b"$", DOLLAR),
    (b"%", PERCENTAGE),
    (b"~", S_TILDE),
    (b"|", S_PIPE),
    (b"_", S_UNDERSCORE),
    (b"=", S_EQUAL),
    (b"+", S_PLUS),
    ("¿".as_bytes(), INVERT_QUESTIONMARK),
    (b"?", QUESTIONMARK),
    (b"#", NUMBER_SIGN),
    ("¡".as_bytes(), INVERT_EXCLAMATION),
];

/// `INVALID_CHARS_REGEX`.
pub const INVALID_CHARS_REGEX: &[u8] = br"/[^\p{S}\p{C}\p{Cc}]+/iu";

/// `VALID_UTF8_REGEX`.
pub const VALID_UTF8_REGEX: &[u8] = br"/\p{Cc}+/u";

/// `CATCHABLE_PATTERNS`.
pub const CATCHABLE_PATTERNS: [&[u8]; 7] = [
    // ASCII and domain literal
    br"[a-zA-Z]+[46]?",
    // UTF-8
    br"[^\x00-\x7F]",
    br"[0-9]+",
    br"\r\n",
    b"::",
    br"\s+?",
    b".",
];

/// `NON_CATCHABLE_PATTERNS`.
pub const NON_CATCHABLE_PATTERNS: [&[u8]; 1] = [br"[\xA0-\xff]+"];

/// `MODIFIERS`.
pub const MODIFIERS: &[u8] = b"iu";

static INVALID_CHARS: OnceLock<Option<Pcre>> = OnceLock::new();

/// `new Token('', self::S_EMPTY, 0)`.
fn null_token() -> Token {
    Token::new(PhpString::from(""), Some(S_EMPTY), 0)
}

/// `Egulias\EmailValidator\EmailLexer`.
///
/// PHP compares tokens with the lexer's own null token by identity
/// (`$this->previous === $this->nullToken`); the `*_is_null` flags keep
/// that identity.
#[derive(Debug, Clone)]
#[expect(clippy::struct_excessive_bools, reason = "the PHP lexer's flags")]
pub struct EmailLexer {
    state: LexerState<i64, PhpString>,
    has_invalid_tokens: Cell<bool>,
    previous: Token,
    previous_is_null: bool,
    /// `$current`.
    pub current: Token,
    current_is_null: bool,
    /// Whether `$lookahead` is the null token (set by `moveNext()`).
    lookahead_is_null: bool,
    accumulator: Vec<u8>,
    has_to_record: bool,
}

impl Default for EmailLexer {
    fn default() -> Self {
        Self::new()
    }
}

impl EmailLexer {
    /// `new EmailLexer()`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: LexerState::new(),
            has_invalid_tokens: Cell::new(false),
            previous: null_token(),
            previous_is_null: true,
            current: null_token(),
            current_is_null: true,
            lookahead_is_null: false,
            accumulator: Vec::new(),
            has_to_record: false,
        }
    }

    /// `setInput($input)`.
    ///
    /// # Errors
    ///
    /// None for this lexer's patterns, which `php_pcre` translates (see
    /// `php2rs_doctrine_lexer::AbstractLexer::set_input`).
    pub fn set_input(&mut self, input: impl Into<PhpString>) -> Result<(), PcreError> {
        AbstractLexer::set_input(self, input)
    }

    /// `find($type)`: whether the type is ahead; PHP throws an
    /// `UnexpectedValueException` ("`<type> not found`") where this returns
    /// `false`.
    #[must_use]
    pub fn find(&self, type_: i64) -> bool {
        let mut search = self.clone();
        search.skip_until(type_);
        search.state.lookahead.is_some()
    }

    /// `skipUntil($type)`.
    pub fn skip_until(&mut self, type_: i64) {
        while self
            .state
            .lookahead
            .as_ref()
            .is_some_and(|token| !token.is_a(&[type_]))
        {
            self.move_next();
        }
    }

    /// `moveNext()`.
    pub fn move_next(&mut self) -> bool {
        if self.has_to_record && self.previous_is_null {
            self.accumulator
                .extend_from_slice(self.current.value.as_bytes());
        }

        self.previous = self.current.clone();
        self.previous_is_null = self.current_is_null;

        if self.state.lookahead.is_none() {
            self.state.lookahead = Some(null_token());
            self.lookahead_is_null = true;
        }

        let token_is_null = self.lookahead_is_null;
        let has_next = AbstractLexer::move_next(self);
        self.lookahead_is_null = false;
        if let Some(token) = self.state.token.clone() {
            self.current = token;
            self.current_is_null = token_is_null;
        } else {
            self.current = null_token();
            self.current_is_null = true;
        }

        if self.has_to_record {
            self.accumulator
                .extend_from_slice(self.current.value.as_bytes());
        }

        has_next
    }

    /// `isNextToken($type)`.
    #[must_use]
    pub fn is_next_token(&self, type_: i64) -> bool {
        AbstractLexer::is_next_token(self, &type_)
    }

    /// `isNextTokenAny($types)`.
    #[must_use]
    pub fn is_next_token_any(&self, types: &[i64]) -> bool {
        AbstractLexer::is_next_token_any(self, types)
    }

    /// `hasInvalidTokens()`.
    #[must_use]
    pub const fn has_invalid_tokens(&self) -> bool {
        self.has_invalid_tokens.get()
    }

    /// `getPrevious()`.
    #[must_use]
    pub const fn get_previous(&self) -> &Token {
        &self.previous
    }

    /// `$lookahead`.
    #[must_use]
    pub const fn lookahead(&self) -> Option<&Token> {
        self.state.lookahead.as_ref()
    }

    /// `getAccumulatedValues()`.
    #[must_use]
    pub fn get_accumulated_values(&self) -> PhpString {
        PhpString::from(self.accumulator.as_slice())
    }

    /// `startRecording()`.
    pub const fn start_recording(&mut self) {
        self.has_to_record = true;
    }

    /// `stopRecording()`.
    pub const fn stop_recording(&mut self) {
        self.has_to_record = false;
    }

    /// `clearRecorded()`.
    pub fn clear_recorded(&mut self) {
        self.accumulator.clear();
    }

    /// `isValid($value)`: whether the value has a type of its own.
    fn char_value(value: &[u8]) -> Option<i64> {
        CHAR_VALUE
            .iter()
            .find(|(char, _)| *char == value)
            .map(|(_, type_)| *type_)
    }

    /// `isInvalidChar($value)`: only symbols and control characters, or
    /// not UTF-8.
    fn is_invalid_char(value: &[u8]) -> bool {
        php::preg_match(php::pattern(&INVALID_CHARS, INVALID_CHARS_REGEX), value) != Some(true)
    }
}

impl AbstractLexer for EmailLexer {
    type Type = i64;
    type Value = PhpString;

    const CLASS: &'static str = "Egulias\\EmailValidator\\EmailLexer";

    fn lexer(&self) -> &LexerState<i64, PhpString> {
        &self.state
    }

    fn lexer_mut(&mut self) -> &mut LexerState<i64, PhpString> {
        &mut self.state
    }

    fn get_catchable_patterns(&self) -> Vec<PhpString> {
        CATCHABLE_PATTERNS
            .iter()
            .map(|p| PhpString::from(*p))
            .collect()
    }

    fn get_non_catchable_patterns(&self) -> Vec<PhpString> {
        NON_CATCHABLE_PATTERNS
            .iter()
            .map(|p| PhpString::from(*p))
            .collect()
    }

    fn get_modifiers(&self) -> PhpString {
        PhpString::from(MODIFIERS)
    }

    fn get_type(&self, value: &mut PhpString) -> Option<i64> {
        if let Some(type_) = Self::char_value(value.as_bytes()) {
            return Some(type_);
        }

        if !value.is_empty() && value.as_bytes().iter().all(u8::is_ascii_alphanumeric) {
            return Some(GENERIC);
        }

        let converted;
        let encoded: &[u8] = if php::detects_as_utf8(value.as_bytes()) {
            value.as_bytes()
        } else {
            converted = php::windows_1252_to_utf8(value.as_bytes());
            &converted
        };

        if let Some(type_) = Self::char_value(encoded) {
            return Some(type_);
        }

        if encoded == b"\0" {
            return Some(C_NUL);
        }

        if Self::is_invalid_char(encoded) {
            self.has_invalid_tokens.set(true);
            return Some(INVALID);
        }

        Some(GENERIC)
    }

    /// `reset()`.
    fn reset(&mut self) {
        self.has_invalid_tokens.set(false);
        // parent::reset()
        self.state.lookahead = None;
        self.state.token = None;
        self.reset_peek();
        self.reset_position(0);
        self.lookahead_is_null = false;

        self.current = null_token();
        self.current_is_null = true;
        self.previous = null_token();
        self.previous_is_null = true;
    }
}
