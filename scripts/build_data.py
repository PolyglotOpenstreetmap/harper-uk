#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# After scripts/build_data.py of harper-pt and the generators of sk-spell/harper-sk
# (copyright 2026 Branislav Klocok).
#
# The generated data are derived from the hunspell dictionary and stay under its licence,
# see NOTICE.
"""build_data.py — translate the Ukrainian hunspell dictionary for harper-uk.

    data/dictionary.dict   the word list, one entry per line with its affix flags
    data/annotations.json  the affix classes and suggestion hints

Both are in Harper's own format. Expanded they are three and a half million forms, so nothing here
writes them out: plugin/build.rs expands them into one compact automaton.

Usage: build_data.py --hunspell DICTIONARIES/uk_UA/uk_UA -o data
"""
import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hunspell_uk as hunspell  # noqa: E402

HEADER = [
    "Ukrainian dictionary data for Harper.",
    "Derived from the hunspell dictionary of the dict_uk project (VESUM)",
    "<https://github.com/brown-uk/dict_uk>, as distributed in",
    "LibreOffice/dictionaries <https://github.com/LibreOffice/dictionaries> (uk_UA).",
    "Copyright (C) 2007 - 2017 Andriy Rysin and the contributors of dict_uk.",
    "SPDX-License-Identifier: MPL-1.1 (full text: LICENSE-MPL-1.1; see NOTICE)",
    "GENERATED FILE, do not edit by hand. Rebuild with scripts/build_data.py.",
]

# The list has two slips of its generator (`+cs=субтельніший/l`) and one abbreviation with full
# stops, which hunspell never sees as one word (`соц.-дем.`).
WORD = re.compile(r"[^\W\d_]+(?:['-][^\W\d_]+)*-?")


def build(entries, affixes):
    """The lines of the word list."""
    lines = {}
    for entry in entries:
        if WORD.fullmatch(entry.word):
            flags = "".join(sorted(entry.flags & affixes.keys()))
            lines[f"{entry.word}/{flags}" if flags else entry.word] = None
    return list(lines)


def annotations(header, affixes, hints):
    """Harper's annotations.json, with one affix rule per line to keep it reviewable."""
    def dump(value):
        return json.dumps(value, ensure_ascii=False)

    classes = []
    for flag, affix in affixes.items():
        rules = ",\n".join("   " + dump({"remove": r.remove, "add": r.add,
                                         "condition": r.condition}) for r in affix.rules)
        classes.append(f'  {dump(flag)}: {{"kind": {dump(affix.kind)}, '
                       f'"cross_product": {dump(affix.cross)}, "target": [], '
                       f'"base_metadata": {{}}, "replacements": [\n{rules}\n  ]}}')
    return (f'{{\n "#": {dump(header)},\n "affixes": {{\n' + ",\n".join(classes) + "\n },\n"
            f' "properties": {{}},\n "suggestions": {dump(hints)}\n}}\n')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--hunspell", required=True, help="uk_UA without .aff/.dic")
    ap.add_argument("-o", "--out", default="data")
    ap.add_argument("--source-rev", default="unknown")
    a = ap.parse_args()

    affixes, hints = hunspell.read_aff(a.hunspell + ".aff")
    lines = build(hunspell.read_dic(a.hunspell + ".dic"), affixes)
    header = HEADER + [f"Source revision: {a.source_rev}"]
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "dictionary.dict"), "w", encoding="utf-8") as f:
        f.write(f"{len(lines)}\n" + "".join(f"# {line}\n" for line in header))
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(a.out, "annotations.json"), "w", encoding="utf-8") as f:
        f.write(annotations(header, affixes, hints))
    print(f"{len(lines):,} entries, {len(affixes)} affix classes", file=sys.stderr)


if __name__ == "__main__":
    main()
