<?php
$cwd = getcwd();

clearstatcache(true);
var_dump(file_put_contents('created', 'x'));
$cache = realpath_cache_get();
var_dump(isset($cache[$cwd]), isset($cache["$cwd/created"]));
var_dump(file_get_contents('created'), isset(realpath_cache_get()["$cwd/created"]));

clearstatcache(true);
var_dump(@file_get_contents('absent'));
$cache = realpath_cache_get();
var_dump(isset($cache[$cwd]), isset($cache["$cwd/absent"]));

clearstatcache(true);
var_dump(stream_resolve_include_path('file://' . __FILE__) === __FILE__);
$cache = realpath_cache_get();
var_dump(isset($cache[__FILE__]), isset($cache['file://' . __FILE__]));

// A failed strict lookup must not admit parents as a stream open does.
clearstatcache(true);
var_dump(realpath('absent'), stream_resolve_include_path("file://$cwd/absent"));
var_dump(isset(realpath_cache_get()[$cwd]));

mkdir('sub');
symlink('sub', 'link');
clearstatcache(true);
var_dump(@file_get_contents('link/missing/leaf'));
$cache = realpath_cache_get();
var_dump($cache["$cwd/link"]['realpath'] === "$cwd/sub", $cache["$cwd/link"]['is_dir']);
var_dump(isset($cache["$cwd/link/missing"]), isset($cache["$cwd/link/missing/leaf"]));
var_dump(@file_put_contents('link/trailing/', 'x'), file_exists('sub/trailing'));
