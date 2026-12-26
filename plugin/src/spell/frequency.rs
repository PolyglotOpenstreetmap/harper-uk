//! How common a Ukrainian word form is, in four coarse classes. Adapted from sk-spell/harper-sk
//! (`plugin/src/spell/frequency.rs`, Apache-2.0).
//!
//! The classes come from `data/frequency/classes.tsv` (CC BY-SA 4.0, derived from the
//! OpenSubtitles frequency list; see `data/frequency/README.md`), which `build.rs` turns into an
//! FST map.

use std::sync::LazyLock;

use fst::Map;

static CLASSES: LazyLock<Map<&'static [u8]>> = LazyLock::new(|| {
    Map::new(&include_bytes!(concat!(env!("OUT_DIR"), "/frequency.fst"))[..])
        .expect("the frequency classes built by build.rs")
});

/// How common `word` is: 3 for the most frequent forms, then 2 and 1, and 0 for a form that is
/// rare or not listed. Letter case is ignored.
pub fn frequency_class(word: &str) -> u8 {
    CLASSES.get(word.to_lowercase()).unwrap_or(0) as u8
}

#[cfg(test)]
mod tests {
    use super::frequency_class;

    #[test]
    fn common_words_outrank_rare_ones() {
        assert_eq!(frequency_class("що"), 3);
        assert_eq!(frequency_class("Що"), 3);
        assert!(frequency_class("хата") > frequency_class("хатища"));
        assert_eq!(frequency_class("щщщщщщ"), 0);
    }
}
