//! `UkrainianRepeatedWord`: a small word typed twice (*на на*). Only words that never follow
//! themselves in a correct sentence; *та та*, *що що* and *так так* do.

use harper_core::Span;
use harper_core::linting::{Lint, LintKind, Suggestion};

use super::common::{Context, Run, lint};
use crate::messages::MessageLanguage;

const WORDS: &[&str] = &[
    "і",
    "в",
    "у",
    "з",
    "із",
    "на",
    "до",
    "від",
    "для",
    "про",
    "під",
    "при",
    "без",
    "після",
    "через",
    "по",
    "але",
    "або",
    "чи",
    "щоб",
    "якщо",
    "який",
    "яка",
    "яке",
    "які",
    "є",
    "був",
    "була",
    "було",
    "були",
];

pub fn check(context: &Context, run: &Run) -> Vec<Lint> {
    (1..run.words.len())
        .filter(|&at| {
            let (first, second) = (&run.words[at - 1], &run.words[at]);
            // `в В. Коваля`: the second one starts a name.
            WORDS.contains(&first.text.as_str()) && second.written == first.text
        })
        .map(|at| {
            let word = run.text(at);
            let why = match context.language {
                MessageLanguage::Ukrainian => format!("Слово «{word}» повторено."),
                MessageLanguage::English => format!("“{word}” is written twice."),
            };
            let span = Span::new(run.words[at - 1].span.end, run.words[at].span.end);
            lint(span, LintKind::Repetition, why, vec![Suggestion::Remove])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn repeated_words() {
        let rule = "UkrainianRepeatedWord";
        assert_fix(rule, "Книга лежить на на столі.", "Книга лежить на столі.");
        assert_fix(rule, "В в хаті тепло.", "В хаті тепло.");
        for text in [
            "Та та людина вже пішла.",
            "Він був, був і пішов.",
            "Живе в В. Коваля.",
            "Так так, ледве-ледве.",
        ] {
            assert_clean(rule, text);
        }
    }
}
