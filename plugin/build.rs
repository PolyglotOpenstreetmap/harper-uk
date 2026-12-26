//! Prepares what the crate includes:
//!
//! - `lexicon.fst`: every word form in one FST set, a compact automaton that is searched where it
//!   lies;
//! - `frequency.fst`: the frequency classes, kept apart because their licence is another.

#[path = "build/affixes.rs"]
mod affixes;

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/affixes.rs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let data = Path::new("../data");

    let annotations = serde_json::from_str(&read(&data.join("annotations.json"))).unwrap();
    let affixes = affixes::Affixes::parse(&annotations);
    let words = read(&data.join("dictionary.dict"));
    // The first line is the number of entries.
    let entries = words.split_once('\n').unwrap().1;
    let mut forms = Forms::default();
    for entry in lines(entries) {
        affixes.expand(entry, |form| forms.add(form));
    }
    forms.write(&out.join("lexicon.fst"));

    frequency(&read(&data.join("frequency/classes.tsv")), &out);
}

fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Word forms, all in one string: there are millions of them.
#[derive(Default)]
struct Forms {
    text: String,
    /// Start and length of each.
    all: Vec<(u32, u8)>,
}

impl Forms {
    fn add(&mut self, form: &str) {
        let start = self.text.len().try_into().unwrap();
        self.text.push_str(form);
        self.all.push((start, form.len().try_into().unwrap()));
    }

    fn write(mut self, path: &Path) {
        let form = |&(start, len): &(u32, u8)| &self.text[start as usize..][..len as usize];
        self.all.sort_unstable_by(|a, b| form(a).cmp(form(b)));
        self.all.dedup_by(|a, b| form(a) == form(b));
        let file = std::io::BufWriter::new(fs::File::create(path).unwrap());
        let mut builder = fst::SetBuilder::new(file).unwrap();
        builder.extend_iter(self.all.iter().map(form)).unwrap();
        builder.finish().unwrap();
    }
}

/// `word<TAB>class` lines as an FST map.
fn frequency(text: &str, out: &Path) {
    let mut rows: Vec<(&str, u64)> = lines(text)
        .map(|line| {
            let (word, class) = line.split_once('\t').unwrap();
            (word, class.parse().unwrap())
        })
        .collect();
    rows.sort_unstable();
    let map = fst::Map::from_iter(rows).unwrap();
    fs::write(out.join("frequency.fst"), map.into_fst().into_inner()).unwrap();
}
