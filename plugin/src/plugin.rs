//! Ukrainian as a Harper language plugin: the [`LanguagePlugin`] implementation and its WebAssembly
//! exports. After `plugin/src/plugin.rs` of sk-spell/harper-sk (Apache-2.0).

use std::collections::BTreeMap;
use std::sync::Arc;

use harper_core::linting::{FlatConfig, Lint, LintGroup};
use harper_core::parsers::{Markdown, MarkdownOptions, OrgMode, Parser};
use harper_core::spell::MutableDictionary;
use harper_core::{Document, remove_overlaps_map};
use harper_plugin_api::{
    ABI_VERSION, LanguagePlugin, LintRequest, PluginConfig, PluginInfo, PluginLint, Region,
    RuleGroup, export_plugin, lint_to_plugin,
};

use crate::language_detection::ukrainian_confidence;
use crate::linting::{new_curated_ukrainian, rule_groups, rule_labels};
use crate::messages::MessageLanguage;
use crate::parsers::PlainUkrainian;
use crate::spell::{Lexicon, forms_after};

/// The `harper-core` this plugin is built against. A test checks it against `Cargo.lock`, so it
/// cannot fall behind the pinned core again (it said 3.3.0 on 3.4.0).
const HARPER_CORE_VERSION: &str = "3.4.0";

pub struct Ukrainian {
    /// The words that `group` was built with.
    lexicon: Arc<Lexicon>,
    /// The user's words in `lexicon`, to tell whether a request brings other ones.
    user_words: Vec<String>,
    /// The language the linters in `group` write their messages in.
    messages: MessageLanguage,
    group: LintGroup,
    /// Where the last page of [`LanguagePlugin::words`] ended: its offset and its last word.
    page: (usize, Option<String>),
}

impl Ukrainian {
    fn parser(format: &str) -> Box<dyn Parser> {
        match format {
            "markdown" => Box::new(
                Markdown::with_inline_parser(MarkdownOptions::default(), |source| {
                    PlainUkrainian.parse(source)
                })
                .non_english(),
            ),
            "org" => Box::new(
                OrgMode::with_inline_parser(|source| PlainUkrainian.parse(source)).non_english(),
            ),
            _ => Box::new(PlainUkrainian),
        }
    }

    /// Lint `chars` as `format` and report spans relative to `offset`.
    fn lint_chars(&mut self, chars: &[char], format: &str, offset: usize) -> Vec<PluginLint> {
        let parser = Self::parser(format);
        let document =
            Document::new_from_chars(chars.to_vec().into(), &parser, &MutableDictionary::new());

        let mut lints: BTreeMap<String, Vec<Lint>> = self.group.organized_lints(&document);
        remove_overlaps_map(&mut lints);

        lints
            .iter()
            .flat_map(|(rule, lints)| {
                lints.iter().map(move |lint| {
                    let mut lint = lint_to_plugin(lint, rule);
                    lint.span = (lint.span.0 + offset, lint.span.1 + offset);
                    lint
                })
            })
            .collect()
    }

    fn apply_config(&mut self, config: &PluginConfig) {
        for (rule, enabled) in config {
            if let Some(enabled) = enabled
                && self.group.contains_key(rule)
            {
                self.group.config.set_rule_enabled(rule, *enabled);
            }
        }
    }

    /// Bring the linters in line with a request: the user's words and the language of its messages. They
    /// are rebuilt only when one of these is another than before.
    fn prepare(&mut self, req: &LintRequest) {
        // Ukrainian for a Ukrainian interface, English for any other. Without one the messages
        // are in the language of the text.
        let messages = req
            .message_language
            .as_deref()
            .and_then(MessageLanguage::for_interface)
            .unwrap_or_default();
        let words = req.user_words.as_ref().unwrap_or(&self.user_words);
        let same_words = *words == self.user_words;
        if same_words && messages == self.messages {
            return;
        }
        if !same_words {
            self.user_words = words.clone();
            self.lexicon = Arc::new(Lexicon::new(self.user_words.iter().cloned()));
        }
        self.messages = messages;
        // The rules the user switched off stay off.
        let config: FlatConfig = self.group.config.clone();
        self.group = new_curated_ukrainian(self.lexicon.clone(), messages).with_lint_config(config);
    }
}

impl LanguagePlugin for Ukrainian {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "uk".into(),
            name: "Українська".into(),
            plugin_version: env!("CARGO_PKG_VERSION").into(),
            abi: ABI_VERSION,
            harper_core_version: HARPER_CORE_VERSION.into(),
            dialects: Vec::new(),
            default_dialect: None,
            aliases: ["Ukrainian", "uk-UA", "uk_UA"].map(Into::into).into(),
        }
    }

    fn new() -> Self {
        let lexicon = Arc::new(Lexicon::default());
        let messages = MessageLanguage::default();
        Self {
            group: new_curated_ukrainian(lexicon.clone(), messages),
            lexicon,
            user_words: Vec::new(),
            messages,
            page: (0, None),
        }
    }

    fn lint(&mut self, req: LintRequest) -> Vec<PluginLint> {
        self.prepare(&req);
        if let Some(config) = &req.config {
            self.apply_config(config);
        }

        let chars: Vec<char> = req.text.chars().collect();

        match &req.regions {
            None => self.lint_chars(&chars, &req.format, 0),
            Some(regions) => regions
                .iter()
                .filter(|Region { start, end, .. }| start < end && *end <= chars.len())
                .flat_map(|region| {
                    self.lint_chars(
                        &chars[region.start..region.end],
                        &region.format,
                        region.start,
                    )
                })
                .collect(),
        }
    }

    fn lint_descriptions(&self) -> BTreeMap<String, String> {
        self.group
            .all_descriptions()
            .into_iter()
            .map(|(rule, description)| (rule.to_owned(), description.to_owned()))
            .collect()
    }

    fn default_config(&self) -> PluginConfig {
        self.group
            .iter_keys()
            .map(|rule| (rule.to_owned(), Some(true)))
            .collect()
    }

    fn rule_groups() -> Vec<RuleGroup> {
        rule_groups()
            .into_iter()
            .map(|(label, description, rules)| RuleGroup {
                label: label.into(),
                description: description.into(),
                rules: rules.into_iter().map(str::to_owned).collect(),
            })
            .collect()
    }

    fn rule_labels() -> BTreeMap<String, String> {
        rule_labels()
            .map(|(rule, label)| (rule.into(), label.into()))
            .collect()
    }

    /// The forms of the dictionary, for `harper-cli words --language uk`, without the user's
    /// words.
    fn words(&mut self, offset: usize, limit: usize) -> Option<Vec<String>> {
        // The automaton cannot jump to the n-th word, so pages go on where the last one ended.
        // Asked for another place, go there from the start.
        if self.page.0 != offset {
            let skipped = forms_after(None, offset);
            self.page = (skipped.len(), skipped.into_iter().next_back());
            if self.page.0 < offset {
                return Some(Vec::new());
            }
        }
        let found = forms_after(self.page.1.as_deref(), limit);
        self.page.0 += found.len();
        if let Some(last) = found.last() {
            self.page.1 = Some(last.clone());
        }
        Some(found)
    }

    fn detect(text: &str, _english_ratio: Option<f32>) -> Option<f32> {
        ukrainian_confidence(text)
    }
}

export_plugin!(Ukrainian);

#[cfg(test)]
mod tests {
    use harper_plugin_api::{LanguagePlugin, LintRequest};

    use super::Ukrainian;

    fn rules(plugin: &mut Ukrainian, request: LintRequest) -> Vec<String> {
        plugin.lint(request).into_iter().map(|l| l.rule).collect()
    }

    /// `HARPER_CORE_VERSION` is the `harper-core` version locked in `Cargo.lock`.
    #[test]
    fn core_version_matches_the_lock_file() {
        let locked = include_str!("../Cargo.lock")
            .split("[[package]]")
            .find(|p| p.contains("name = \"harper-core\""))
            .and_then(|p| p.lines().find_map(|l| l.strip_prefix("version = ")))
            .map(|v| v.trim_matches('"'));
        assert_eq!(locked, Some(super::HARPER_CORE_VERSION));
    }

    #[test]
    fn answers_to_its_names() {
        let info = Ukrainian::info();
        for name in ["uk", "Українська", "ukrainian", "uk-UA"] {
            assert!(info.answers_to(name), "{name}");
        }
        assert!(!info.answers_to("ru"));
    }

    #[test]
    fn user_words_are_not_flagged() {
        let mut plugin = Ukrainian::new();
        let mut request = LintRequest::plain("Працюємо з кракозябром.");
        assert_eq!(rules(&mut plugin, request.clone()), ["UkrainianSpellCheck"]);
        request.user_words = Some(vec!["кракозябром".into()]);
        assert!(rules(&mut plugin, request).is_empty());
    }

    #[test]
    fn messages_follow_the_interface_and_rules_stay_off() {
        let mut plugin = Ukrainian::new();
        let mut request = LintRequest::plain("Дякую вас.");
        assert!(
            plugin.lint(request.clone())[0]
                .message
                .starts_with("Дякують кому")
        );
        request.message_language = Some("en-GB".into());
        assert!(
            plugin.lint(request.clone())[0]
                .message
                .starts_with("The one who")
        );
        request.config = Some([("UkrainianThanks".into(), Some(false))].into());
        assert!(rules(&mut plugin, request.clone()).is_empty());
        request.config = None;
        request.message_language = None;
        assert!(rules(&mut plugin, request).is_empty());
    }

    #[test]
    fn lists_its_words_page_by_page() {
        let mut plugin = Ukrainian::new();
        let first = plugin.words(0, 6).unwrap();
        assert_eq!(first.len(), 6);
        assert_eq!(plugin.words(0, 3).unwrap(), first[..3]);
        assert_eq!(plugin.words(3, 3).unwrap(), first[3..]);
        assert_eq!(plugin.words(1, 1).unwrap(), first[1..2]);
    }
}
