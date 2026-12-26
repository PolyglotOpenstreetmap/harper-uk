//! Ukrainian linters.

mod alphabet;
mod calendar;
mod common;
mod comparison;
mod hyphen;
mod phrases;
mod prepositions;
mod repeated_word;
mod sentence_start;
mod spacing;
mod spell_check;
mod verbs;

use std::sync::Arc;

use harper_core::linting::{Lint, LintGroup};

use common::{Context, Run, RunRule};
use phrases::{PHRASES, PhraseRule};

use crate::messages::MessageLanguage;
use crate::spell::Lexicon;

type Check = fn(&Context, &Run) -> Vec<Lint>;

/// The rules that look at one [`Run`] at a time: `(name, check, description in Ukrainian, in
/// English)`.
const RUN_RULES: &[(&str, Check, &str, &str)] = &[
    (
        "UkrainianApostrophe",
        alphabet::check_apostrophe,
        "Шукає інші знаки замість апострофа, як-от «п`ять».",
        "Finds other marks in place of the apostrophe, such as “п`ять”.",
    ),
    (
        "UkrainianTakePart",
        verbs::check_take_part,
        "Шукає «приймати участь», «приймати до уваги» й «приймати міри».",
        "Finds “приймати участь”, “приймати до уваги” and “приймати міри”.",
    ),
    (
        "UkrainianThanks",
        verbs::check_thanks,
        "Шукає «дякую вас» замість «дякую вам».",
        "Finds “дякую вас” in place of “дякую вам”.",
    ),
    (
        "UkrainianToBe",
        verbs::check_to_be,
        "Шукає «являється» замість «є».",
        "Finds “являється” in place of “є”.",
    ),
    (
        "UkrainianComparison",
        comparison::check,
        "Шукає «самий кращий» і «більш кращий».",
        "Finds “самий кращий” and “більш кращий”.",
    ),
    (
        "UkrainianDuring",
        prepositions::check_during,
        "Шукає «на протязі року» замість «протягом року».",
        "Finds “на протязі року” in place of “протягом року”.",
    ),
    (
        "UkrainianAccordingTo",
        prepositions::check_according_to,
        "Шукає «згідно закону» замість «згідно з законом».",
        "Finds “згідно закону” in place of “згідно з законом”.",
    ),
    (
        "UkrainianHyphen",
        hyphen::check,
        "Шукає слова без потрібного дефіса, як-от «будь який».",
        "Finds words that lack their hyphen, such as “будь який”.",
    ),
    (
        "UkrainianCalendar",
        calendar::check,
        "Шукає місяці й дні тижня з великої літери.",
        "Finds months and days with a capital letter.",
    ),
    (
        "UkrainianRepeatedWord",
        repeated_word::check,
        "Шукає короткі слова, випадково написані двічі, як-от «на на».",
        "Finds small words typed twice by accident, such as “на на”.",
    ),
];

/// Every Ukrainian linter, all enabled, checking words against `lexicon` and writing its
/// messages in `language`.
pub fn new_curated_ukrainian(lexicon: Arc<Lexicon>, language: MessageLanguage) -> LintGroup {
    let context = Context {
        language,
        lexicon: lexicon.clone(),
    };
    let mut group = LintGroup::empty();
    for &(name, check, ukrainian, english) in RUN_RULES {
        let description = language.pick(ukrainian, english);
        group.add(
            name,
            RunRule {
                context: context.clone(),
                check,
                description,
            },
        );
    }
    for phrase in PHRASES {
        group.add(phrase.name, PhraseRule::new(phrase, context.clone()));
    }
    group.add(
        "UkrainianSpellCheck",
        spell_check::UkrainianSpellCheck::new(context.clone()),
    );
    group.add(
        "UkrainianMixedAlphabet",
        alphabet::UkrainianMixedAlphabet(context),
    );
    group.add("UkrainianSpacing", spacing::UkrainianSpacing::new(language));
    group.add(
        "UkrainianNumberUnit",
        spacing::UkrainianNumberUnit::new(language),
    );
    group.add(
        "UkrainianSentenceStart",
        sentence_start::UkrainianSentenceStart::new(lexicon, language),
    );
    group.set_all_rules_to(Some(true));
    group
}

/// The themes the rules are listed under in a host's settings: `(label, description, rules)`.
/// Ukrainian, because the host asks for them before it says which language its interface uses.
pub fn rule_groups() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    vec![
        (
            "Правопис",
            "Слова, яких немає в словнику, дефіси, апострофи та латинські літери.",
            vec![
                "UkrainianSpellCheck",
                "UkrainianMixedAlphabet",
                "UkrainianApostrophe",
                "UkrainianHyphen",
            ],
        ),
        (
            "Граматика",
            "Дієслова, прийменники та ступені порівняння.",
            vec![
                "UkrainianTakePart",
                "UkrainianThanks",
                "UkrainianToBe",
                "UkrainianComparison",
                "UkrainianDuring",
                "UkrainianAccordingTo",
            ],
        ),
        (
            "Сталі вислови",
            "Вислови, які часто вживають неправильно, переважно кальки з російської.",
            PHRASES.iter().map(|p| p.name).collect(),
        ),
        (
            "Пробіли й великі літери",
            "Пробіли, повторені слова, одиниці, місяці та початок речення.",
            vec![
                "UkrainianSpacing",
                "UkrainianNumberUnit",
                "UkrainianRepeatedWord",
                "UkrainianSentenceStart",
                "UkrainianCalendar",
            ],
        ),
    ]
}

/// The names the rules are listed under in a host's settings, `(rule, label)`.
pub fn rule_labels() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("UkrainianSpellCheck", "Орфографічні помилки"),
        ("UkrainianMixedAlphabet", "Латинські літери в словах"),
        ("UkrainianApostrophe", "Знак апострофа"),
        ("UkrainianHyphen", "Дефіс"),
        ("UkrainianTakePart", "«Брати участь»"),
        ("UkrainianThanks", "«Дякую вам»"),
        ("UkrainianToBe", "«Є» замість «являється»"),
        ("UkrainianComparison", "«Найкращий» замість «самий кращий»"),
        ("UkrainianDuring", "«Протягом» замість «на протязі»"),
        ("UkrainianAccordingTo", "«Згідно з»"),
        ("UkrainianSpacing", "Пробіли й розділові знаки"),
        ("UkrainianNumberUnit", "Пробіл між числом і одиницею"),
        ("UkrainianRepeatedWord", "Повторені слова"),
        ("UkrainianSentenceStart", "Велика літера на початку речення"),
        ("UkrainianCalendar", "Місяці й дні з малої літери"),
    ]
    .into_iter()
    .chain(PHRASES.iter().map(|p| (p.name, p.label)))
}

#[cfg(test)]
mod testing {
    use std::sync::Arc;

    use harper_core::Document;
    use harper_core::linting::{Lint, Linter};
    use harper_core::spell::MutableDictionary;

    use super::new_curated_ukrainian;
    use crate::messages::MessageLanguage;
    use crate::parsers::PlainUkrainian;
    use crate::spell::Lexicon;

    /// What the rule `rule` alone finds.
    fn lints(rule: &str, text: &str) -> Vec<Lint> {
        let mut group =
            new_curated_ukrainian(Arc::new(Lexicon::default()), MessageLanguage::Ukrainian);
        assert!(group.contains_key(rule), "no rule {rule}");
        group.set_all_rules_to(Some(false));
        group.config.set_rule_enabled(rule, true);
        group.lint(&Document::new(
            text,
            &PlainUkrainian,
            &MutableDictionary::new(),
        ))
    }

    /// Applying the first suggestion of every lint in `text` gives `expected`.
    #[track_caller]
    pub fn assert_fix(rule: &str, text: &str, expected: &str) {
        let mut lints = lints(rule, text);
        assert!(!lints.is_empty(), "nothing found in: {text}");
        lints.sort_by_key(|l| std::cmp::Reverse(l.span.start));
        let mut fixed: Vec<char> = text.chars().collect();
        for lint in &lints {
            lint.suggestions[0].apply(lint.span, &mut fixed);
        }
        assert_eq!(fixed.iter().collect::<String>(), expected);
    }

    #[track_caller]
    pub fn assert_clean(rule: &str, text: &str) {
        let found: Vec<String> = lints(rule, text).into_iter().map(|l| l.message).collect();
        assert!(found.is_empty(), "{text}: {found:?}");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use super::{new_curated_ukrainian, rule_groups, rule_labels};
    use crate::messages::MessageLanguage;
    use crate::spell::Lexicon;

    #[test]
    fn every_rule_has_one_group_one_label_and_a_description() {
        for language in [MessageLanguage::Ukrainian, MessageLanguage::English] {
            let group = new_curated_ukrainian(Arc::new(Lexicon::default()), language);
            let rules: BTreeSet<&str> = group.iter_keys().collect();
            let grouped: Vec<&str> = rule_groups().into_iter().flat_map(|g| g.2).collect();
            assert_eq!(grouped.len(), rules.len());
            assert_eq!(grouped.into_iter().collect::<BTreeSet<_>>(), rules);
            assert_eq!(rule_labels().count(), rules.len());
            assert_eq!(rule_labels().map(|l| l.0).collect::<BTreeSet<_>>(), rules);
            assert!(group.all_descriptions().values().all(|d| !d.is_empty()));
        }
    }
}
