#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# After scripts/check_data.py of sk-spell/harper-sk, copyright 2026 Branislav Klocok.
"""check_data.py — hold the data and the plugin against hunspell itself.

hunspell is the reference implementation of the source dictionary, so it is the judge:

  precision  every form the data expand to must be a word hunspell accepts
  coverage   the plugin must accept the words hunspell accepts in real text, and reject the
             ones it rejects

    check_data.py precision --hunspell upstream/dictionaries/uk_UA/uk_UA
    check_data.py coverage  --hunspell upstream/dictionaries/uk_UA/uk_UA \\
                            --words uk_full.txt --accepts plugin/target/release/examples/accepts

--words is a list with `word count` on each line, the most frequent first. Exit code 1 when a
limit is exceeded.
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from forms import forms  # noqa: E402

WORD_RE = re.compile(r"^(?=..)[^\W\d_]+(?:['-][^\W\d_]+)*$")


def whole_words(base, folder):
    """A copy of the dictionary that makes `hunspell -l` keep hyphens and apostrophes in words."""
    copy = os.path.join(folder, "uk")
    shutil.copy(base + ".dic", copy + ".dic")
    with open(base + ".aff", encoding="utf-8-sig") as f:
        lines = [line for line in f if not line.startswith("WORDCHARS")]
    with open(copy + ".aff", "w", encoding="utf-8") as f:
        f.writelines(lines + ["\nWORDCHARS -'\n"])
    return copy


def hunspell_rejects(words, base):
    """(how many `words` there were, those that hunspell rejects). `words` may be a generator."""
    count = 0
    with tempfile.TemporaryDirectory() as folder:
        checker = subprocess.Popen(
            ["hunspell", "-i", "UTF-8", "-d", whole_words(base, folder), "-l"],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8")

        def feed():
            nonlocal count
            with checker.stdin as pipe:
                for word in words:
                    count += 1
                    pipe.write(word + "\n")

        feeder = threading.Thread(target=feed)
        feeder.start()
        rejected = set(checker.stdout.read().split("\n")) - {""}
        feeder.join()
        if checker.wait() != 0:
            sys.exit("hunspell failed")
    return count, rejected


def precision(a):
    count, invented = hunspell_rejects(forms(a.data), a.hunspell)
    share = len(invented) / count
    print(f"generated forms: {count:,} · hunspell rejects {len(invented):,} ({share:.3%})")
    print("  " + ", ".join(sorted(invented)[:20]))
    return share > a.max_invented


def coverage(a):
    rows = []
    with open(a.words, encoding="utf-8", errors="replace") as f:
        for line in f:
            word, _, count = line.rstrip().rpartition(" ")
            if WORD_RE.match(word):
                rows.append((word, int(count)))
            if len(rows) == a.top:
                break
    words = [w for w, _ in rows]
    with tempfile.NamedTemporaryFile("w", suffix=".txt", encoding="utf-8") as f:
        f.write("\n".join(words))
        f.flush()
        ours = set(subprocess.run([a.accepts, f.name], capture_output=True, text=True,
                                  check=True).stdout.split("\n"))
    _, theirs = hunspell_rejects(words, a.hunspell)
    total = sum(n for _, n in rows)
    failed = False
    for title, differing, limit in (
            ("hunspell accepts, we reject", ours - theirs, a.max_lost),
            ("hunspell rejects, we accept", theirs - ours, a.max_lax)):
        found = [(w, n) for w, n in rows if w in differing]
        mass = sum(n for _, n in found) / total
        print(f"{title}: {len(found):,} of {len(rows):,} words, {mass:.3%} of the "
              f"text (limit {limit:.3%})")
        print("  " + ", ".join(w for w, _ in found[:40]))
        failed |= mass > limit
    return failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("check", choices=("precision", "coverage"))
    ap.add_argument("--data", default="data")
    ap.add_argument("--hunspell", required=True, help="the dictionary without .aff/.dic")
    ap.add_argument("--words", help="frequency list")
    ap.add_argument("--accepts", help="the built `accepts` example of the plugin")
    ap.add_argument("--top", type=int, default=200_000)
    ap.add_argument("--max-invented", type=float, default=0.001)
    ap.add_argument("--max-lost", type=float, default=0.001)
    ap.add_argument("--max-lax", type=float, default=0.002)
    a = ap.parse_args()
    failed = precision(a) if a.check == "precision" else coverage(a)
    print("FAIL" if failed else "OK")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
