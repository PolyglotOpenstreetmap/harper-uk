//! `UkrainianComparison`: *самий кращий* for *найкращий*, and *більш кращий*, which compares
//! twice.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

/// *Самі* and *сама* are left out: they also mean *alone* (*самі старші діти*), and *саме* means
/// *exactly* (*саме краще*).
const MOST: &[&str] = &[
    "самий",
    "самого",
    "самому",
    "самим",
    "самої",
    "самій",
    "саму",
    "самою",
    "самих",
    "самими",
];

/// *Кращий*, *вужчого*, *сильніше*: does `word` compare?
fn is_comparative(context: &Context, word: &str) -> bool {
    const ENDINGS: &[&str] = &[
        "ий", "ого", "ому", "им", "а", "ої", "ій", "у", "ою", "е", "і", "их", "ими",
    ];
    ENDINGS.iter().any(|ending| {
        word.strip_suffix(ending)
            .is_some_and(|stem| stem.ends_with(['ш', 'щ', 'ч']))
    }) && !["перш", "інш"].iter().any(|w| word.starts_with(w))
        && context.lexicon.has(word)
        && context.lexicon.has(&format!("най{word}"))
}

pub fn check(context: &Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len().saturating_sub(1))
        .filter_map(|at| {
            let next = run.text(at + 1);
            // `той самий старший брат`: the same one.
            let the_same = ["т", "ц", "так", "один", "одн"]
                .iter()
                .any(|start| run.text_before(at).starts_with(start));
            let (fixed, why) = if MOST.contains(&run.text(at)) && !the_same {
                let fixed = match next.starts_with("най") && context.lexicon.has(next) {
                    true => next.to_owned(),
                    false if is_comparative(context, next) => format!("най{next}"),
                    false => return None,
                };
                let why = (
                    "Найвищий ступінь утворюють за допомогою «най-»",
                    "The superlative is made with “най-”",
                );
                (fixed, why)
            } else if run.text(at) == "більш" && is_comparative(context, next) {
                let why = (
                    "Це слово вже означає порівняння, «більш» зайве",
                    "This word compares already, so “більш” is not needed",
                );
                (next.to_owned(), why)
            } else {
                return None;
            };
            Some(run.fix(at, 2, &fixed, LintKind::Grammar, context.say(why, &fixed)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn comparison() {
        let rule = "UkrainianComparison";
        for (wrong, right) in [
            ("Самий кращий друг.", "Найкращий друг."),
            ("Купив самого більшого кавуна.", "Купив найбільшого кавуна."),
            ("Він самий найсильніший.", "Він найсильніший."),
            ("Це більш кращий варіант.", "Це кращий варіант."),
            ("Їдьте більш повільніше.", "Їдьте повільніше."),
        ] {
            assert_fix(rule, wrong, right);
        }
        for text in [
            "Той самий старший брат.",
            "Самий початок і самий перший день.",
            "Саме краще рішення перемогло.",
            "Самі старші діти пішли далі.",
            "Більш сильний і більш інший.",
            "Більш наше, ніж ваше.",
        ] {
            assert_clean(rule, text);
        }
    }
}
