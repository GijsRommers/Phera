# Tests from php-src

`tests/phpt/fetch-upstream.sh` puts the php-src tests that `make phpt`
runs here: those `tests/phpt/selected.txt` lists and the files they
include, from the php-src commit that script names. They are covered by
the PHP License in `LICENSE` and are not kept in this repository.

The tests git does track here are ours, and the fetch never replaces
them: tests changed for Phera (an `--XFAIL--` section, Unix line
endings) and tests taken from another PHP version. `git add -f` adds
another. `tests/phpt/sweep.sh` adds every test that newly passes to the
selection.

The last sweep of each directory: real PHP and Phera on every test in it.
"Usable" is what real PHP passes under our runner; the rest needs a
section the runner does not implement or an extension that is not loaded.

| Directory | Tests | Usable | Phera passes | Share of usable |
| --- | ---: | ---: | ---: | ---: |
| `Zend/tests` | 5396 | 4981 | 1706 | 34% |
| `ext/ctype/tests` | 49 | 46 | 46 | 100% |
| `ext/hash/tests` | 83 | 80 | 50 | 62% |
| `ext/json/tests` | 94 | 78 | 59 | 75% |
| `ext/pcre/tests` | 174 | 143 | 125 | 87% |
| `ext/random/tests` | 69 | 68 | 22 | 32% |
| `ext/standard/tests` | 3880 | 2843 | 1180 | 41% |
| `tests` | 895 | 648 | 353 | 54% |
