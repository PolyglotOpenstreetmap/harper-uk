//! Verbs and what goes with them.
//!
//! - `UkrainianTakePart`: *приймати участь* for *брати участь*, and the same with *до уваги* and
//!   *заходи*;
//! - `UkrainianThanks`: *дякую вас* for *дякую вам*;
//! - `UkrainianToBe`: *він являється членом* for *він є членом*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

/// `(wrong verb, with "участь" and "до уваги", with "заходів")`.
const VERBS: &[(&str, &str, &str)] = &[
    ("приймати", "брати", "вживати"),
    ("приймаю", "беру", "вживаю"),
    ("приймаєш", "береш", "вживаєш"),
    ("приймає", "бере", "вживає"),
    ("приймаємо", "беремо", "вживаємо"),
    ("приймаєте", "берете", "вживаєте"),
    ("приймають", "беруть", "вживають"),
    ("приймав", "брав", "вживав"),
    ("приймала", "брала", "вживала"),
    ("приймало", "брало", "вживало"),
    ("приймали", "брали", "вживали"),
    ("приймаючи", "беручи", "вживаючи"),
    ("приймай", "бери", "вживай"),
    ("приймайте", "беріть", "вживайте"),
    ("приймаймо", "берімо", "вживаймо"),
    ("прийняти", "взяти", "вжити"),
    ("прийму", "візьму", "вживу"),
    ("приймеш", "візьмеш", "вживеш"),
    ("прийме", "візьме", "вживе"),
    ("приймемо", "візьмемо", "вживемо"),
    ("приймете", "візьмете", "вживете"),
    ("приймуть", "візьмуть", "вживуть"),
    ("прийняв", "взяв", "вжив"),
    ("прийняла", "взяла", "вжила"),
    ("прийняло", "взяло", "вжило"),
    ("прийняли", "взяли", "вжили"),
    ("прийнявши", "взявши", "вживши"),
    ("прийміть", "візьміть", "вживіть"),
];

pub fn check_take_part(context: &Context, run: &Run) -> Vec<Lint> {
    let why = |right: &str| {
        context.say(
            (
                "З цим словом «приймати» не вживають; правильно",
                "“Приймати” does not go with this word; it is",
            ),
            right,
        )
    };
    (0..run.words.len())
        .filter_map(|at| {
            let (_, take, measures) = VERBS.iter().find(|v| v.0 == run.text(at))?;
            // `приймали активну участь`, `участь приймали`.
            let part = run.text(at + 1) == "участь"
                || (run.text(at + 2) == "участь" && run.text(at + 1).ends_with("ну"))
                || run.text_before(at) == "участь";
            if part || run.reads(at + 1, "до уваги") {
                Some(run.fix(at, 1, take, LintKind::WordChoice, why(take)))
            } else if ["міри", "заходи"].contains(&run.text(at + 1)) {
                let fixed = format!("{measures} заходів");
                Some(run.fix(at, 2, &fixed, LintKind::WordChoice, why(&fixed)))
            } else {
                None
            }
        })
        .collect()
}

pub fn check_thanks(context: &Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| {
            [
                "дякую",
                "дякуємо",
                "дякував",
                "дякувала",
                "дякували",
                "дякувати",
                "подякувати",
            ]
            .contains(&run.text(at - 1))
        })
        .filter_map(|at| {
            let right = match run.text(at) {
                "вас" => "вам",
                "тебе" => "тобі",
                _ => return None,
            };
            let why = context.say(
                (
                    "Дякують кому, а не кого",
                    "The one who is thanked is in the dative",
                ),
                right,
            );
            Some(run.fix(at, 1, right, LintKind::Grammar, why))
        })
        .collect()
}

/// Has `word` an ending of the instrumental: *членом*, *причиною*, *одним*?
fn is_instrumental(word: &str) -> bool {
    word.chars().count() > 3
        && [
            "ом", "ем", "єм", "ою", "ею", "єю", "им", "ім", "ими", "іми", "ами", "ями",
        ]
        .iter()
        .any(|ending| word.ends_with(ending))
}

pub fn check_to_be(context: &Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| ["являється", "являються"].contains(&run.text(at)))
        // `Він являється їй привидом`: here it means that he appears.
        .filter(|&at| is_instrumental(run.text(at + 1)))
        .filter(|&at| {
            !["мені", "тобі", "йому", "їй", "нам", "вам", "їм"].contains(&run.text_before(at))
        })
        .map(|at| {
            let why = context.say(
                (
                    "«Являтися» означає «з’являтися»; тут потрібне",
                    "“Являтися” means to appear; here it is",
                ),
                "є",
            );
            run.fix(at, 1, "є", LintKind::WordChoice, why)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::VERBS;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::spell::Lexicon;
    use crate::spell::words::is_correct;

    #[test]
    fn take_part() {
        let rule = "UkrainianTakePart";
        for (wrong, right) in [
            (
                "Він приймає участь у змаганні.",
                "Він бере участь у змаганні.",
            ),
            ("Прийняли активну участь.", "Взяли активну участь."),
            ("Участь приймали всі.", "Участь брали всі."),
            ("Треба приймати до уваги все.", "Треба брати до уваги все."),
            ("Уряд прийняв міри.", "Уряд вжив заходів."),
        ] {
            assert_fix(rule, wrong, right);
        }
        for text in [
            "Він бере участь у змаганні.",
            "Приймати гостей і приймати закони.",
            "Прийняли закон про участь громадян.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn the_forms_are_words() {
        let lexicon = Lexicon::default();
        for word in VERBS.iter().flat_map(|v| [v.0, v.1, v.2]) {
            assert!(is_correct(&lexicon, word), "{word}");
        }
    }

    #[test]
    fn thanks() {
        let rule = "UkrainianThanks";
        assert_fix(rule, "Дякую вас за допомогу.", "Дякую вам за допомогу.");
        assert_fix(rule, "Хочу подякувати тебе.", "Хочу подякувати тобі.");
        for text in [
            "Дякую вам, я вас чую.",
            "Дякую, вас чути.",
            "Дякую його батькам.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn to_be() {
        let rule = "UkrainianToBe";
        assert_fix(rule, "Він являється членом партії.", "Він є членом партії.");
        assert_fix(rule, "Це являється причиною.", "Це є причиною.");
        for text in [
            "Він є членом партії.",
            "Привид являється вночі.",
            "Він являється мені уві сні.",
            "Їй являється ангелом.",
        ] {
            assert_clean(rule, text);
        }
    }
}
