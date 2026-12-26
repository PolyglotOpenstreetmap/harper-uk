//! What the hand-written rules share.

use std::sync::Arc;

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span, TokenKind};

use crate::messages::MessageLanguage;
use crate::spell::Lexicon;
use crate::spell::words::{capitalize, normalize};

pub fn lint(span: Span<char>, kind: LintKind, message: String, fixes: Vec<Suggestion>) -> Lint {
    Lint {
        span,
        lint_kind: kind,
        message,
        suggestions: fixes,
        priority: 31,
    }
}

pub fn replace(text: &str) -> Suggestion {
    Suggestion::ReplaceWith(text.chars().collect())
}

/// A word or a number of a [`Run`]. Words joined by hyphens are one: *по-перше*.
pub struct Word {
    pub span: Span<char>,
    /// As it was written.
    pub written: String,
    /// In lowercase, with one kind of apostrophe and without stress marks.
    pub text: String,
}

impl Word {
    pub fn is_capitalized(&self) -> bool {
        self.written.starts_with(char::is_uppercase)
    }

    pub fn is_digits(&self) -> bool {
        self.text.starts_with(|c: char| c.is_ascii_digit())
    }
}

/// Words with nothing but spaces between them, and the mark after them.
pub struct Run {
    pub words: Vec<Word>,
    /// The character right after the last word, spaces skipped; `None` at the end of the text or of
    /// a paragraph.
    pub after: Option<char>,
}

impl Run {
    /// The word at `at` in lowercase, or an empty text when there is none.
    pub fn text(&self, at: usize) -> &str {
        self.words.get(at).map_or("", |w| &w.text)
    }

    /// The word before `at`, likewise.
    pub fn text_before(&self, at: usize) -> &str {
        at.checked_sub(1).map_or("", |i| self.text(i))
    }

    /// Do the words from `at` on read `phrase`?
    pub fn reads(&self, at: usize, phrase: &str) -> bool {
        phrase
            .split(' ')
            .enumerate()
            .all(|(i, word)| self.text(at + i) == word)
    }

    /// A lint that writes `fixed` for the `count` words from `at` on, with a capital if they had
    /// one.
    pub fn fix(&self, at: usize, count: usize, fixed: &str, kind: LintKind, why: String) -> Lint {
        let fixed = if self.words[at].is_capitalized() {
            capitalize(fixed)
        } else {
            fixed.to_owned()
        };
        let span = Span::new(
            self.words[at].span.start,
            self.words[at + count - 1].span.end,
        );
        lint(span, kind, why, vec![replace(&fixed)])
    }
}

/// The [`Run`]s of `document`.
pub fn runs(document: &Document) -> Vec<Run> {
    let source = document.get_source();
    let mut runs = Vec::new();
    let mut words: Vec<Word> = Vec::new();
    let tokens = document.get_tokens();
    let is_part = |at: usize| {
        tokens
            .get(at)
            .is_some_and(|t| t.kind.is_word() || t.kind.is_number())
    };
    // Is the token at `at` a hyphen inside a word?
    let ties =
        |at: usize| tokens[at].kind.is_hyphen() && at > 0 && is_part(at - 1) && is_part(at + 1);
    for (at, token) in tokens.iter().enumerate() {
        if token.kind.is_space() || ties(at) {
            continue;
        }
        if token.kind.is_word() || token.kind.is_number() {
            let start = match words.last() {
                Some(_) if at > 0 && ties(at - 1) => words.pop().unwrap().span.start,
                _ => token.span.start,
            };
            let span = Span::new(start, token.span.end);
            let written = normalize(&document.get_span_content_str(&span));
            words.push(Word {
                span,
                text: written.to_lowercase(),
                written,
            });
            continue;
        }
        let mark = match token.kind {
            TokenKind::Newline(_) | TokenKind::ParagraphBreak => None,
            _ => source.get(token.span.start).copied(),
        };
        if !words.is_empty() {
            runs.push(Run {
                words: std::mem::take(&mut words),
                after: mark,
            });
        }
    }
    if !words.is_empty() {
        runs.push(Run { words, after: None });
    }
    runs
}

/// What a rule needs to know besides the text.
#[derive(Clone)]
pub struct Context {
    pub language: MessageLanguage,
    pub lexicon: Arc<Lexicon>,
}

impl Context {
    /// `why`, in Ukrainian or English, and what to write instead.
    pub fn say(&self, why: (&str, &str), fixed: &str) -> String {
        match self.language {
            MessageLanguage::Ukrainian => format!("{}: «{fixed}».", why.0),
            MessageLanguage::English => format!("{}: “{fixed}”.", why.1),
        }
    }
}

/// A rule that looks at one [`Run`] at a time.
pub struct RunRule {
    pub context: Context,
    pub check: fn(&Context, &Run) -> Vec<Lint>,
    pub description: &'static str,
}

impl Linter for RunRule {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        runs(document)
            .iter()
            .flat_map(|run| (self.check)(&self.context, run))
            .collect()
    }

    fn description(&self) -> &str {
        self.description
    }
}
