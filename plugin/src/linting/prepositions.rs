//! - `UkrainianDuring`: *на протязі року* for *протягом року*. *На протязі* means in a draught.
//! - `UkrainianAccordingTo`: *згідно закону* for *згідно з законом* or *відповідно до закону*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

/// Stretches of time in the genitive.
const TIMES: &[&str] = &[
    "вечора",
    "війни",
    "весни",
    "години",
    "годин",
    "десятиліть",
    "десятиліття",
    "дня",
    "днів",
    "доби",
    "життя",
    "зими",
    "історії",
    "кварталу",
    "літа",
    "місяця",
    "місяців",
    "ночі",
    "осені",
    "періоду",
    "ранку",
    "року",
    "років",
    "сезону",
    "секунд",
    "століть",
    "століття",
    "тижня",
    "тижнів",
    "хвилин",
    "хвилини",
    "часу",
];

pub fn check_during(context: &Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| run.reads(at, "на протязі"))
        // `на протязі останніх десяти років`.
        .filter(|&at| (at + 2..at + 6).any(|i| TIMES.contains(&run.text(i))))
        .map(|at| {
            let why = context.say(
                (
                    "«На протязі» — це там, де протяг; про час кажуть",
                    "“На протязі” means in a draught; for time it is",
                ),
                "протягом",
            );
            run.fix(at, 2, "протягом", LintKind::WordChoice, why)
        })
        .collect()
}

/// What often follows *згідно*, in the genitive.
const RULES: &[&str] = &[
    "вимог",
    "графіка",
    "графіку",
    "даних",
    "договору",
    "законів",
    "закону",
    "законодавства",
    "звіту",
    "інструкції",
    "конституції",
    "наказу",
    "норм",
    "плану",
    "положень",
    "положення",
    "порядку",
    "постанови",
    "правил",
    "програми",
    "рекомендацій",
    "рішення",
    "розкладу",
    "розпорядження",
    "статистики",
    "статті",
    "статуту",
    "стандартів",
    "указу",
    "умов",
    "угоди",
];

pub fn check_according_to(context: &Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter(|&at| run.text(at) == "згідно")
        .filter(|&at| {
            let next = run.text(at + 1);
            // `згідно чинного законодавства`, `згідно нових правил`.
            let attribute = ["ого", "ої", "их"].iter().any(|e| next.ends_with(e));
            RULES.contains(&next) || (attribute && RULES.contains(&run.text(at + 2)))
        })
        .map(|at| {
            let fixed = "відповідно до";
            let why = context.say(
                (
                    "«Згідно» вимагає прийменника «з» і орудного відмінка; з родовим кажуть",
                    "“Згідно” needs “з” and the instrumental; with the genitive it is",
                ),
                fixed,
            );
            run.fix(at, 1, fixed, LintKind::Grammar, why)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn during() {
        let rule = "UkrainianDuring";
        assert_fix(
            rule,
            "На протязі року він хворів.",
            "Протягом року він хворів.",
        );
        assert_fix(
            rule,
            "Працював на протязі останніх десяти років.",
            "Працював протягом останніх десяти років.",
        );
        for text in [
            "Не стій на протязі.",
            "Сидів на протязі цілий день.",
            "Протягом року.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn according_to() {
        let rule = "UkrainianAccordingTo";
        assert_fix(
            rule,
            "Згідно закону це так.",
            "Відповідно до закону це так.",
        );
        assert_fix(
            rule,
            "Діє згідно чинного законодавства.",
            "Діє відповідно до чинного законодавства.",
        );
        for text in [
            "Згідно з законом це так.",
            "Згідно із чинним законодавством.",
            "Діяли згідно, без суперечок.",
        ] {
            assert_clean(rule, text);
        }
    }
}
