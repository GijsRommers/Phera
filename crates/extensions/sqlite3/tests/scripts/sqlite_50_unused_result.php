<?php
// query() and querySingle() run every statement if their result is not used.
$db = new SQLite3(':memory:');
$db->exec('CREATE TABLE t(x)');
$rows = function ($label) use ($db) { echo $label, ' ', $db->querySingle('SELECT group_concat(x) FROM t'), "\n"; $db->exec('DELETE FROM t'); };
class Sub extends SQLite3 { function q($s) { parent::query($s); } function r($s) { return parent::query($s); } function query($s): SQLite3Result|false { return parent::query($s); } }
$two = fn($a) => "INSERT INTO t VALUES($a); INSERT INTO t VALUES($a+1)";
$db->query($two(1)); $rows('plain');
$x = $db->query($two(1)); $rows('assigned');
@$db->query($two(1)); $rows('silenced');
(void) $db->query($two(1)); $rows('void');
$db?->query($two(1)); $rows('nullsafe');
$m = 'query'; $db->$m($two(1)); $rows('dynamic name');
$db->querySingle($two(1)); $rows('single');
$x = $db->querySingle($two(1)); $rows('single used');
call_user_func([$db, 'query'], $two(1)); $rows('call_user_func');
array_map([$db, 'query'], [$two(1)]); $rows('array_map');
array_map($db->query(...), [$two(1)]); $rows('array_map fcc');
($db->query(...))($two(1)); $rows('closure');
[$db, 'query']($two(1)); $rows('array callable');
true && $db->query($two(1)); $rows('and');
true ? $db->query($two(1)) : 0; $rows('ternary');
for ($i = 0, $db->query($two(1)); $i < 1; $i++, $db->query($two(3))); $rows('for');
$db->query(query: $two(1)) ; $rows('named');
$db->query(...[$two(1)]); $rows('spread');
$f = fn() => $db->query($two(1)); $f(); $rows('arrow');
match (true) { default => $db->query($two(1)) }; $rows('match');
if ($db->query($two(1))) $rows('if');
(function () use ($db, $two) { $db->query($two(1)); })(); $rows('in function');
$s = new Sub(':memory:'); $s->exec('CREATE TABLE t(x)');
$s->q($two(1)); echo $s->querySingle('SELECT group_concat(x) FROM t'), "\n"; $s->exec('DELETE FROM t');
$s->r($two(1)); echo $s->querySingle('SELECT group_concat(x) FROM t'), "\n"; $s->exec('DELETE FROM t');
$s->query($two(1)); echo $s->querySingle('SELECT group_concat(x) FROM t'), "\n";
$db->query('SELECT 1; bad sql'); echo $db->lastErrorCode(), $db->lastErrorMsg(), "\n";
$db->query('bad sql'); echo $db->lastErrorCode(), $db->lastErrorMsg(), "\n";
$db->querySingle('bad sql'); echo $db->lastErrorCode(), $db->lastErrorMsg(), "\n";
$db->querySingle("INSERT INTO t VALUES (7); SELECT x FROM missing"); $rows('partial');
$db->enableExceptions(true);
foreach (['query', 'querySingle'] as $m) try { $db->$m('INSERT INTO missing VALUES (1); SELECT 2'); } catch (Exception $e) { echo get_class($e), $e->getCode(), $e->getMessage(), $e->getLine(), "\n"; }
