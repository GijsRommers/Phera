#!/usr/bin/env bash
# Use the same slim timezone database as the official PHP build.
set -euo pipefail

php_binary=$(command -v php)
if [[ $("$php_binary" -n -r 'echo timezone_version_get();') == 2026.6 ]]; then
    exit 0
fi

directory=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/phera-date-oracle.XXXXXX")
cd "$directory"
# pecl.php.net drops a download now and then; a few more tries cost nothing.
curl --fail --silent --show-error --location \
    --retry 5 --retry-all-errors --retry-delay 5 --connect-timeout 20 --max-time 120 \
    https://pecl.php.net/get/timezonedb-2026.6.tgz --output timezonedb.tgz
echo '17241d407602c04083b27d469b9c3362558bdac5e62b5940ac3dfdc430686d00  timezonedb.tgz' \
    | sha256sum --check
tar -xzf timezonedb.tgz
cd timezonedb-2026.6
phpize
CPPFLAGS="${CPPFLAGS:-} -DTIMELIB_SUPPORT_SLIM_FILE" \
    ./configure --with-php-config="$(command -v php-config)"
make -j2
echo "PHERA_PHP_TIMEZONEDB=$PWD/modules/timezonedb.so" >> "$GITHUB_ENV"
