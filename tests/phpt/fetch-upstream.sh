#!/usr/bin/env bash
# Puts the php-src tests that `make phpt` runs into tests/upstream/.
#
#   tests/phpt/fetch-upstream.sh             the selected tests and their support files
#   tests/phpt/fetch-upstream.sh --tree DIR  every file of the test directories, into DIR
#
# The files come from one commit of php-src, named below. They are read from
# the checkout PHP_SRC names when it has that commit, and from GitHub
# otherwise (about 10 MB). Nothing is done when tests/upstream/ is up to date.
#
# A file that is already in tests/upstream/ and was not put there by this
# script is ours (git tracks it): a test changed for Phera, or one taken from
# another PHP version. It is never replaced.
set -euo pipefail

# Tag php-8.5.12. To compare with another PHP version: change the commit, then
# run tests/phpt/sweep.sh.
commit=136e049ac10b032c83018e65b63b6df858943750
directories="Zend/tests tests ext/standard/tests ext/json/tests ext/pcre/tests ext/ctype/tests ext/hash/tests ext/random/tests"
# A support file larger than this (a browscap.ini, a font) is not taken.
largest_support_file=256k
repository=${PHP_SRC_URL:-https://github.com/php/php-src}

root=$(cd "$(dirname "$0")/../.." && pwd)
upstream=$root/tests/upstream
selection=$root/tests/phpt/selected.txt

# Writes every file of the test directories at the commit, and LICENSE, into $1.
export_tree() {
  local destination=$1 directory patterns=(/LICENSE)
  mkdir -p "$destination"
  if [ -n "${PHP_SRC:-}" ] && git -C "$PHP_SRC" cat-file -e "$commit^{commit}" 2>/dev/null; then
    # shellcheck disable=SC2086  # the directories are separate arguments
    git -C "$PHP_SRC" archive "$commit" $directories LICENSE | tar -x -C "$destination"
    return
  fi
  if [ -n "${PHP_SRC:-}" ]; then
    echo "$PHP_SRC does not have commit $commit; fetching it from $repository" >&2
  fi
  for directory in $directories; do
    patterns+=("/$directory/")
  done
  git init -q "$destination"
  git -C "$destination" remote add origin "$repository"
  git -C "$destination" config remote.origin.promisor true
  git -C "$destination" config remote.origin.partialclonefilter blob:none
  git -C "$destination" sparse-checkout set --no-cone "${patterns[@]}"
  git -C "$destination" fetch -q --depth 1 --filter=blob:none origin "$commit"
  git -C "$destination" -c advice.detachedHead=false -c core.autocrlf=false checkout -q FETCH_HEAD
  rm -rf "$destination/.git"
}

if [ "${1:-}" = --tree ]; then
  export_tree "${2:?usage: tests/phpt/fetch-upstream.sh --tree <directory>}"
  exit
fi

# The first line of the stamp says what was fetched; the other lines name the
# files this script wrote.
stamp=$upstream/.fetched
key="$commit $(cksum <"$selection")"
if [ "$(head -n 1 "$stamp" 2>/dev/null)" = "$key" ]; then
  exit
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/phera-upstream.XXXXXX")
trap 'rm -rf "$work"' EXIT
echo "fetching the php-src tests of ${commit:0:12} into tests/upstream/"
export_tree "$work/tree"

files_of() {
  (cd "$1" && find . -type f | sed 's#^\./##' | LC_ALL=C sort)
}
# Ours: what is in the directory and was not written by an earlier run.
mkdir -p "$upstream"
{ tail -n +2 "$stamp" 2>/dev/null || true; echo .fetched; } | LC_ALL=C sort >"$work/fetched-before"
files_of "$upstream" | LC_ALL=C comm -23 - "$work/fetched-before" >"$work/ours"
files_of "$work/tree" >"$work/theirs"
{ grep -v -e '^#' -e '^$' "$selection" || true; } | LC_ALL=C sort -u >"$work/selected"

# The selected tests, and every small file that is not a test: tests include
# them from their own directory, from a subdirectory or from a sibling, so
# picking by test does not work. There are a few hundred, half a megabyte.
{
  cat "$work/selected"
  (cd "$work/tree" && find . -type f ! -name '*.phpt' -size "-$largest_support_file" | sed 's#^\./##')
} | LC_ALL=C sort -u | LC_ALL=C comm -23 - "$work/ours" >"$work/wanted"

LC_ALL=C comm -23 "$work/wanted" "$work/theirs" >"$work/missing"
if [ -s "$work/missing" ]; then
  echo "tests/phpt/selected.txt names tests that are neither in tests/upstream/ nor in php-src at $commit:" >&2
  cat "$work/missing" >&2
  exit 1
fi

# What an earlier run wrote goes first, so that a test that left the
# selection, or the commit, also leaves the directory.
(cd "$upstream" && tr '\n' '\0' <"$work/fetched-before" | xargs -0 rm -f)
find "$upstream" -type d -empty -delete
mkdir -p "$upstream"
tar -C "$work/tree" -cf - -T "$work/wanted" | tar -C "$upstream" -xf -
{ echo "$key"; cat "$work/wanted"; } >"$stamp"
echo "fetched $(wc -l <"$work/wanted" | tr -d ' ') files"
