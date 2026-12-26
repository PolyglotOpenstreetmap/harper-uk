//! The language the plugin's messages are written in.
//!
//! A message belongs to the interface around it: someone who reads Ukrainian text in an English
//! browser sees an English title and English buttons, so the sentence between them should be
//! English too. The plugin keeps every message in Ukrainian and English. Until the host says which
//! language its interface uses, the messages follow the text and stay Ukrainian.

/// The language of the messages the rules write.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageLanguage {
    /// The language of the text, used when the host does not name one.
    #[default]
    Ukrainian,
    English,
}

impl MessageLanguage {
    /// The message language for an interface language given as a BCP 47 tag (`uk`, `uk-UA`,
    /// `en-GB`, `de`). Ukrainian for a Ukrainian interface; English for any other, because English is
    /// what the rest of a non-Ukrainian interface around the message is in. `None` for an empty or
    /// malformed tag, which leaves the messages as they are.
    pub fn for_interface(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?.trim();
        if primary.is_empty() || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        Some(if primary.eq_ignore_ascii_case("uk") {
            Self::Ukrainian
        } else {
            Self::English
        })
    }

    /// `ukrainian` or `english`, whichever is in this language.
    pub fn pick<'a>(self, ukrainian: &'a str, english: &'a str) -> &'a str {
        match self {
            Self::Ukrainian => ukrainian,
            Self::English => english,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MessageLanguage;

    #[test]
    fn a_ukrainian_interface_gets_ukrainian_messages() {
        for tag in ["uk", "uk-UA", "UK", "uk_UA"] {
            assert_eq!(
                MessageLanguage::for_interface(tag),
                Some(MessageLanguage::Ukrainian),
                "{tag}"
            );
        }
    }

    #[test]
    fn any_other_interface_gets_english_messages() {
        for tag in ["en", "en-GB", "en_GB", "de-DE", "cs"] {
            assert_eq!(
                MessageLanguage::for_interface(tag),
                Some(MessageLanguage::English),
                "{tag}"
            );
        }
    }

    #[test]
    fn a_tag_that_is_not_one_changes_nothing() {
        for tag in ["", "-", "1x", " "] {
            assert_eq!(MessageLanguage::for_interface(tag), None, "{tag:?}");
        }
    }

    #[test]
    fn without_a_tag_the_messages_are_ukrainian() {
        assert_eq!(MessageLanguage::default(), MessageLanguage::Ukrainian);
    }
}
