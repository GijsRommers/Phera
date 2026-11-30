CARGO ?= cargo

.DEFAULT_GOAL := help

.PHONY: help build release check test fmt fmt-check lint ci ci-prerequisites ci-build safe-rust run clean upstream phpt phpt-sweep phpt-lexer

help:
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

build: 
	$(CARGO) build --workspace --all-targets

release: 
	$(CARGO) build --release -p phera-cli

check: 
	$(CARGO) check --workspace --all-targets

test: upstream
	$(CARGO) test --workspace --no-fail-fast

fmt: 
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all --check

lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

# Keep prerequisite verification ahead of tests even with make -j.
.NOTPARALLEL: ci
ci: fmt-check lint safe-rust ci-prerequisites test

safe-rust:
	python3 .github/scripts/check-unsafe.py

ci-prerequisites:
	"$${PHERA_PHP:-php}" -n .github/scripts/check-prerequisites.php

ci-build:
	$(CARGO) build --release -p phera-cli

run: 
	$(CARGO) run -p phera-cli -- $(ARGS)

clean: 
	$(CARGO) clean

# The php-src tests are not in the repository: this fetches the ones
# tests/phpt/selected.txt names into tests/upstream/, from the checkout
# PHP_SRC names or from GitHub. Does nothing when they are already there.
upstream:
	PHP_SRC=$(PHP_SRC) tests/phpt/fetch-upstream.sh

phpt: upstream
	$(CARGO) test -p phera-cli --test phpt -- $(FILTER)

# Adds every php-src test that passes on real PHP and on Phera to
# tests/phpt/selected.txt (see tests/phpt/sweep.sh).
phpt-sweep:
	PHP_SRC=$(PHP_SRC) tests/phpt/sweep.sh

# Set PHP_SRC to a php-src checkout to compare against all of its tests.
phpt-lexer:
	PHERA_LEX_SCAN=$(PHP_SRC) $(CARGO) test -p phera-phpt --test lexer -- $(FILTER)
