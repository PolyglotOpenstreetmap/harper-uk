//! Is a word, as someone wrote it, spelled correctly?

use super::Lexicon;

/// The mark for a stressed vowel (*за́мок*), which is no part of the spelling.
pub const STRESS: char = '\u{301}';

/// The three ways to write a right apostrophe.
pub const APOSTROPHES: [char; 3] = ['\'', '’', 'ʼ'];

/// `word` as the dictionary spells it: with one kind of apostrophe and without stress marks.
pub fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| *c != STRESS)
        .map(|c| if APOSTROPHES.contains(&c) { '\'' } else { c })
        .collect()
}

pub fn is_cyrillic(c: char) -> bool {
    ('\u{400}'..='\u{52f}').contains(&c)
}

/// Is `word` right? One with hyphens is when all its parts are (*лікар-терапевт*), as in
/// hunspell.
pub fn is_correct(lexicon: &Lexicon, word: &str) -> bool {
    let word = normalize(word);
    is_listed(lexicon, &word)
        || word.split_once('-').is_some_and(|(first, rest)| {
            COMBINING.contains(&first.to_lowercase().as_str()) && is_correct(lexicon, rest)
        })
        || word.split('-').all(|part| is_part(lexicon, part))
}

/// What is no word alone but begins one with a hyphen: *техніко-економічний*. hunspell rejects
/// these.
const COMBINING: &[&str] = &[
    "історико",
    "клініко",
    "критико",
    "математико",
    "медико",
    "механіко",
    "політико",
    "теоретико",
    "техніко",
    "фізико",
    "хіміко",
];

/// *ХХ*, *ІІІ*: a Roman number typed with Ukrainian letters, as usual here. hunspell rejects it.
fn is_roman(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| matches!(c, 'І' | 'Х' | 'М' | 'С'))
}

/// Is `part` right alone or next to a hyphen? Besides words, that is what has no Ukrainian letter,
/// which hunspell reads as a number, and what has a digit: *IT-компанія*, *С-300*.
fn is_part(lexicon: &Lexicon, part: &str) -> bool {
    let foreign = part.contains(char::is_alphabetic) && !part.contains(is_cyrillic);
    foreign
        || part.contains(|c: char| c.is_ascii_digit())
        || is_roman(part)
        || is_listed(lexicon, part)
}

/// Is `word` in the list, with a capitalization that fits how it is written there?
fn is_listed(lexicon: &Lexicon, word: &str) -> bool {
    lexicon.has(word)
        || lower_initial(word).is_some_and(|w| lexicon.has(&w))
        || (is_all_caps(word) && {
            let small = word.to_lowercase();
            [&small, &capitalize(&small), &title(&small)]
                .iter()
                .any(|w| lexicon.has(w))
        })
}

pub fn is_all_caps(word: &str) -> bool {
    word.chars().any(char::is_alphabetic) && !word.chars().any(char::is_lowercase)
}

/// `word` with a lowercase initial, if it has a capital one and no other.
fn lower_initial(word: &str) -> Option<String> {
    let mut chars = word.chars();
    let first = chars.next().filter(|c| c.is_uppercase())?;
    Some(first.to_lowercase().chain(chars).collect())
}

/// `word` with a capital initial.
pub fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let first = chars.next().into_iter().flat_map(char::to_uppercase);
    first.chain(chars).collect()
}

/// `word` with a capital after each hyphen as well: *Івано-Франківськ*.
pub fn title(word: &str) -> String {
    word.split('-')
        .map(capitalize)
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::{Lexicon, is_correct};

    #[track_caller]
    fn check(right: &[&str], wrong: &[&str]) {
        let lexicon = Lexicon::default();
        for word in right {
            assert!(is_correct(&lexicon, word), "{word}");
        }
        for word in wrong {
            assert!(!is_correct(&lexicon, word), "{word}");
        }
    }

    #[test]
    fn capitals() {
        check(
            &["хата", "Хата", "ХАТА", "Київ", "КИЇВ", "ІВАНО-ФРАНКІВСЬК"],
            &["хАта", "україна", "івано-франківськ", "Івано-франківськ"],
        );
    }

    #[test]
    fn apostrophes_and_stress() {
        check(
            &["м'ята", "м’ята", "мʼята", "за́мок", "М’ЯТА"],
            &["мята", "м`ята", "мь'ята"],
        );
    }

    #[test]
    fn endings() {
        check(
            &[
                "хатами",
                "робитимемо",
                "найкращого",
                "п'ятдесятьма",
                "Шевченкові",
            ],
            &["хатоми", "робитимимо", "получати", "слідуючий"],
        );
    }

    #[test]
    fn the_spelling_of_2019() {
        check(
            &["проєкт", "вебсайт", "ексміністр"],
            &["ексминістр", "траєктория"],
        );
    }

    #[test]
    fn hyphens() {
        check(
            &[
                "лікар-терапевт",
                "по-українськи",
                "хтось-таки",
                "IT-компанія",
                "С-300",
                "теле-",
                "техніко-економічний",
                "ХХ",
            ],
            &["лікар-тирапевт", "лікар-", "-лікар"],
        );
    }

    #[test]
    fn user_words() {
        let lexicon = Lexicon::new(["кракозябр".to_owned(), "м’якуш-бум".to_owned()]);
        assert!(is_correct(&lexicon, "Кракозябр"));
        assert!(is_correct(&lexicon, "м'якуш-бум"));
    }
}
