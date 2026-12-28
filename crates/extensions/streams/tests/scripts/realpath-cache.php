<?php
$cwd = getcwd();
mkdir('one');
mkdir('two');
file_put_contents('one/item', '1');
file_put_contents('two/item', '2');
symlink('one', 'link');
symlink('link/item', 'alias');
symlink('cycle', 'cycle');
clearstatcache(true);
var_dump(realpath_cache_get(), realpath_cache_size());
var_dump(realpath('missing'), realpath('cycle'), realpath_cache_size());
$start = time();
var_dump(realpath('alias') === "$cwd/one/item", realpath('alias/'));
$end = time();
$cache = realpath_cache_get();
foreach (['alias', 'link', 'link/item', 'one'] as $name) {
    $entry = $cache["$cwd/$name"];
    var_dump(array_keys($entry), is_numeric($entry['key']), $entry['is_dir'],
        substr($entry['realpath'], strlen($cwd)),
        $entry['expires'] >= $start + 120 && $entry['expires'] <= $end + 120);
}
$size = realpath_cache_size();
clearstatcache();
clearstatcache(true, 'alias');
var_dump($size === realpath_cache_size());
clearstatcache(true, "$cwd/alias");
var_dump(isset(realpath_cache_get()["$cwd/alias"]), isset(realpath_cache_get()["$cwd/link"]));
var_dump($size - realpath_cache_size() === 48 + strlen("$cwd/alias") + strlen("$cwd/one/item") + 2);
chdir('one');
var_dump(realpath('item') === "$cwd/one/item");
chdir('../two');
var_dump(realpath('item') === "$cwd/two/item");
chdir('..');
function cached() {
    var_dump(isset(realpath_cache_get()[getcwd() . '/one/item']));
}
realpath('one/item');
mkdir('new');
cached();
symlink('two', 'next');
cached();
@unlink('missing');
cached();
unlink('next');
cached();
realpath('one/item');
rename('two/item', 'two/renamed');
cached();
realpath('one/item');
rmdir('new');
cached();
clearstatcache(true);
is_file('one/item');
cached();
file_get_contents('one/item');
cached();
clearstatcache(true);
stream_resolve_include_path("$cwd/one/item");
cached();
clearstatcache(true);
(new SplFileInfo('one/item'))->getRealPath();
cached();
