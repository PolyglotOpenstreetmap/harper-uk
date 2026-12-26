//! Lints text natively, with the same findings as the module: `lint_text FILE` prints one line per
//! finding (`rule<TAB>text<TAB>message<TAB>line`). Each line of the file is a text.

use harper_plugin_api::{LanguagePlugin, LintRequest};
use harper_uk::plugin::Ukrainian;

fn main() {
    let path = std::env::args().nth(1).expect("usage: lint_text FILE");
    let text = std::fs::read_to_string(path).unwrap();
    let mut plugin = Ukrainian::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        for lint in plugin.lint(LintRequest::plain(line)) {
            let found: String = chars[lint.span.0..lint.span.1].iter().collect();
            println!("{}\t{found}\t{}\t{line}", lint.rule, lint.message);
        }
    }
}
