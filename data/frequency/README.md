# Frequency classes

`classes.tsv` tells the plugin how common a word form is, in four coarse classes, so that among
suggestions of the same kind the common word comes first.

| Class | The form ranks among the most frequent forms of the list |
|---|---|
| 3 | 2,000 |
| 2 | 20,000 |
| 1 | 200,000 |
| 0 | lower, or not in the list; such forms are left out of the file |

Only forms of `data/dictionary.dict` are listed, lowercased, so every form comes from the
dictionary. The class is the only thing taken from the frequency list.

The frequency list cuts words at the apostrophe: *п'ять* is counted as *п* and *ять*. A word with an
apostrophe therefore gets the class of the rarer of its two parts, and at most 2 if the second part
is a word of its own (*сім'я*, *я*). That is a guess, but better than calling them all rare.

## Source and licence

The classes are derived from the Ukrainian OpenSubtitles frequency list of
[hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords)
(`content/2018/uk/uk_full.txt`), whose content is licensed under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). `classes.tsv` is therefore
licensed under CC BY-SA 4.0 as well. It changes the list by reducing the counts to the rank classes
above and keeping only forms that the dictionary contains. See [`NOTICE`](../../NOTICE).

## Regenerating

```sh
make freq-classes
```

This downloads the list if it is not there. `plugin/build.rs` turns the file into an FST map at
build time. The weekly rebuild does not touch it: words added to the dictionary later have class 0
until someone regenerates it.
