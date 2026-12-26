//! Expands a word list through its affix classes: what `harper-core` does with `dictionary.dict`
//! and `annotations.json`, but one entry at a time, so that millions of forms need no memory.
//! `scripts/expand.py` does the same in Python for the checks.

use std::collections::HashMap;

use serde_json::Value;

/// One position of a condition: a letter, any letter (`.`), one of a set or none of a set.
enum Letter {
    Any,
    OneOf(Vec<char>),
    NoneOf(Vec<char>),
}

impl Letter {
    fn matches(&self, c: char) -> bool {
        match self {
            Letter::Any => true,
            Letter::OneOf(set) => set.contains(&c),
            Letter::NoneOf(set) => !set.contains(&c),
        }
    }
}

fn condition(text: &str) -> Vec<Letter> {
    let mut letters = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        letters.push(match c {
            '.' => Letter::Any,
            '[' => {
                let set: Vec<char> = chars.by_ref().take_while(|c| *c != ']').collect();
                match set.split_first() {
                    Some(('^', rest)) => Letter::NoneOf(rest.to_vec()),
                    _ => Letter::OneOf(set),
                }
            }
            c => Letter::OneOf(vec![c]),
        });
    }
    letters
}

struct Rule {
    remove: String,
    add: String,
    condition: Vec<Letter>,
}

struct Class {
    suffix: bool,
    cross: bool,
    rules: Vec<Rule>,
}

impl Class {
    fn apply(&self, word: &str) -> impl Iterator<Item = String> {
        let chars: Vec<char> = word.chars().collect();
        self.rules.iter().filter_map(move |rule| {
            let n = rule.condition.len();
            let at = if self.suffix {
                chars.len().checked_sub(n)?
            } else {
                0
            };
            let seen = chars.get(at..at + n)?;
            if !rule.condition.iter().zip(seen).all(|(l, c)| l.matches(*c)) {
                return None;
            }
            if self.suffix {
                Some(word.strip_suffix(rule.remove.as_str())?.to_owned() + &rule.add)
            } else {
                Some(rule.add.clone() + word.strip_prefix(rule.remove.as_str())?)
            }
        })
    }
}

pub struct Affixes(HashMap<char, Class>);

impl Affixes {
    pub fn parse(annotations: &Value) -> Self {
        let text = |v: &Value| v.as_str().unwrap().to_owned();
        let classes = annotations["affixes"].as_object().unwrap();
        Self(
            classes
                .iter()
                .map(|(flag, class)| {
                    let rules = class["replacements"].as_array().unwrap();
                    let class = Class {
                        suffix: class["kind"] == "suffix",
                        cross: class["cross_product"] == true,
                        rules: rules
                            .iter()
                            .map(|r| Rule {
                                remove: text(&r["remove"]),
                                add: text(&r["add"]),
                                condition: condition(r["condition"].as_str().unwrap()),
                            })
                            .collect(),
                    };
                    (flag.chars().next().unwrap(), class)
                })
                .collect(),
        )
    }

    /// Calls `found` with every form of an entry (`word/flags`), some of them more than once.
    pub fn expand(&self, entry: &str, mut found: impl FnMut(&str)) {
        let (word, flags) = entry.split_once('/').unwrap_or((entry, ""));
        let classes = |suffix| {
            flags
                .chars()
                .filter_map(|f| self.0.get(&f))
                .filter(move |c| c.suffix == suffix)
        };
        found(word);
        let mut crossing = Vec::new();
        for class in classes(true) {
            for form in class.apply(word) {
                found(&form);
                if class.cross {
                    crossing.push(form);
                }
            }
        }
        for class in classes(false) {
            class.apply(word).for_each(|form| found(&form));
            if class.cross {
                for base in &crossing {
                    class.apply(base).for_each(|form| found(&form));
                }
            }
        }
    }
}
