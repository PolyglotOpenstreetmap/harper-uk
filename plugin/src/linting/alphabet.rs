//! Characters that only look right.
//!
//! - `UkrainianMixedAlphabet`: Latin letters in a Ukrainian word (*кiт* with a Latin *i*) or
//!   Cyrillic ones in a Latin word. They look the same, but searching and sorting fail.
//! - `UkrainianApostrophe`: another mark for the apostrophe, as in *п`ять* and *об"єднання*.

use harper_core::Document;
use harper_core::linting::{Lint, LintKind, Linter};

use super::common::{Context, Run, lint, replace, runs};
use crate::parsers::FALSE_APOSTROPHES;
use crate::spell::Lexicon;
use crate::spell::words::{APOSTROPHES, is_correct, is_cyrillic, normalize};

const LOOK_ALIKES: &[(char, char)] = &[
    ('a', 'а'),
    ('c', 'с'),
    ('e', 'е'),
    ('i', 'і'),
    ('ï', 'ї'),
    ('k', 'к'),
    ('o', 'о'),
    ('p', 'р'),
    ('x', 'х'),
    ('y', 'у'),
    ('A', 'А'),
    ('B', 'В'),
    ('C', 'С'),
    ('E', 'Е'),
    ('H', 'Н'),
    ('I', 'І'),
    ('Ï', 'Ї'),
    ('K', 'К'),
    ('M', 'М'),
    ('O', 'О'),
    ('P', 'Р'),
    ('T', 'Т'),
    ('X', 'Х'),
    ('Y', 'У'),
];

fn is_latin(c: char) -> bool {
    c.is_alphabetic() && !is_cyrillic(c) && !matches!(c, 'ʼ')
}

/// *PDFку*, *Facebook’у*: a Latin abbreviation or name with a Ukrainian ending, written so on
/// purpose.
pub fn is_inflected_foreign(word: &str) -> bool {
    let (name, ending) = word.split_once(APOSTROPHES).unwrap_or_else(|| {
        let capitals = word.trim_start_matches(|c: char| is_latin(c) && c.is_uppercase());
        word.split_at(word.len() - capitals.len())
    });
    name.len() > 1
        && name.chars().all(is_latin)
        && !ending.is_empty()
        && ending.chars().all(|c| is_cyrillic(c) && c.is_lowercase())
}

/// `word` in one alphabet, if it is in two and all the letters of one have a double in the
/// other.
pub fn in_one_alphabet(lexicon: &Lexicon, word: &str) -> Option<String> {
    if !word.contains(is_latin) || !word.contains(is_cyrillic) {
        return None;
    }
    let cyrillic: String = word
        .chars()
        .map(|c| LOOK_ALIKES.iter().find(|l| l.0 == c).map_or(c, |l| l.1))
        .collect();
    let latin: String = word
        .chars()
        .map(|c| LOOK_ALIKES.iter().find(|l| l.1 == c).map_or(c, |l| l.0))
        .collect();
    let is_cyrillic_now = !cyrillic.contains(is_latin);
    if is_cyrillic_now && is_correct(lexicon, &cyrillic) {
        Some(cyrillic)
    } else if !latin.contains(is_cyrillic) && !is_inflected_foreign(word) {
        Some(latin)
    } else {
        is_cyrillic_now.then_some(cyrillic)
    }
}

pub struct UkrainianMixedAlphabet(pub Context);

impl UkrainianMixedAlphabet {
    fn report(&self, span: harper_core::Span<char>, fixed: &str) -> Lint {
        let why = self.0.say(
            (
                "Тут змішано українські й латинські літери, схожі на вигляд",
                "Ukrainian and Latin letters that look alike are mixed here",
            ),
            fixed,
        );
        lint(span, LintKind::Typo, why, vec![replace(fixed)])
    }

    /// A Latin *i* for *і* between two Ukrainian words.
    fn lone_letters(&self, run: &Run) -> Vec<Lint> {
        run.words
            .windows(3)
            .filter(|w| {
                w[1].written == "i"
                    && w[0].text.contains(is_cyrillic)
                    && w[2].text.contains(is_cyrillic)
            })
            .map(|w| self.report(w[1].span, "і"))
            .collect()
    }
}

impl Linter for UkrainianMixedAlphabet {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mixed = document
            .get_tokens()
            .iter()
            .filter(|t| t.kind.is_word())
            .filter_map(|t| {
                let word = document.get_span_content_str(&t.span);
                let fixed = in_one_alphabet(&self.0.lexicon, &word)?;
                Some(self.report(t.span, &fixed))
            });
        let alone = runs(document);
        mixed
            .chain(alone.iter().flat_map(|run| self.lone_letters(run)))
            .collect()
    }

    fn description(&self) -> &str {
        self.0.language.pick(
            "Шукає латинські літери в українських словах і навпаки.",
            "Finds Latin letters in Ukrainian words and the other way round.",
        )
    }
}

/// `word` with apostrophes for the marks that stand for them, if that makes it right.
pub fn with_apostrophe(lexicon: &Lexicon, word: &str) -> Option<String> {
    let fixed = normalize(&word.replace(FALSE_APOSTROPHES, "'"));
    (word.contains(FALSE_APOSTROPHES) && is_correct(lexicon, &fixed)).then_some(fixed)
}

pub fn check_apostrophe(context: &Context, run: &Run) -> Vec<Lint> {
    run.words
        .iter()
        .filter_map(|word| {
            let fixed = with_apostrophe(&context.lexicon, &word.written)?;
            let why = context.say(
                (
                    "Замість апострофа стоїть інший знак",
                    "Another mark stands for the apostrophe",
                ),
                &fixed,
            );
            Some(lint(word.span, LintKind::Typo, why, vec![replace(&fixed)]))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn mixed_alphabets() {
        let rule = "UkrainianMixedAlphabet";
        // The wrong letters are Latin, except in the last two.
        assert_fix(rule, "Чорний кiт спить.", "Чорний кіт спить.");
        assert_fix(rule, "Cтаття про Kиїв.", "Стаття про Київ.");
        assert_fix(rule, "Хліб i сіль.", "Хліб і сіль.");
        assert_fix(rule, "Прізвище Опанасчyк.", "Прізвище Опанасчук.");
        assert_fix(rule, "Купив iPhоne.", "Купив iPhone.");
        for text in [
            "Чорний кіт і Google.",
            "IT-компанія має web-сайт.",
            "Надішліть PDFку з Facebook’у.",
            "За Наполеона I була війна.",
            "Книга мовою i.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn apostrophes() {
        let rule = "UkrainianApostrophe";
        assert_fix(rule, "Маю п`ять яблук.", "Маю п'ять яблук.");
        assert_fix(rule, "Це об\"єднання.", "Це об'єднання.");
        assert_fix(rule, "Моя сім´я.", "Моя сім'я.");
        for text in [
            "Маю п'ять, п’ять і пʼять.",
            "Фірма \"Яблуко\" є.",
            "Код `яблуко` тут.",
        ] {
            assert_clean(rule, text);
        }
    }
}
