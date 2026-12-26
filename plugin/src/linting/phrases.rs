//! Fixed expressions, each a rule of its own, where a few words in a row are always wrong.
//!
//! In the sister projects these are Weir rules. The lexer of Weir knows Latin letters only, so
//! here they are a table.

use harper_core::Document;
use harper_core::linting::{Lint, LintKind, Linter};

use super::common::{Context, runs};

pub struct Phrase {
    pub name: &'static str,
    /// Its name in the settings of a host.
    pub label: &'static str,
    /// `(wrong, right)`, in lowercase.
    pub fixes: &'static [(&'static str, &'static str)],
    why: (&'static str, &'static str),
    /// A right sentence that looks a bit like the wrong one.
    #[cfg(test)]
    clean: &'static str,
}

macro_rules! phrases {
    ($($name:literal, $label:literal, $fixes:expr, $uk:literal, $en:literal, $clean:literal;)*) => {
        &[$(Phrase {
            name: $name,
            label: $label,
            fixes: &$fixes,
            why: ($uk, $en),
            #[cfg(test)]
            clean: $clean,
        }),*]
    };
}

pub const PHRASES: &[Phrase] = phrases![
    "BudLaska", "Будь ласка",
        [("будь-ласка", "будь ласка"), ("будь-ласочка", "будь ласочка")],
        "«Будь ласка» пишеться без дефіса", "“Будь ласка” has no hyphen",
        "Зачекайте, будь ласка.";
    "Dosi", "«Досі» замість «до цих пір»",
        [("до цих пір", "досі"), ("до сих пір поки", "доти, поки"), ("до сих пір", "досі"), ("з тих пір", "відтоді"),
         ("з цих пір", "відтепер")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Він досі не прийшов.";
    "NavriadChy", "Навряд чи",
        [("на вряд чи", "навряд чи")],
        "Слово «навряд» пишеться разом", "“Навряд” is one word",
        "Навряд чи він прийде.";
    "NezvazhaiuchyNa", "Незважаючи на",
        [("не дивлячись на те", "незважаючи на те"), ("не дивлячись на це", "незважаючи на це"),
         ("не дивлячись на всі", "незважаючи на всі"), ("не дивлячись на усі", "незважаючи на усі"),
         ("недивлячись на", "незважаючи на")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Вийшов, не дивлячись на сестру.";
    "Prynaimni", "Принаймні",
        [("по крайній мірі", "принаймні"), ("по меншій мірі", "щонайменше")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Він великою мірою правий.";
    "PryimennykPo", "«За» й «з» замість «по»",
        [("по адресу", "за адресою"), ("по адресі", "за адресою"),
         ("по бажанню", "за бажанням"), ("по власному бажанню", "за власним бажанням"),
         ("по вихідним", "у вихідні"), ("по замовчуванню", "за замовчуванням"),
         ("по ініціативі", "з ініціативи"), ("по мірі того", "у міру того"),
         ("по помилці", "помилково"), ("по причині", "з причини")],
        "Тут потрібен не прийменник «по»", "The preposition should not be “по” here",
        "Пішов по воду, а потім по вулиці.";
    "StosovnoChohos", "Стосовно",
        [("по відношенню до", "стосовно")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Це змінило його ставлення до праці.";
    "VidpovidnoDo", "Відповідно до",
        [("згідно до", "відповідно до"), ("у відповідності до", "відповідно до"),
         ("в відповідності до", "відповідно до")],
        "Кажуть «згідно з» або «відповідно до»", "It is “згідно з” or “відповідно до”",
        "Згідно з планом і відповідно до закону.";
    "VseOdno", "Все одно",
        [("все рівно", "все одно"), ("все-рівно", "все одно"), ("все-одно", "все одно")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Мені все одно.";
    "ZaDopomohoiu", "За допомогою",
        [("при допомозі", "за допомогою")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "За допомогою друга.";
    "ZaVyniatkom", "За винятком",
        [("за виключенням", "за винятком")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Усі, за винятком одного.";
    "ZalezhnoVid", "Залежно від",
        [("в залежності від того", "залежно від того"), ("у залежності від того", "залежно від того"),
         ("в залежності від обставин", "залежно від обставин"),
         ("у залежності від обставин", "залежно від обставин"),
         ("в залежності від ситуації", "залежно від ситуації"),
         ("у залежності від ситуації", "залежно від ситуації")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Країна опинилася в залежності від сусіда.";
    "Zreshtoiu", "Зрештою",
        [("в кінці кінців", "зрештою"), ("у кінці кінців", "зрештою")],
        "Калька з російської; українською", "This is modelled on Russian; Ukrainian has",
        "Він прийшов у кінці дня.";
];

pub struct PhraseRule {
    phrase: &'static Phrase,
    context: Context,
    description: String,
}

impl PhraseRule {
    pub fn new(phrase: &'static Phrase, context: Context) -> Self {
        let (wrong, right) = phrase.fixes[0];
        let description = match context.language.pick("uk", "en") {
            "uk" => format!("Виправляє «{wrong}» на «{right}»."),
            _ => format!("Corrects “{wrong}” to “{right}”."),
        };
        Self {
            phrase,
            context,
            description,
        }
    }
}

impl Linter for PhraseRule {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        runs(document)
            .iter()
            .flat_map(|run| {
                (0..run.words.len()).filter_map(|at| {
                    let (wrong, right) = self
                        .phrase
                        .fixes
                        .iter()
                        .find(|(wrong, _)| run.reads(at, wrong))?;
                    let count = wrong.split(' ').count();
                    let why = self.context.say(self.phrase.why, right);
                    Some(run.fix(at, count, right, LintKind::WordChoice, why))
                })
            })
            .collect()
    }

    fn description(&self) -> &str {
        &self.description
    }
}

#[cfg(test)]
mod tests {
    use super::PHRASES;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::spell::Lexicon;
    use crate::spell::words::{capitalize, is_correct};

    #[test]
    fn phrases() {
        for phrase in PHRASES {
            for (wrong, right) in phrase.fixes {
                let text = |words: &str| format!("Кажуть, що {words} тут.");
                assert_fix(phrase.name, &text(wrong), &text(right));
                let first = |words: &str| format!("{}, так.", capitalize(words));
                assert_fix(phrase.name, &first(wrong), &first(right));
                assert_clean(phrase.name, &text(right));
                assert!(
                    right
                        .replace(',', "")
                        .split(' ')
                        .all(|w| is_correct(&Lexicon::default(), w)),
                    "{right}"
                );
            }
            assert_clean(phrase.name, phrase.clean);
        }
    }
}
