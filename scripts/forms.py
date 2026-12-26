# SPDX-License-Identifier: Apache-2.0
"""The word forms the data in a folder expand to."""
import os

from expand import expand_word, load_affixes, parse_word_list


def forms(folder, wanted=lambda word: True):
    """Every form of the entries whose word is `wanted`; some come more than once. There are
    millions, so they are made one by one."""
    affixes, _ = load_affixes(os.path.join(folder, "annotations.json"))
    for word, flags in parse_word_list(os.path.join(folder, "dictionary.dict")):
        if wanted(word):
            yield from expand_word(word, flags, affixes)
