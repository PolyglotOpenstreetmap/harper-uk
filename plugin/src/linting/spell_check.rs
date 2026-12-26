//! `UkrainianSpellCheck`: words the dictionary does not have.

use std::collections::HashMap;

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span, Token};

use super::alphabet::{in_one_alphabet, is_inflected_foreign, with_apostrophe};
use super::common::Context;
use crate::messages::MessageLanguage;
use crate::parsers::is_abbreviation;
use crate::spell::words::{capitalize, is_all_caps, is_correct, normalize};

const MAX_SUGGESTIONS: usize = 5;
/// How many unknown words to remember the suggestions for.
const MAX_KNOWN: usize = 5_000;

/// What follows a number after a hyphen: *5-го*, *1990-х*, *20-річний*.
const NUMBER_ENDINGS: &[&str] = &[
    "ий", "ого", "ому", "им", "ій", "ої", "ою", "го", "му", "ма", "ми", "ти", "та", "те", "ті",
    "ту", "ша", "ше", "ші", "шу", "га", "ге", "гі", "гу", "ра", "ре", "рі", "ру", "тя", "тє", "тю",
    "ма", "ме", "мі", "ят", "ох", "ьох", "тий", "тій", "тою", "ним", "них", "тих", "тим",
];

pub struct UkrainianSpellCheck {
    context: Context,
    /// The suggestions found so far. A text is checked again after every change, mostly with the
    /// same unknown words, and looking for suggestions is what takes the time.
    known: HashMap<String, Vec<String>>,
}

impl UkrainianSpellCheck {
    pub fn new(context: Context) -> Self {
        Self {
            context,
            known: HashMap::new(),
        }
    }

    fn message(&self, word: &str, suggestions: &[String]) -> String {
        let listed = suggestions.join(", ");
        match (self.context.language, suggestions) {
            (MessageLanguage::Ukrainian, []) => format!("Слова «{word}» немає в словнику."),
            (MessageLanguage::Ukrainian, _) => {
                format!("Слова «{word}» немає в словнику. Можливо: {listed}?")
            }
            (MessageLanguage::English, []) => format!("“{word}” is not in the dictionary."),
            (MessageLanguage::English, _) => {
                format!("“{word}” is not in the dictionary. Did you mean: {listed}?")
            }
        }
    }

    /// The likeliest corrections of `word`, with its capitals.
    fn suggestions(&self, word: &str) -> Vec<String> {
        let word = normalize(word);
        let capitalized = word.starts_with(char::is_uppercase);
        let all_caps = word.chars().count() > 1 && is_all_caps(&word);
        self.context
            .lexicon
            .suggestions(&word, MAX_SUGGESTIONS)
            .into_iter()
            .map(|s| match (all_caps, capitalized) {
                (true, _) => s.to_uppercase(),
                (_, true) => capitalize(&s),
                _ => s,
            })
            .collect()
    }

    /// May `word` be left alone, on its own?
    fn is_accepted(&self, word: &str) -> bool {
        let lexicon = &self.context.lexicon;
        // Initials and numbering: `Т. Шевченко`, `а)`.
        word.chars().count() == 1
            || is_correct(lexicon, word)
            || is_abbreviation(word)
            || is_inflected_foreign(word)
            // Other rules report these.
            || in_one_alphabet(lexicon, word).is_some()
            || with_apostrophe(lexicon, word).is_some()
    }
}

/// Runs of words and numbers joined by hyphens, *лікар-терапевт*, or one word.
fn chains(tokens: &[Token]) -> Vec<Vec<&Token>> {
    let mut chains: Vec<Vec<&Token>> = Vec::new();
    let mut tied = false;
    for (i, token) in tokens.iter().enumerate() {
        let is_part = token.kind.is_word() || token.kind.is_number();
        if is_part {
            match chains.last_mut() {
                Some(chain) if tied => chain.push(token),
                _ => chains.push(vec![token]),
            }
        }
        // A hyphen ties two parts only when it touches both.
        tied = token.kind.is_hyphen()
            && i > 0
            && (tokens[i - 1].kind.is_word() || tokens[i - 1].kind.is_number());
    }
    chains
}

impl Linter for UkrainianSpellCheck {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for chain in chains(document.get_tokens()) {
            let whole: Span<char> = Span::new(chain[0].span.start, chain[chain.len() - 1].span.end);
            let text = document.get_span_content_str(&whole);
            // `теле- й радіопередачі`, `міні-ЗМІ`.
            let open = source.get(whole.end) == Some(&'-')
                && is_correct(&self.context.lexicon, &format!("{text}-"));
            if open || (chain.len() > 1 && is_correct(&self.context.lexicon, &text)) {
                continue;
            }
            let numbered = |at: usize, word: &str| {
                at > 0 && chain[at - 1].kind.is_number() && NUMBER_ENDINGS.contains(&word)
            };
            let wrong: Vec<Span<char>> = chain
                .iter()
                .enumerate()
                .filter(|(at, t)| {
                    let word = document.get_span_content_str(&t.span);
                    t.kind.is_word() && !self.is_accepted(&word) && !numbered(*at, &word)
                })
                .map(|(_, t)| t.span)
                .collect();
            for span in wrong {
                let word = document.get_span_content_str(&span);
                if self.known.len() > MAX_KNOWN {
                    self.known.clear();
                }
                let suggestions = match self.known.get(&word) {
                    Some(found) => found.clone(),
                    None => {
                        let found = self.suggestions(&word);
                        self.known.insert(word.to_string(), found.clone());
                        found
                    }
                };
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Spelling,
                    message: self.message(&word, &suggestions),
                    suggestions: suggestions
                        .iter()
                        .map(|s| Suggestion::ReplaceWith(s.chars().collect()))
                        .collect(),
                    priority: 20,
                });
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.context.language.pick(
            "Шукає орфографічні помилки за словником проєкту dict_uk (ВЕСУМ).",
            "Finds misspellings, by the dictionary of the dict_uk project (VESUM).",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::UkrainianSpellCheck;
    use crate::linting::common::Context;
    use crate::linting::testing::assert_clean;
    use crate::messages::MessageLanguage;

    const RULE: &str = "UkrainianSpellCheck";

    fn first(word: &str) -> Option<String> {
        let context = Context {
            language: MessageLanguage::Ukrainian,
            lexicon: Default::default(),
        };
        UkrainianSpellCheck::new(context)
            .suggestions(word)
            .into_iter()
            .next()
    }

    #[test]
    fn correct_text_is_clean() {
        for text in [
            "Сім’я Т. Шевченка жила в м. Києві на вул. Садовій.",
            "За́мок зачинено з 5-го по 20-те, а в 1990-х було по-іншому.",
            "ІТ-компанія купила iPhone і папір А4 за 5 тис. грн.",
            "Надішліть PDFку з Facebook’у.",
            "Теле- й радіопередачі, лікар-терапевт, хтось-таки.",
        ] {
            assert_clean(RULE, text);
        }
    }

    #[test]
    fn the_likely_word_comes_first() {
        for (wrong, right) in [
            ("незнаю", "не знаю"),
            ("немаю", "не маю"),
            ("пять", "п'ять"),
            ("сімя", "сім'я"),
            ("україна", "Україна"),
            ("підчас", "під час"),
            ("нажаль", "на жаль"),
            ("будьласка", "будь ласка"),
            ("всетаки", "все-таки"),
            ("слідуючий", "наступний"),
            ("бувшого", "колишнього"),
            ("получати", "отримувати"),
            ("обовязково", "обов'язково"),
            ("тиждинь", "тиждень"),
            ("шістьдесят", "шістдесят"),
            ("чоловик", "чоловік"),
            ("Зеленьский", "Зеленський"),
            ("превіт", "привіт"),
            ("дакую", "дякую"),
            ("бурякі", "буряки"),
            ("агенство", "агентство"),
        ] {
            assert_eq!(first(wrong).as_deref(), Some(right), "{wrong}");
        }
    }
}
