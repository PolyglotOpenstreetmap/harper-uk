//! Words that are often written, mostly after Russian, but that the dictionary leaves out, and
//! what people say for them. Words that look alike are no help here.

use super::Lexicon;
use super::words::is_correct;

/// `(what the word begins with, what the right one begins with)`; the endings are the same.
const STEMS: &[(&str, &str)] = &[
    ("багаточисельн", "численн"),
    ("багаточисленн", "численн"),
    ("бажаюч", "охоч"),
    ("діюч", "чинн"),
    ("існуюч", "наявн"),
    ("керуюч", "керівн"),
    ("кишечник", "кишківник"),
    ("конкурентноздатн", "конкурентоспроможн"),
    ("конкурентноспроможн", "конкурентоспроможн"),
    ("лічн", "особист"),
    ("наступаюч", "наступн"),
    ("оприділ", "визнач"),
    ("пароход", "пароплав"),
    ("получа", "отримува"),
    ("поліцейськ", "поліційн"),
    ("послідн", "останн"),
    ("прозьб", "просьб"),
    ("протиріч", "супереч"),
    ("слідуюч", "наступн"),
    ("співставл", "зіставл"),
    ("учбов", "навчальн"),
];

/// Adjectives whose right counterpart has the soft endings.
const SOFT_STEMS: &[(&str, &str)] = &[("бувш", "колишн"), ("оточуюч", "навколишн")];
const SOFT_ENDINGS: &[(&str, &str)] = &[
    ("ий", "ій"),
    ("а", "я"),
    ("е", "є"),
    ("і", "і"),
    ("ого", "ього"),
    ("ому", "ьому"),
    ("им", "ім"),
    ("ої", "ьої"),
    ("ій", "ій"),
    ("у", "ю"),
    ("ою", "ьою"),
    ("их", "іх"),
    ("ими", "іми"),
];

const WORDS: &[(&str, &str)] = &[
    ("болільник", "вболівальник"),
    ("вообще", "взагалі"),
    ("всьо", "все"),
    ("вцілому", "в цілому"),
    ("зделати", "зробити"),
    ("доставка", "доставлення"),
    ("здраствуйте", "здрастуйте"),
    ("канєшно", "звичайно"),
    ("конєшно", "звичайно"),
    ("ізвиніть", "вибачте"),
    ("міроприємств", "заходів"),
    ("міроприємства", "заходи"),
    ("міроприємство", "захід"),
    ("наверно", "мабуть"),
    ("навірно", "мабуть"),
    ("наконець", "нарешті"),
    ("нада", "треба"),
    ("нажаль", "на жаль"),
    ("накінець", "нарешті"),
    ("нічо", "нічого"),
    ("поняв", "зрозумів"),
    ("понятно", "зрозуміло"),
    ("поскільки", "оскільки"),
    ("привєт", "привіт"),
    ("прийом", "приймання"),
    ("примірно", "приблизно"),
    ("прівет", "привіт"),
    ("протиріччя", "суперечність"),
    ("січас", "зараз"),
    ("случайно", "випадково"),
    ("співтовариство", "спільнота"),
    ("співпав", "збігся"),
    ("співпадає", "збігається"),
    ("співпадають", "збігаються"),
    ("співпадати", "збігатися"),
    ("співпадіння", "збіг"),
    ("співпала", "збіглася"),
    ("співпали", "збіглися"),
    ("співпало", "збіглося"),
    ("спросити", "запитати"),
    ("тоже", "теж"),
    ("шо", "що"),
    ("шось", "щось"),
];

/// What stands for `word`, given in lowercase, if it is in these tables.
pub fn replacement(lexicon: &Lexicon, word: &str) -> Option<String> {
    let whole = WORDS
        .iter()
        .find(|(wrong, _)| *wrong == word)
        .map(|(_, right)| (*right).to_owned());
    let same_ending = || {
        STEMS
            .iter()
            .filter_map(|(wrong, right)| Some(format!("{right}{}", word.strip_prefix(wrong)?)))
            .find(|fixed| is_correct(lexicon, fixed))
    };
    let soft_ending = || {
        SOFT_STEMS.iter().find_map(|(wrong, right)| {
            let ending = word.strip_prefix(wrong)?;
            let (_, soft) = SOFT_ENDINGS.iter().find(|(hard, _)| *hard == ending)?;
            Some(format!("{right}{soft}"))
        })
    };
    whole.or_else(same_ending).or_else(soft_ending)
}

#[cfg(test)]
mod tests {
    use super::{Lexicon, SOFT_ENDINGS, SOFT_STEMS, STEMS, WORDS, replacement};
    use crate::spell::words::is_correct;

    #[test]
    fn wrong_words_are_wrong_and_right_ones_right() {
        let lexicon = Lexicon::default();
        for (wrong, right) in WORDS {
            assert!(!is_correct(&lexicon, wrong), "{wrong}");
            assert!(right.split(' ').all(|w| is_correct(&lexicon, w)), "{right}");
        }
        for (_, stem) in SOFT_STEMS {
            for (_, ending) in SOFT_ENDINGS {
                assert!(
                    is_correct(&lexicon, &format!("{stem}{ending}")),
                    "{stem}{ending}"
                );
            }
        }
    }

    #[test]
    fn every_stem_is_of_use() {
        let lexicon = Lexicon::default();
        let endings = [
            "ий",
            "ій",
            "ати",
            "а",
            "ення",
            "ити",
            "ювати",
            "ні",
            "ність",
        ];
        for (wrong, right) in STEMS {
            let word = endings
                .iter()
                .chain(&["", "ого", "іть", "ти"])
                .map(|e| format!("{wrong}{e}"))
                .find(|w| !is_correct(&lexicon, w) && replacement(&lexicon, w).is_some());
            assert!(word.is_some(), "{wrong} → {right}");
        }
    }

    #[test]
    fn endings() {
        let lexicon = Lexicon::default();
        for (wrong, right) in [
            ("слідуючого", "наступного"),
            ("бувшої", "колишньої"),
            ("получати", "отримувати"),
            ("послідня", "остання"),
            ("співпадає", "збігається"),
            ("міроприємство", "захід"),
        ] {
            assert_eq!(replacement(&lexicon, wrong).as_deref(), Some(right));
        }
        assert_eq!(replacement(&lexicon, "хата"), None);
    }
}
