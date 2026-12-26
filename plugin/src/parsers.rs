//! Ukrainian text parser.

use harper_core::lexing::{FoundToken, lex_english_token, lex_with};
use harper_core::parsers::{Parser, condense_abbreviations};
use harper_core::{Token, TokenKind};

use crate::spell::words::{APOSTROPHES, STRESS, is_cyrillic};

/// Splits text into Ukrainian words, numbers and punctuation.
///
/// Harper's lexer knows Latin letters only, so the words are found here; everything else splits
/// the same way as in English. An abbreviation is one word with its full stops.
#[derive(Clone, Copy)]
pub struct PlainUkrainian;

impl Parser for PlainUkrainian {
    fn parse(&self, source: &[char]) -> Vec<Token> {
        let mut tokens = lex_with(source, lex_ukrainian_token);
        condense_abbreviations(&mut tokens, source, ABBREVIATIONS);
        tokens
    }

    /// Not English, so [`Document`](harper_core::Document) skips the English-only models.
    fn is_english(&self) -> bool {
        false
    }
}

/// Abbreviations written with full stops.
const ABBREVIATIONS: &[&str] = &[
    "Ім.",
    "Вид.",
    "Вул.",
    "Див.",
    "Напр.",
    "Пл.",
    "Пор.",
    "Просп.",
    "Проф.",
    "Рис.",
    "Ст.",
    "Табл.",
    "Тел.",
    "Ч.",
    "акад.",
    "англ.",
    "арк.",
    "бл.",
    "буд.",
    "бул.",
    "бульв.",
    "вид.",
    "вул.",
    "ген.",
    "год.",
    "гол.",
    "гр.",
    "грн.",
    "див.",
    "до н. е.",
    "до н.е.",
    "дол.",
    "доц.",
    "др.",
    "зав.",
    "заст.",
    "зб.",
    "кв.",
    "коп.",
    "корп.",
    "кім.",
    "лат.",
    "м.",
    "мал.",
    "млн.",
    "млрд.",
    "н. е.",
    "н.е.",
    "напр.",
    "нар.",
    "наук.",
    "нім.",
    "обл.",
    "оз.",
    "пл.",
    "пол.",
    "пор.",
    "пп.",
    "прим.",
    "просп.",
    "проф.",
    "р.",
    "ред.",
    "рис.",
    "розд.",
    "рос.",
    "рр.",
    "с.",
    "св.",
    "сер.",
    "сл.",
    "см.",
    "смт.",
    "ст.",
    "стор.",
    "стст.",
    "т. д.",
    "т. зв.",
    "т. п.",
    "т. і.",
    "т. ін.",
    "т.д.",
    "т.зв.",
    "т.п.",
    "т.і.",
    "т.ін.",
    "табл.",
    "тел.",
    "тис.",
    "тов.",
    "тт.",
    "укр.",
    "упоряд.",
    "фр.",
    "хв.",
    "цит.",
    "ч.",
    "чол.",
    "ім.",
    "ін.",
    "інж.",
    "ісп.",
    "італ.",
];

/// Is `word` one of the abbreviations [`PlainUkrainian`] joins into one word?
pub fn is_abbreviation(word: &str) -> bool {
    ABBREVIATIONS.contains(&word)
}

/// Marks that are not apostrophes but stand for one in *п`ять* and *об"єднання*.
pub const FALSE_APOSTROPHES: [char; 8] = ['`', '´', '‘', '"', '″', '′', '*', '“'];

fn lex_ukrainian_token(source: &[char]) -> FoundToken {
    let found = |next_index, token| FoundToken { next_index, token };
    // The space that keeps a number and its unit on one line.
    let spaces = source.iter().take_while(|c| **c == '\u{a0}').count();
    if spaces > 0 {
        return found(spaces, TokenKind::Space(spaces));
    }
    match word_length(source) {
        0 => lex_english_token(source),
        length => found(length, TokenKind::Word(None)),
    }
}

/// The length of the word at the start of `source` if it has a Cyrillic letter, else 0. Latin
/// letters in between belong to it: they are a mistake to find.
fn word_length(source: &[char]) -> usize {
    if !source.first().is_some_and(|c| c.is_alphabetic()) {
        return 0;
    }
    let is_letter = |c: &char| c.is_alphabetic();
    let belongs = |at: usize| {
        let c = source[at];
        let next = source.get(at + 1);
        let between = at > 0 && is_letter(&source[at - 1]) && next.is_some_and(is_letter);
        (c.is_alphanumeric() && !APOSTROPHES.contains(&c))
            || c == STRESS
            || (between && APOSTROPHES.contains(&c))
            || (between
                && FALSE_APOSTROPHES.contains(&c)
                && is_cyrillic(source[at - 1])
                && next.is_some_and(|n| "яюєїЯЮЄЇ".contains(*n)))
    };
    let length = (0..source.len())
        .find(|&at| !belongs(at))
        .unwrap_or(source.len());
    if source[..length].iter().any(|c| is_cyrillic(*c)) {
        length
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use harper_core::parsers::Parser;

    use super::PlainUkrainian;

    fn words(text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        PlainUkrainian
            .parse(&chars)
            .into_iter()
            .filter(|t| t.kind.is_word())
            .map(|t| t.get_ch(&chars).iter().collect())
            .collect()
    }

    #[test]
    fn an_abbreviation_is_one_word() {
        assert_eq!(
            words("Проф. Коваль, вул. Садова, 5 тис. осіб і т. д. за 2004 р."),
            [
                "Проф.",
                "Коваль",
                "вул.",
                "Садова",
                "тис.",
                "осіб",
                "і",
                "т. д.",
                "за",
                "р."
            ]
        );
    }

    #[test]
    fn apostrophes_and_stress_stay_inside_words() {
        assert_eq!(
            words("п'ять м’ята мʼята за́мок 'об`єкт' об\"єднання \"Яна\""),
            [
                "п'ять",
                "м’ята",
                "мʼята",
                "за́мок",
                "об`єкт",
                "об\"єднання",
                "Яна"
            ]
        );
    }

    #[test]
    fn hyphens_split_and_alphabets_do_not() {
        assert_eq!(words("будь-який cлово"), ["будь", "який", "cлово"]);
        assert_eq!(words("IT-компанія Google"), ["IT", "компанія", "Google"]);
    }
}
