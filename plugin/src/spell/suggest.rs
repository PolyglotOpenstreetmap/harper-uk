//! What someone may have meant by a misspelled word.

use fst::raw::{Fst, Node};

use super::frequency::frequency_class;
use super::replacements::replacement;
use super::words::{capitalize, title};
use super::{FORMS, Lexicon};

/// Nothing longer gets suggestions: looking for them gets expensive with the length.
const MAX_LEN: usize = 40;

/// What a likely slip costs: a letter for one that sounds alike (*и* and *е*), a missing
/// apostrophe or soft sign, a single letter for a double one.
const SLIP: usize = 1;
/// What a letter less, more or different costs, and two swapped.
const LETTER: usize = 2;

impl Lexicon {
    /// The words nearest to `word`, the likeliest first, spelled in lowercase except for names.
    pub fn suggestions(&self, word: &str, count: usize) -> Vec<String> {
        let small = word.to_lowercase();
        let letters: Vec<char> = small.chars().collect();
        if letters.len() > MAX_LEN {
            return Vec::new();
        }
        let mut found: Vec<(String, usize)> = Vec::new();
        // The same letters with other capitals: *україна*, *івано-франківськ*.
        for name in [capitalize(&small), title(&small)] {
            if self.has(&name) {
                found.push((name, 0));
            }
        }
        let mut near = Search::run(self, &letters, LETTER + SLIP);
        if near.len() < count && letters.len() > 4 {
            near = Search::run(self, &letters, 2 * LETTER);
        }
        found.extend(near.into_iter().filter_map(|(candidate, cost)| {
            match candidate.contains('-') && !small.contains('-') {
                false => Some((candidate, cost)),
                // A hyphen is worth adding when it is all that is missing (*всетаки*).
                true => (candidate.replace('-', "") == small).then_some((candidate, 0)),
            }
        }));
        found.extend(split(&small));

        // A common word may be a little further off than a rare one, and what no one uses is last.
        found.sort_by_cached_key(|(candidate, cost)| {
            let class = candidate.split(' ').map(frequency_class).min().unwrap_or(0);
            // A name is hardly meant when a word is as near.
            let name = usize::from(*cost > 0 && candidate.contains(char::is_uppercase));
            (
                2 * cost + 3 - usize::from(class) + name,
                candidate.contains(' '),
                candidate.clone(),
            )
        });
        let known = replacement(self, &small);
        let mut out: Vec<String> = Vec::new();
        for candidate in known.into_iter().chain(found.into_iter().map(|f| f.0)) {
            let same = |kept: &String| kept.to_lowercase() == candidate.to_lowercase();
            if out.len() < count && candidate != word && !out.iter().any(same) {
                out.push(candidate);
            }
        }
        out
    }
}

/// Small words that people write onto the next one: *незнаю*, *підчас*, *всеодно*.
const SMALL: &[&str] = &[
    "не", "на", "ні", "в", "у", "з", "по", "до", "за", "під", "що", "як", "все", "від", "будь",
    "поки", "для", "то", "без", "при", "і", "й", "а",
];

/// Two words written as one: *незнаю*. That is likely when the second is a common one.
fn split(word: &str) -> Option<(String, usize)> {
    SMALL
        .iter()
        .filter_map(|first| Some((*first, word.strip_prefix(first)?)))
        .filter(|(_, rest)| rest.chars().count() > 2 && frequency_class(rest) >= 1)
        .max_by_key(|(first, rest)| (frequency_class(rest), first.len()))
        .map(|(first, rest)| {
            let likely = first == "не" || frequency_class(rest) >= 2;
            let cost = if likely { SLIP } else { LETTER + SLIP };
            (format!("{first} {rest}"), cost)
        })
}

/// Letters that are mixed up: a vowel without stress, *г* and *ґ*, and Russian letters for
/// Ukrainian ones.
fn sounds_like(a: char, b: char) -> bool {
    const PAIRS: &[(char, char)] = &[
        ('и', 'е'),
        ('и', 'і'),
        ('и', 'ы'),
        ('і', 'ї'),
        ('і', 'ы'),
        ('е', 'є'),
        ('е', 'э'),
        ('є', 'э'),
        ('г', 'ґ'),
        ('о', 'а'),
        ('о', 'ё'),
        ('ь', 'ъ'),
        ('\'', 'ъ'),
        ('\'', 'ь'),
        ('з', 'с'),
        ('у', 'в'),
        ('щ', 'ш'),
    ];
    PAIRS.contains(&(a, b)) || PAIRS.contains(&(b, a))
}

/// What it costs that `letter`, after `before`, is written and not meant or the other way round.
fn extra(letter: char, before: Option<char>) -> usize {
    if matches!(letter, '\'' | 'ь') || before == Some(letter) {
        SLIP
    } else {
        LETTER
    }
}

/// A walk through the lexicon that gives up a branch once it costs more than `limit`.
struct Search<'a> {
    lexicon: &'a Lexicon,
    fst: &'a Fst<&'static [u8]>,
    word: &'a [char],
    limit: usize,
    /// The letters down to the current branch, and what each beginning of `word` costs there.
    path: Vec<char>,
    rows: Vec<Vec<usize>>,
    found: Vec<(String, usize)>,
}

impl<'a> Search<'a> {
    fn run(lexicon: &'a Lexicon, word: &'a [char], limit: usize) -> Vec<(String, usize)> {
        let fst = FORMS.as_fst();
        let mut search = Self {
            lexicon,
            fst,
            word,
            limit,
            path: Vec::new(),
            rows: vec![(0..=word.len()).map(|i| i * LETTER).collect()],
            found: Vec::new(),
        };
        search.visit(&fst.root(), &mut Vec::new());
        search.found
    }

    /// Go on from `node`; `bytes` are those of a letter begun but not complete.
    fn visit(&mut self, node: &Node, bytes: &mut Vec<u8>) {
        for transition in node.transitions() {
            bytes.push(transition.inp);
            let next = self.fst.node(transition.addr);
            match std::str::from_utf8(bytes) {
                Err(_) => self.visit(&next, bytes),
                Ok(letter) => {
                    self.step(letter.chars().next().unwrap());
                    let row = &self.rows[self.rows.len() - 1];
                    if row.iter().min().is_some_and(|&least| least <= self.limit) {
                        let cost = row[self.word.len()];
                        if next.is_final() && cost <= self.limit {
                            let form: String = self.path.iter().collect();
                            if self.lexicon.has(&form) {
                                self.found.push((form, cost));
                            }
                        }
                        self.visit(&next, &mut Vec::new());
                    }
                    self.rows.pop();
                    self.path.pop();
                }
            }
            bytes.pop();
        }
    }

    /// Add `letter` to the path and work out its row.
    fn step(&mut self, letter: char) {
        // A name is as near as its lowercase.
        let small = letter.to_lowercase().next().unwrap_or(letter);
        let before = self.path.last().copied();
        let above = &self.rows[self.rows.len() - 1];
        let mut row = Vec::with_capacity(above.len());
        row.push(above[0] + LETTER);
        for (i, &written) in self.word.iter().enumerate() {
            let change = if written == small {
                0
            } else if sounds_like(written, small) {
                SLIP
            } else {
                LETTER
            };
            let written_before = i.checked_sub(1).map(|i| self.word[i]);
            let mut cost = (above[i] + change)
                .min(above[i + 1] + extra(small, before))
                .min(row[i] + extra(written, written_before));
            let swapped =
                i > 0 && before == Some(written) && self.word[i - 1] == small && written != small;
            if swapped {
                cost = cost.min(self.rows[self.rows.len() - 2][i - 1] + LETTER);
            }
            row.push(cost);
        }
        self.path.push(letter);
        self.rows.push(row);
    }
}
