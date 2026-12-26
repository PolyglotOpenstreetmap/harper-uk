# harper-uk.wasm: Ukrainian for Harper as a language plugin

One WebAssembly file that Harper's language plugin host loads (`harper-ls`, `harper-cli`). The
plugin system is Dronakurl's (Dronakurl/harper#14, branch `feature/language-plugins`); this crate
follows [harper-sk](https://github.com/sk-spell/harper-sk) and
[harper-german](https://github.com/Dronakurl/harper-german).

## What it does

- `UkrainianSpellCheck` flags words the dictionary does not have. It knows the three apostrophes
  (`'`, `’`, `ʼ`), stress marks (*за́мок*), hyphens, sentence capitals and abbreviations, and leaves
  Latin words alone. Suggestions put common words first, count letters that sound alike as half a
  mistake, split *незнаю* and *нажаль*, and have a table for words taken from Russian (*слідуючий* →
  *наступний*).
- `UkrainianMixedAlphabet`: Latin letters in a Ukrainian word or a lone Latin *i* for *і*, and
  Cyrillic letters in a Latin word. *PDFку* and *Facebook’у* are left alone.
- `UkrainianApostrophe`: *п\`ять*, *об"єкт*, *інтерв\*ю*.
- `UkrainianHyphen`: *будь який*, *що небудь*, *по українськи*, *по перше,*, *все таки*.
- `UkrainianTakePart`: *приймати участь*, *приймати до уваги*, *приймати міри*, in 28 verb forms.
  `UkrainianThanks`: *дякую вас*. `UkrainianToBe`: *являється* before an instrumental.
- `UkrainianComparison`: *самий кращий*, *більш кращий*.
- `UkrainianDuring`: *на протязі* before a stretch of time. `UkrainianAccordingTo`: *згідно закону*.
- `UkrainianCalendar`: months in full dates and *у Вівторок*. `UkrainianSpacing`,
  `UkrainianNumberUnit`, `UkrainianRepeatedWord`, `UkrainianSentenceStart`.
- Thirteen fixed expressions, each a rule, in `src/linting/phrases.rs`: *по крайній мірі*, *за
  виключенням*, *до цих пір* and others. They are not Weir rules, because the lexer of Weir has no
  Cyrillic letters.
- Messages in Ukrainian and English. They are Ukrainian until the host names another interface
  language.
- Language detection by letters, which leaves Russian, Belarusian, Bulgarian, Serbian, Macedonian,
  Rusyn and the Latin languages alone.

Not in the rules, because they are disputed or right in some sense: *на рахунок*, *вірно*, *так як*,
*приймати рішення*, *в якості*, the hyphen for a dash, and the choice between *у* and *в*.

A new rule goes in `src/linting/`, in `rule_groups` and in `rule_labels`; a test fails if one is
missing. A rule that looks at a few words in a row is a function in `RUN_RULES`; a fixed expression
is a row in `PHRASES`.

## How careful the rules are

The rules were tried on 14,234 sentences: the UD Ukrainian treebanks IU (7,092, fiction, news and
online texts) and ParlaMint (7,142, speeches in parliament). The texts are not included here. The
false alarms seen there were fixed.

The grammar and typography rules still report 121 things there, and all were read. All of them are
mistakes in the text or usage that Ukrainian style guides advise against: 62 spaces next to
punctuation, 13 apostrophes, 7 times *згідно* without *з*, 6 times *приймати участь*, 5 times *по
відношенню до*, 5 stray full stops inside a sentence (reported as a missing capital), 4 mixed
alphabets and 19 others. So most rules were hardly exercised: that they are quiet on edited text is
known, how they do on careless text is not. Nor does it say how many mistakes they miss: the rules
cover a few common ones.

The spell check flags 2,013 words in IU and 518 in ParlaMint, and hunspell accepts none of them. In
IU 31 % are capitalised, mostly names; many of the rest are colloquial, dialect or older
spellings. In both there are words that many people consider normal but the dictionary leaves out
(*прийому*, *доставки*, *діючих*, *існуючої*).

Language detection was tried on single sentences of ten words or more. It recognises 98 % of the
Ukrainian ones (7,558 of 7,691) and takes none of 5,000 French, Spanish, Italian and Dutch and
10,000 Portuguese ones for Ukrainian. What it misses are mostly sentences without an *і*. There was no
corpus of the other Cyrillic languages: the tests have thirteen sentences of them.

## Building

```bash
just check         # formatting and clippy
just test          # native tests
just test-plugin   # build the module, load it through harper-plugin-host
just lint-text FILE
just release-files # dist/harper-uk.wasm and its sha256
```

`build.rs` expands the word list into `lexicon.fst`, one automaton with every form. The module
searches it in place, so nothing is unpacked when it loads.

Measured on 26 December 2026 with `harper-plugin-host`: the module is 9.6 MB (4.4 MB compressed).
The first load compiles it in about 3.5 s; loading it from the cache after that takes 10 ms, the
first check 4 ms and a short sentence after that 0.2 ms. An unknown word takes 3 to 4 ms the first
time, for the suggestions, and nothing after that: they are remembered.

To release: set `version` in `Cargo.toml`, then push a tag `plugin-v` + that version or publish a
release with that tag on GitHub. The release workflow adds the files.

## Known differences from hunspell

- Latin words with any accent are left alone, also after a hyphen (*IT-компанія*).
- Roman numbers in Ukrainian letters (*ХХ*, *ІІІ*) and compounds such as *техніко-економічний* are
  accepted; so are single letters, abbreviations with their full stop and the endings of numbers
  (*5-го*).
- *Будь-ласка* and *все-рівно*, which hunspell accepts because both parts are words, are reported by
  a grammar rule.
