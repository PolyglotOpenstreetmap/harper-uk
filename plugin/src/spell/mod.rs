//! The Ukrainian dictionary: every word form.
//!
//! Harper's own dictionaries keep each form in memory. Ukrainian has millions of them, because
//! nouns, adjectives and verbs all have many endings, so the forms are kept as an automaton that
//! shares their beginnings and ends. It is part of the module and is searched where it lies.

pub mod frequency;
mod replacements;
mod suggest;
pub mod words;

use std::collections::HashSet;
use std::sync::LazyLock;

use fst::{IntoStreamer, Set, Streamer};

static FORMS: LazyLock<Set<&'static [u8]>> = LazyLock::new(|| {
    Set::new(&include_bytes!(concat!(env!("OUT_DIR"), "/lexicon.fst"))[..])
        .expect("the lexicon built by build.rs")
});

/// The forms of the dictionary in alphabetical order, from `after` on (not included).
pub fn forms_after(after: Option<&str>, limit: usize) -> Vec<String> {
    let range = match after {
        Some(form) => FORMS.range().gt(form),
        None => FORMS.range(),
    };
    let mut stream = range.into_stream();
    let mut forms = Vec::new();
    while forms.len() < limit
        && let Some(form) = stream.next()
    {
        forms.push(String::from_utf8(form.to_vec()).unwrap());
    }
    forms
}

/// The words that are right for one request: those of the dictionary and the user's own.
#[derive(Clone, Default)]
pub struct Lexicon {
    user: HashSet<String>,
}

impl Lexicon {
    pub fn new(user: impl IntoIterator<Item = String>) -> Self {
        Self {
            user: user.into_iter().map(|w| words::normalize(&w)).collect(),
        }
    }

    /// Is `form` a word, spelled exactly so?
    pub fn has(&self, form: &str) -> bool {
        FORMS.contains(form) || self.user.contains(form)
    }
}
