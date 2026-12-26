//! Loads the built `harper_uk.wasm` through `harper-plugin-host`, the way `harper-ls` does.
//! After `plugin/tests/plugin_host.rs` of sk-spell/harper-sk (Apache-2.0).
//!
//! Build it first: `just build-wasm`. Without the module these tests do nothing locally and
//! fail in CI, where it must exist.

use std::path::PathBuf;
use std::time::Instant;

use harper_plugin_api::{LintRequest, PluginLint, PluginSuggestion, Region};
use harper_plugin_host::{LoadedPlugin, PluginHost};

fn wasm_path() -> PathBuf {
    std::env::var_os("HARPER_UK_WASM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/wasm32-unknown-unknown/release/harper_uk.wasm")
        })
}

fn load() -> Option<LoadedPlugin> {
    let path = wasm_path();
    if !path.exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "{} must exist in CI",
            path.display()
        );
        eprintln!(
            "skipping: {} does not exist (run `just build-wasm`)",
            path.display()
        );
        return None;
    }

    let host = PluginHost::new().unwrap();
    let cache = std::env::temp_dir().join("harper-uk-test-cache");
    let t = Instant::now();
    let plugin = host.load_file_cached(&path, &cache).unwrap();
    eprintln!("load (compile + instantiate): {:?}", t.elapsed());
    Some(plugin)
}

fn lint(plugin: &LoadedPlugin, text: &str) -> Vec<PluginLint> {
    plugin.lint(&LintRequest::plain(text)).unwrap()
}

fn first_replacement(lint: &PluginLint) -> Option<&str> {
    lint.suggestions.iter().find_map(|s| match s {
        PluginSuggestion::ReplaceWith(w) => Some(w.as_str()),
        _ => None,
    })
}

#[test]
fn reports_what_it_is() {
    let Some(plugin) = load() else { return };
    let info = plugin.info();
    assert_eq!(info.id, "uk");
    assert_eq!(info.name, "Українська");
    assert_eq!(info.abi, 1);
    let descriptions = plugin.lint_descriptions().unwrap();
    let config = plugin.default_config().unwrap();
    for rule in ["UkrainianSpellCheck", "UkrainianTakePart", "Prynaimni"] {
        assert!(descriptions.contains_key(rule), "{rule}");
        assert!(config.contains_key(rule), "{rule}");
    }
}

#[test]
fn finds_a_misspelling_and_suggests_the_fix() {
    let Some(plugin) = load() else { return };
    let t = Instant::now();
    let lints = lint(&plugin, "Це моє запитаня.");
    eprintln!("first lint: {:?}", t.elapsed());

    let spell = lints
        .iter()
        .find(|l| l.rule == "UkrainianSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (7, 15));
    assert_eq!(first_replacement(spell), Some("запитання"), "{spell:?}");

    let t = Instant::now();
    lint(&plugin, "Ще одне речення без помилок.");
    eprintln!("second lint: {:?}", t.elapsed());
}

#[test]
fn many_unknown_words_are_quick_enough() {
    let Some(plugin) = load() else { return };
    let words = "запитаня обєднання телефонуваня незалежнісь превіт чоловик";
    let t = Instant::now();
    assert_eq!(lint(&plugin, words).len(), 6);
    eprintln!("six misspellings: {:?}", t.elapsed());
}

#[test]
fn grammar_rules_run() {
    let Some(plugin) = load() else { return };
    for (text, rule) in [
        ("Він приймає участь у грі.", "UkrainianTakePart"),
        ("Чорний кiт спить.", "UkrainianMixedAlphabet"),
        ("Це, по крайній мірі, правда.", "Prynaimni"),
    ] {
        let lints = lint(&plugin, text);
        assert!(lints.iter().any(|l| l.rule == rule), "{text}: {lints:?}");
    }
}

#[test]
fn regions_report_spans_in_the_whole_text() {
    let Some(plugin) = load() else { return };
    let text = "```\ncode\n```\nМоє запитаня.";
    let start = text.chars().position(|c| c == 'М').unwrap();
    let mut request = LintRequest::plain(text);
    request.regions = Some(vec![Region {
        start,
        end: text.chars().count(),
        format: "plain".into(),
    }]);
    let lints = plugin.lint(&request).unwrap();
    let spell = lints
        .iter()
        .find(|l| l.rule == "UkrainianSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (start + 4, start + 12));
}

#[test]
fn detects_ukrainian_and_not_its_neighbours() {
    let Some(plugin) = load() else { return };
    let ukrainian = plugin
        .detect("Неправда, що ми завжди маємо рацію, але це часто трапляється.")
        .unwrap();
    assert!(ukrainian.is_some_and(|c| c > 0.5), "{ukrainian:?}");
    for other in [
        "I am happy in the house. You are tired at school. He is at work.",
        "Неправда, что мы всегда правы, но это часто случается.",
        "Няпраўда, што мы заўсёды маем рацыю, але гэта часта здараецца.",
        "Не е вярно, че винаги сме прави, но това се случва често.",
    ] {
        assert_eq!(plugin.detect(other).unwrap(), None, "{other}");
    }
}
