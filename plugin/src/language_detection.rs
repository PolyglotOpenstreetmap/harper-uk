//! Is a text Ukrainian?
//!
//! The letters tell. Russian, Bulgarian, Serbian and Macedonian have no *і*, nor has the Rusyn of
//! Vojvodina; Belarusian has no *и*; the Rusyn of the Carpathians has *і* and *и*, but also *ы*. No
//! dictionary is needed: a host can ask before the plugin loads.

use harper_core::parsers::Parser;

use crate::parsers::PlainUkrainian;
use crate::spell::words::is_cyrillic;

/// The Cyrillic letters of Ukrainian.
const ALPHABET: &str = "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя";

/// How sure we are that `text` is Ukrainian, from 0 to 1, or `None` if it does not look it or is
/// too short to say.
pub fn ukrainian_confidence(text: &str) -> Option<f32> {
    let chars: Vec<char> = text.chars().collect();
    let tokens = PlainUkrainian.parse(&chars);
    let words: Vec<String> = tokens
        .iter()
        .filter(|t| t.kind.is_word())
        .map(|t| t.get_ch(&chars).iter().collect::<String>().to_lowercase())
        .collect();
    let cyrillic: Vec<&String> = words.iter().filter(|w| w.contains(is_cyrillic)).collect();
    if cyrillic.len() < 4 || cyrillic.len() * 2 < words.len() {
        return None;
    }
    let share = |test: &dyn Fn(char) -> bool| {
        cyrillic.iter().filter(|w| w.contains(test)).count() as f32 / cyrillic.len() as f32
    };
    let foreign = share(&|c| is_cyrillic(c) && !ALPHABET.contains(c));
    // A foreign name may be quoted, but the text has none of these letters itself.
    if foreign > 0.05 || share(&|c| matches!(c, 'и' | 'ї' | 'є' | 'щ')) == 0.0 {
        return None;
    }
    match share(&|c| c == 'і') {
        s if s >= 0.2 => Some(0.95),
        s if s >= 0.1 => Some(0.85),
        s if s > 0.0 && foreign == 0.0 => Some(0.6),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::ukrainian_confidence;

    #[test]
    fn recognizes_ukrainian() {
        for text in [
            "Сьогодні гарна погода, і я йду до річки.",
            "Міська рада вирішила, що цього року міст не будуть замінювати.",
            "Ти можеш зателефонувати мені завтра щодо зустрічі?",
            "Ми не знаємо, де він залишився, але обов’язково його знайдемо в місті.",
        ] {
            assert!(
                ukrainian_confidence(text).is_some_and(|c| c >= 0.6),
                "{text}"
            );
        }
    }

    #[test]
    fn leaves_the_neighbours_alone() {
        for text in [
            // Russian
            "Сегодня хорошая погода, и я иду к реке.",
            "Мы не знаем, где он остался, но обязательно его найдем.",
            "Город решил, что в этом году мост не будет заменен.",
            // Belarusian
            "Сёння добрае надвор’е, і я іду да ракі.",
            "Мы не ведаем, дзе ён застаўся, але абавязкова яго знойдзем.",
            "Гэта мая кніга, а там твая.",
            // Bulgarian
            "Днес времето е хубаво и аз отивам до реката.",
            "Не знаем къде е останал, но непременно ще го намерим.",
            // Serbian and Macedonian
            "Данас је лепо време и идем до реке.",
            "Не знамо где је остао, али ћемо га сигурно наћи.",
            "Не знаеме каде останал, но сигурно ќе го најдеме.",
            // Rusyn, of the Carpathians and of Vojvodina
            "Мы не знаме, де він зістав, але іщі го найдеме, бо быв ту вчера.",
            "Нє знаме дзе остал, алє го вец познєйше найдземе.",
            // Latin letters
            "The house is in the middle of our street and we have a garden.",
            "Nie wiemy, gdzie został, ale na pewno go znajdziemy.",
            "Nevieme, kde zostal, ale určite ho nájdeme.",
        ] {
            assert_eq!(ukrainian_confidence(text), None, "{text}");
        }
    }

    #[test]
    fn says_nothing_about_a_few_words() {
        assert_eq!(ukrainian_confidence("Біла хата"), None);
        assert_eq!(ukrainian_confidence(""), None);
    }
}
