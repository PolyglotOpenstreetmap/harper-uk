#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests of the translation from the hunspell dictionary, on one of a few words."""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import build_data  # noqa: E402
import hunspell_uk  # noqa: E402
from forms import forms  # noqa: E402
from freq_classes import classify  # noqa: E402

DATA = os.path.join(HERE, "..", "data")
UPSTREAM = os.path.join(HERE, "..", "upstream", "dictionaries", "uk_UA", "uk_UA")

AFF = """\
SET UTF-8
TRY оаи
MAP 1
MAP гґ
SFX < Y 2
SFX < а и [^к]а
SFX < ка ці ка
SFX & Y 1
SFX & 0 ми а
"""


class Translation(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = folder.name
        self.aff = os.path.join(folder.name, "uk.aff")
        self.dic = os.path.join(folder.name, "uk.dic")

    def read_aff(self, text):
        with open(self.aff, "w", encoding="utf-8") as f:
            f.write(text)
        return hunspell_uk.read_aff(self.aff)

    def build(self, dic):
        with open(self.dic, "w", encoding="utf-8") as f:
            f.write(dic)
        affixes, _ = self.read_aff(AFF)
        return build_data.build(hunspell_uk.read_dic(self.dic), affixes)

    def test_hints(self):
        _, hints = self.read_aff(AFF)
        self.assertEqual(hints, {"map": [["г", "ґ"]], "try": "оаи"})

    def test_flags_without_a_class_and_odd_entries_are_left_out(self):
        lines = self.build("5\nхата/<&9\nп'ять/i\n+cs=хата/<\nсоц.-дем.\nтеле-\n")
        self.assertEqual(lines, ["хата/&<", "п'ять", "теле-"])

    def test_forms(self):
        affixes, hints = self.read_aff(AFF)
        with open(os.path.join(self.folder, "dictionary.dict"), "w", encoding="utf-8") as f:
            f.write("2\n# Note\nхата/<&\nрічка/<\n")
        with open(os.path.join(self.folder, "annotations.json"), "w", encoding="utf-8") as f:
            f.write(build_data.annotations(["Note"], affixes, hints))
        self.assertEqual(sorted(forms(self.folder)),
                         ["річка", "річці", "хата", "хатами", "хати"])

    def test_what_is_not_translated_stops_the_build(self):
        for line in ("FORBIDDENWORD !", "NEEDAFFIX !", "SFX < 0 а/& ."):
            with self.assertRaises(ValueError):
                self.read_aff(AFF + line + "\n")


class Frequency(unittest.TestCase):
    def test_words_with_an_apostrophe(self):
        ranked = {"хата": 3, "зв": 3, "язок": 2, "сім": 3, "я": 3, "п": 1}
        self.assertEqual(
            classify(ranked, ["Хата", "зв'язок", "сім'я", "я", "п'ять"]),
            {"хата": 3, "зв'язок": 2, "сім'я": 2, "я": 3})


class CommittedData(unittest.TestCase):
    """The data in the repository hold what the plugin relies on."""

    def test_words(self):
        right = {"хатами", "п'ятьма", "Харкові", "зроблять", "найкращого", "проєкт", "будь-якого"}
        wrong = {"слідуючий", "получати", "харкові", "проекта"}
        starts = tuple(w[:3] for w in right | wrong)
        found = forms(DATA, lambda word: word.startswith(starts))
        self.assertEqual((right | wrong).intersection(found), right)


@unittest.skipUnless(os.path.exists(UPSTREAM + ".dic"), "run `make fetch` first")
class Rebuild(unittest.TestCase):
    def test_two_builds_are_the_same(self):
        def build(out):
            subprocess.run([sys.executable, os.path.join(HERE, "build_data.py"),
                            "--hunspell", UPSTREAM, "-o", out], check=True, capture_output=True)
            files = {}
            for name in sorted(os.listdir(out)):
                with open(os.path.join(out, name), "rb") as f:
                    files[name] = f.read()
            return files

        with tempfile.TemporaryDirectory() as one, tempfile.TemporaryDirectory() as two:
            first = build(one)
            self.assertEqual(first, build(two))
            self.assertEqual(sorted(first), ["annotations.json", "dictionary.dict"])


if __name__ == "__main__":
    unittest.main()
