# SPDX-License-Identifier: Apache-2.0
# After the Makefile of sk-spell/harper-sk, copyright 2026 Branislav Klocok.
#
# Rebuild the Ukrainian data for Harper from the hunspell dictionary of the dict_uk project, taken
# from LibreOffice/dictionaries.
#
#   make               fetch + build
#   make fetch         clone or update the dictionary
#   make build         regenerate the data
#   make freq-classes  regenerate data/frequency/classes.tsv (after a build)
#   make check         unit tests, then hold data and plugin against hunspell
#
# To build against an existing checkout instead of cloning:
#   make build UPSTREAM=../dictionaries

DICTIONARIES_URL ?= https://github.com/LibreOffice/dictionaries.git
FREQ_URL ?= https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018
UPSTREAM ?= upstream/dictionaries
DATA     ?= data
PYTHON   ?= python3
ACCEPTS  ?= plugin/target/release/examples/accepts

HUNSPELL = $(UPSTREAM)/uk_UA/uk_UA
# The OpenSubtitles frequency list (content CC BY-SA 4.0). Not committed.
FREQ_LIST = uk_full.txt

# Lazy, so that it names the checkout `make fetch` has just made. Only commits that touch the two
# files of the spelling dictionary count. The clone must not be shallow: there the oldest commit
# seems to touch everything.
REV = $(shell git -C $(UPSTREAM) log -1 --format='%h (%ad)' --date=short -- uk_UA/uk_UA.aff uk_UA/uk_UA.dic 2>/dev/null || echo unknown)

.PHONY: all fetch build freq-classes test precision coverage check

all:
	$(MAKE) fetch
	$(MAKE) build

# LibreOffice has the dictionaries of sixty languages; only one folder is checked out.
fetch:
	@if [ -d "$(UPSTREAM)/.git" ]; then \
	  echo "updating $(UPSTREAM)"; git -C "$(UPSTREAM)" pull --ff-only; \
	else \
	  echo "cloning into $(UPSTREAM)"; \
	  git clone --filter=blob:none --sparse "$(DICTIONARIES_URL)" "$(UPSTREAM)" && \
	  git -C "$(UPSTREAM)" sparse-checkout set uk_UA; \
	fi

build:
	$(PYTHON) scripts/build_data.py --hunspell $(HUNSPELL) -o $(DATA) --source-rev "$(REV)"
	@echo "built from LibreOffice/dictionaries $(REV)"

$(FREQ_LIST):
	curl -sSfL -o $@ "$(FREQ_URL)/uk/uk_full.txt"

freq-classes: $(FREQ_LIST)
	$(PYTHON) scripts/freq_classes.py $(FREQ_LIST) -o $(DATA)/frequency/classes.tsv

test:
	$(PYTHON) -m unittest discover -s scripts -p 'test_*.py'

precision:
	$(PYTHON) scripts/check_data.py precision --hunspell $(HUNSPELL)

coverage: $(FREQ_LIST)
	cd plugin && cargo build --release --example accepts
	$(PYTHON) scripts/check_data.py coverage --hunspell $(HUNSPELL) \
	  --words $(FREQ_LIST) --accepts $(ACCEPTS)

check: test precision coverage
