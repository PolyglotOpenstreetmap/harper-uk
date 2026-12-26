//! `UkrainianHyphen`: words that need a hyphen: *будь який*, *що небудь*, *по українськи*.

use harper_core::linting::{Lint, LintKind};

use super::common::{Context, Run};

/// Always written with hyphens.
const FIXED: &[&str] = &[
    "більш-менш",
    "віч-на-віч",
    "все-таки",
    "всього-на-всього",
    "давним-давно",
    "де-не-де",
    "коли-не-коли",
    "пліч-о-пліч",
    "усього-на-всього",
];

const PRONOUNS: &[&str] = &[
    "хто",
    "кого",
    "кому",
    "ким",
    "що",
    "чого",
    "чому",
    "чим",
    "як",
    "де",
    "коли",
    "куди",
    "звідки",
    "який",
    "яка",
    "яке",
    "які",
    "якого",
    "якої",
    "якому",
    "якій",
    "яку",
    "яким",
    "якою",
    "яких",
    "якими",
    "чий",
];

/// How many words from `at` on want hyphens between them, or 0.
fn count(context: &Context, run: &Run, at: usize) -> usize {
    let (word, next) = (run.text(at), run.text(at + 1));
    if let Some(fixed) = FIXED.iter().find(|w| run.reads(at, &w.replace('-', " "))) {
        return fixed.split('-').count();
    }
    // The phrase is all there is before a comma: `По перше, …`, `…, по моєму, …`.
    let aside = at == 0 && run.words.len() == 2 && run.after == Some(',');
    let joins = match word {
        "по" => {
            next.ends_with("ськи") || next.ends_with("цьки") || {
                let ordinals = ["перше", "друге", "третє", "четверте", "п'яте"];
                let owners = ["моєму", "твоєму", "нашому", "вашому"];
                aside && (ordinals.contains(&next) || owners.contains(&next))
            }
        }
        // `не будь який`, `будь яким хочеш`: be such.
        "будь" => {
            let wish = ["ти", "є", "хочеш", "був", "була"].contains(&run.text(at + 2));
            (next.starts_with("як") && next != "як" || next == "коли")
                && PRONOUNS.contains(&next)
                && run.text_before(at) != "не"
                && !wish
        }
        _ => next == "небудь" && PRONOUNS.contains(&word),
    };
    if joins && context.lexicon.has(&format!("{word}-{next}")) {
        2
    } else {
        0
    }
}

pub fn check(context: &Context, run: &Run) -> Vec<Lint> {
    (0..run.words.len())
        .filter_map(|at| {
            let count = count(context, run, at);
            if count == 0 {
                return None;
            }
            let words: Vec<&str> = (at..at + count).map(|i| run.text(i)).collect();
            let fixed = words.join("-");
            let why = context.say(("Тут потрібен дефіс", "A hyphen is needed here"), &fixed);
            Some(run.fix(at, count, &fixed, LintKind::Punctuation, why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::FIXED;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::spell::Lexicon;

    #[test]
    fn hyphens() {
        let rule = "UkrainianHyphen";
        for (wrong, right) in [
            ("Візьми будь яку книгу.", "Візьми будь-яку книгу."),
            ("Чи є що небудь нове?", "Чи є що-небудь нове?"),
            ("Кажи по українськи.", "Кажи по-українськи."),
            ("По перше, пізно.", "По-перше, пізно."),
            ("Він, по моєму, правий.", "Він, по-моєму, правий."),
            ("Все таки він прийшов.", "Все-таки він прийшов."),
            ("Сиділи пліч о пліч.", "Сиділи пліч-о-пліч."),
        ] {
            assert_fix(rule, wrong, right);
        }
        for text in [
            "Візьми будь-яку книгу.",
            "Не будь яким був батько.",
            "Будь яким хочеш.",
            "Будь як дома.",
            "Провів рукою по моєму волоссю.",
            "По перше число, потім по друге.",
            "Його все не було.",
        ] {
            assert_clean(rule, text);
        }
    }

    #[test]
    fn the_fixed_ones_are_words() {
        for word in FIXED {
            assert!(Lexicon::default().has(word), "{word}");
        }
    }
}
