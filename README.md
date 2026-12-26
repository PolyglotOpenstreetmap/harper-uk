# harper-uk

Ukrainian for [Harper](https://github.com/Automattic/harper), the offline grammar and spell
checker: a language plugin, `harper-uk.wasm`, and the data it is built from.

**The dictionary is the work of others**: [dict_uk](https://github.com/brown-uk/dict_uk) (VESUM) by
Andriy Rysin and contributors. This repository translates the copy in
[LibreOffice/dictionaries](https://github.com/LibreOffice/dictionaries) into files the plugin can
read, and keeps that translation re-runnable. It follows
[sk-spell/harper-sk](https://github.com/sk-spell/harper-sk), which does this for Slovak, and its
Dutch and Portuguese counterparts, harper-nl and harper-pt. It is unofficial: none of these
projects, nor Harper, has reviewed it.

Посібник українською: [docs/posibnyk.uk.md](docs/posibnyk.uk.md).

## Using it

The module needs a Harper with the language plugin host, which official Harper does not have
yet. `harper-ls` and `harper-cli` with the host come without a language, so the builds in the
`tools-v…` [releases of harper-sk](https://github.com/sk-spell/harper-sk/releases) (Linux and
Windows) work for Ukrainian as well. Or build them from the
[`feature/language-plugins`](https://github.com/Dronakurl/harper/tree/feature/language-plugins)
branch.

```sh
harper-cli plugin install harper-uk.wasm
harper-cli lint --language uk text.txt
```

`harper-ls` recognises Ukrainian documents of ten words or more; set `fallbackLanguage` to `"uk"`
for shorter ones.

Unlike harper-sk, this repository does not build browser and Thunderbird add-ons or the tools
themselves.

## What is in here

| Path | What it is |
|---|---|
| `data/dictionary.dict` | the word list: 337,058 entries, each with its affix classes, expanding to 3.5 million word forms |
| `data/annotations.json` | the affix classes and suggestion hints (MAP, TRY) |
| `data/frequency/classes.tsv` | how common a word is, to order suggestions ([more](data/frequency/README.md)) |
| `plugin/` | the plugin: spell check, grammar rules, language detection ([more](plugin/README.md)) |
| `scripts/build_data.py`, `hunspell_uk.py` | the hunspell files → `data/` |
| `scripts/check_data.py`, `forms.py`, `expand.py` | the checks against hunspell |

Everything in `data/` is generated. Do not edit it by hand: fix the generator, or report the word
to dict_uk.

## Rebuilding

```sh
make                 # clone or update the dictionary, then regenerate data/
make build UPSTREAM=../dictionaries
make check           # unit tests and the checks against hunspell (needs hunspell and Rust)
```

The scripts need Python 3 and git, no packages. The files name the revision they came from. A
workflow rebuilds them every Monday and opens a pull request if they changed.

## How Ukrainian differs from Slovak and Dutch here

**Many endings.** harper-sk trims its list to fit in memory. Here nothing is trimmed:
`plugin/build.rs` puts the 3.5 million forms into one automaton (an FST) of 3.8 MB, which is part
of the module and read where it lies.

**Another alphabet.** Harper's lexer knows Latin letters only, so the plugin finds the words itself.
The lexer of Weir, Harper's rule language, has the same limit, so the rules that would be Weir files
elsewhere are a table in Rust here (`plugin/src/linting/phrases.rs`).

**Letters that look the same.** *Кiт* with a Latin *i* looks right and is not found by a search. The
plugin reports such words, and other marks written for the apostrophe (*п\`ять*, *об"єкт*).

**A strict dictionary.** It follows the spelling of 2019 (*проєкт*) and leaves out much that is
common but advised against: *получати* and *слідуючий*, but also *керуючий*, *існуючий*, *прийом*,
*доставка* and *зйомка*. All of these are reported, as hunspell does. For some of them the plugin
proposes the usual replacement. Whoever wants to keep one can add it to their own dictionary.

## How faithful is it

hunspell with the source files is the judge. Both checks run in CI.

| Check | Question | Result |
|---|---|---|
| precision | is every form we generate a word hunspell accepts? | 224 are not, 0.006 % |
| coverage | of the 200,000 most common words in subtitles, which do we judge differently? hunspell accepts, we reject: | 4 words, 0.000 % of the text |
| | hunspell rejects, we accept: | 25 words, 0.002 % of the text |

The limits are those of harper-nl: 0.1 % invented, 0.1 % lost, 0.2 % too lax.

- The 224 are forms such as *ввіпнемось*, which the affix rules make but hunspell 1.7 does not
  accept.
- The 25 are foreign words with accents (*très*). hunspell accepts Latin words as if they were
  numbers, but not with every accent; the plugin leaves all of them alone.
- The subtitle list cuts words at the apostrophe, so this check says nothing about words that have
  one. The precision check covers those.

## Licensing

Mixed, file by file. [`NOTICE`](NOTICE) has the full statement.

- **`data/`**: MPL 1.1 ([text](LICENSE-MPL-1.1)), the licence stated with the copy in LibreOffice.
  The dict_uk project itself offers its data under other terms; nothing was taken from there.
- **`data/frequency/classes.tsv`**: CC BY-SA 4.0, from the OpenSubtitles frequency list of
  [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords)
  ([text](LICENSE-CC-BY-SA-4.0)).
- **Everything else**: Apache-2.0, like Harper ([text](LICENSE-APACHE-2.0)).

`harper-uk.wasm` contains all three.
