//! Spaces. After `SlovakSpacing` and `SlovakNumberUnit` of sk-spell/harper-sk (Apache-2.0).
//!
//! - `UkrainianSpacing`: two spaces between words, a space before `,` `.` `;` `!` `?`, and no space
//!   after a comma between two words;
//! - `UkrainianNumberUnit`: a unit written against its number (`5км` → `5 км`). The percent sign is
//!   left alone: both `11%` and `11 %` are in use.

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span};

use super::common::{lint, replace};
use crate::messages::MessageLanguage;

fn is_space(c: char) -> bool {
    c == ' ' || c == '\u{a0}'
}

pub struct UkrainianSpacing {
    language: MessageLanguage,
}

impl UkrainianSpacing {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }

    /// The lint for the run of spaces `start..end`, which has text on both sides.
    fn check_run(&self, source: &[char], start: usize, end: usize) -> Option<Lint> {
        if end - start >= 2 {
            let message = self
                .language
                .pick("Досить одного пробілу.", "Use one space between words.");
            return Some(lint(
                Span::new(start, end),
                LintKind::Formatting,
                message.to_owned(),
                vec![replace(" ")],
            ));
        }
        let mark = source[end];
        // `.5`, `:)`, `...` and `.NET` are something else.
        let ends_clause = source
            .get(end + 1)
            .is_none_or(|n| n.is_whitespace() || (mark != '.' && n.is_alphabetic()));
        (matches!(mark, ',' | ';' | '!' | '?' | '.')
            && source[start - 1].is_alphabetic()
            && ends_clause)
            .then(|| {
                let message = match self.language {
                    MessageLanguage::Ukrainian => format!("Перед «{mark}» пробіл не ставлять."),
                    MessageLanguage::English => format!("No space before “{mark}”."),
                };
                lint(
                    Span::new(start, end),
                    LintKind::Formatting,
                    message,
                    vec![Suggestion::Remove],
                )
            })
    }
}

impl Linter for UkrainianSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for i in 1..source.len() {
            if is_space(source[i]) && !source[i - 1].is_whitespace() {
                let end = i + source[i..].iter().take_while(|c| is_space(**c)).count();
                if source.get(end).is_some_and(|c| !c.is_whitespace()) {
                    lints.extend(self.check_run(source, i, end));
                }
            }
            if source[i] == ','
                && source[i - 1].is_alphabetic()
                && source.get(i + 1).is_some_and(|n| n.is_alphabetic())
            {
                let message = self.language.pick(
                    "Після коми ставлять пробіл.",
                    "Put a space after the comma.",
                );
                lints.push(lint(
                    Span::new(i, i + 1),
                    LintKind::Formatting,
                    message.to_owned(),
                    vec![replace(", ")],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Шукає подвійні пробіли, пробіл перед розділовим знаком і пропущений пробіл після коми.",
            "Finds double spaces, a space before punctuation and a missing space after a comma.",
        )
    }
}

/// Also written with Latin letters now and then.
const UNITS: &[&str] = &[
    "°C",
    "°С",
    "°F",
    "мм",
    "см",
    "дм",
    "км",
    "мг",
    "кг",
    "мл",
    "га",
    "МБ",
    "ГБ",
    "ТБ",
    "Гц",
    "кГц",
    "МГц",
    "ГГц",
    "кВт",
    "МВт",
    "ГВт",
    "км/год",
    "м²",
    "м³",
    "км²",
    "грн",
    "тис",
    "млн",
    "млрд",
    "mm",
    "cm",
    "km",
    "mg",
    "kg",
    "ml",
    "MB",
    "GB",
    "TB",
    "Hz",
    "MHz",
    "GHz",
    "kW",
    "MW",
];

pub struct UkrainianNumberUnit {
    language: MessageLanguage,
}

impl UkrainianNumberUnit {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

/// The length of the unit at the start of `rest`, if a unit and nothing more stands there.
fn unit_length(rest: &[char]) -> Option<usize> {
    UNITS
        .iter()
        .filter(|unit| {
            rest.iter()
                .copied()
                .take(unit.chars().count())
                .eq(unit.chars())
        })
        .map(|unit| unit.chars().count())
        .filter(|&n| {
            rest.get(n)
                .is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '/' | '²' | '³'))
        })
        .max()
}

impl Linter for UkrainianNumberUnit {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for i in 0..source.len() {
            if !source[i].is_ascii_digit() {
                continue;
            }
            let Some(length) = unit_length(&source[i + 1..]) else {
                continue;
            };
            let start = source[..i]
                .iter()
                .rposition(|c| !c.is_ascii_digit() && !matches!(c, ',' | '.'))
                .map_or(0, |p| p + 1);
            // `А4мм`, `С-5км`: part of a code or a name.
            if start > 0 && (source[start - 1].is_alphanumeric() || source[start - 1] == '-') {
                continue;
            }
            let number: String = source[start..=i].iter().collect();
            let unit: String = source[i + 1..=i + length].iter().collect();
            let fixed = format!("{number} {unit}");
            let message = match self.language {
                MessageLanguage::Ukrainian => {
                    format!("Між числом і одиницею ставлять пробіл: «{fixed}».")
                }
                MessageLanguage::English => {
                    format!("Put a space between a number and its unit: “{fixed}”.")
                }
            };
            lints.push(lint(
                Span::new(start, i + 1 + length),
                LintKind::Formatting,
                message,
                vec![replace(&fixed)],
            ));
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Шукає одиниці, написані разом із числом, як-от «5км».",
            "Finds units written against their number, such as “5км”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::linting::testing::{assert_clean, assert_fix};

    #[test]
    fn spacing() {
        let rule = "UkrainianSpacing";
        assert_fix(rule, "Усе  гаразд.", "Усе гаразд.");
        assert_fix(rule, "Усе гаразд , так ?", "Усе гаразд, так?");
        assert_fix(rule, "Яблука,груші й хліб.", "Яблука, груші й хліб.");
        assert_clean(rule, "Список:\n  з .NET, 3,5 і так ...");
    }

    #[test]
    fn units() {
        let rule = "UkrainianNumberUnit";
        assert_fix(rule, "Ще 5км.", "Ще 5 км.");
        assert_fix(rule, "Надворі 21,5°C.", "Надворі 21,5 °C.");
        assert_fix(rule, "Коштує 250грн.", "Коштує 250 грн.");
        assert_clean(rule, "Ще 5 км, 11%, забіг-5км і А4см.");
    }
}
