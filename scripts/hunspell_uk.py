#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""hunspell_uk.py — read the hunspell files of the Ukrainian dictionary (dict_uk).

It uses suffixes only, with flags of one character, many of them signs such as `<` or `&`. Two
flags of the word list (`9` and `i`) have no affix class; hunspell ignores them, and so does this.
"""
from collections import namedtuple

Rule = namedtuple("Rule", "remove add condition")
Affix = namedtuple("Affix", "flag kind cross rules")
Entry = namedtuple("Entry", "word flags")

# What an .aff file may say that this translation does not know. If the dictionary starts to use
# one of these, the build must stop instead of leaving it out in silence.
UNKNOWN = {"FLAG", "AF", "AM", "FORBIDDENWORD", "NOSUGGEST", "WARN", "NEEDAFFIX", "ONLYINCOMPOUND",
           "CIRCUMFIX", "KEEPCASE", "COMPOUNDRULE", "COMPOUNDFLAG", "COMPOUNDBEGIN", "OCONV",
           "COMPLEXPREFIXES", "FULLSTRIP", "REP", "CHECKSHARPS"}


def read_aff(path):
    """(affixes by flag, suggestion hints)."""
    affixes = {}
    hints = {"map": [], "try": ""}
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            parts = line.split()
            if not parts or line.startswith("#"):
                continue
            key = parts[0]
            if key in UNKNOWN:
                raise ValueError(f"{path}: {key} is not translated yet")
            if key in ("SFX", "PFX"):
                flag = parts[1]
                if flag not in affixes:
                    affixes[flag] = Affix(flag, "suffix" if key == "SFX" else "prefix",
                                          parts[2] == "Y", [])
                    continue
                if "/" in parts[3]:
                    raise ValueError(f"{path}: an affix with flags of its own: {line.strip()}")
                affixes[flag].rules.append(Rule(
                    "" if parts[2] == "0" else parts[2],
                    "" if parts[3] == "0" else parts[3],
                    parts[4] if len(parts) > 4 else "."))
            elif key == "MAP" and not parts[1].isdigit():
                hints["map"].append(list(parts[1]))
            elif key == "TRY":
                hints["try"] = parts[1]
    return affixes, hints


def read_dic(path):
    """Every entry with its flags."""
    with open(path, encoding="utf-8-sig") as f:
        lines = f.read().splitlines()
    for line in lines[1:]:                    # the first line is the entry count
        word, _, flags = line.strip().partition("/")
        if word:
            yield Entry(word, frozenset(flags))
