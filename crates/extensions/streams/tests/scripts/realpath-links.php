<?php
$cwd = getcwd();
mkdir('target');
file_put_contents('file', 'x');

clearstatcache(true);
var_dump(symlink('target', 's'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/target"]), isset($cache["$cwd/s"]));
var_dump($cache["$cwd/target"]['is_dir'], readlink('s'));

clearstatcache(true);
var_dump(link('file', 'hard'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/file"]), isset($cache["$cwd/hard"]));
var_dump($cache["$cwd/file"]['is_dir'], file_get_contents('hard'));

// A relative symbolic target starts at the expanded link directory.
file_put_contents('target/file', 'nested');
clearstatcache(true);
var_dump(symlink('file', 's/nested'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/target/file"]), isset($cache["$cwd/file"]));
var_dump(isset($cache["$cwd/target/nested"]), readlink('s/nested'), file_get_contents('s/nested'));

// A hard link still resolves the target against the request cwd.
clearstatcache(true);
var_dump(link('file', 'target/other'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/file"]), isset($cache["$cwd/target/file"]));
var_dump(isset($cache["$cwd/target/other"]), file_get_contents('target/other'));

clearstatcache(true);
var_dump(symlink('missing', 'target/dangling'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/target"]), isset($cache["$cwd/target/missing"]));
var_dump(isset($cache["$cwd/target/dangling"]), readlink('target/dangling'));

// Both existing operands are expanded before the OS reports EEXIST.
clearstatcache(true);
var_dump(@link('file', 'hard'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/file"]), isset($cache["$cwd/hard"]));

clearstatcache(true);
var_dump(@symlink('', 'empty'), is_link('empty'));

// The host's link(2) determines whether a source symlink is followed.
clearstatcache(true);
var_dump(link('s/nested', 'copy'));
$cache = realpath_cache_get();
var_dump(isset($cache["$cwd/s/nested"]), isset($cache["$cwd/copy"]), is_link('copy'));
