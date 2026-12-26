//! `UkrainianCalendar`: months and days are written small. Only full dates (*12 Березня 2004*)
//! and *у Понеділок* are checked, because holidays keep their capital (*8 Березня*).

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run, Word, lint, replace};

const MONTHS: &[&str] = &[
    "січня",
    "лютого",
    "березня",
    "квітня",
    "травня",
    "червня",
    "липня",
    "серпня",
    "вересня",
    "жовтня",
    "листопада",
    "грудня",
];

const DAYS: &[&str] = &[
    "понеділок",
    "вівторок",
    "середу",
    "четвер",
    "п'ятницю",
    "суботу",
    "неділю",
];

/// One capital, and not all of them.
fn is_titled(word: &Word) -> bool {
    word.is_capitalized() && word.written.chars().skip(1).all(|c| !c.is_uppercase())
}

pub fn check(context: &Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| is_titled(&run.words[at]))
        .filter(|&at| {
            let (before, next) = (&run.words[at - 1], run.words.get(at + 1));
            let in_a_date =
                before.is_digits() && next.is_some_and(|y| y.is_digits() && y.text.len() == 4);
            let on_a_day = ["у", "в"].contains(&before.written.as_str())
                && !next.is_some_and(Word::is_capitalized);
            (in_a_date && MONTHS.contains(&run.text(at)))
                || (on_a_day && DAYS.contains(&run.text(at)))
        })
        .map(|at| {
            let word = &run.words[at];
            let why = context.say(
                (
                    "Місяці й дні тижня пишуться з малої літери",
                    "Months and days are written with a small letter",
                ),
                &word.text,
            );
            lint(
                word.span,
                LintKind::Capitalization,
                why,
                vec![replace(&word.text)],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn months_and_days() {
        let rule = "UkrainianCalendar";
        assert_fix(
            rule,
            "Це було 12 Березня 2004 року.",
            "Це було 12 березня 2004 року.",
        );
        assert_fix(rule, "Зустрінемося у Вівторок.", "Зустрінемося у вівторок.");
        for text in [
            "Це було 12 березня 2004 року.",
            "Вітаю з 8 Березня.",
            "Вулиця 24 Серпня.",
            "Понеділок — день важкий.",
            "ЗБОРИ У ВІВТОРОК",
        ] {
            assert_clean(rule, text);
        }
    }
}
