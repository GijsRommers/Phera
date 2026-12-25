--TEST--
defined() and constant() with names of every kind
--FILE--
<?php
namespace App { const LIMIT = 5; }
namespace {
class Settings { const SIZE = 3; private const HIDDEN = 4; }
define('App\\Depth', [1, 2]);
define('plain', 1.5);
function look($name) {
    echo json_encode($name), ' ', json_encode(defined($name)), ' ';
    try { echo json_encode(constant($name)), "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
foreach (['App\\LIMIT', '\\App\\LIMIT', 'App\\Depth', 'App\\limit', 'plain', 'PLAIN', '\\plain', 'true', '\\TRUE', 'Null', 'App\\true',
    'PHP_VERSION_ID', 'php_version_id', 'Settings::SIZE', 'Settings::HIDDEN', 'Settings::NONE', '', '\\', "\xff"] as $name) {
    if ($name === 'PHP_VERSION_ID') { var_dump(defined($name), constant($name) === PHP_VERSION_ID); continue; }
    if ($name === "\xff") { var_dump(defined($name)); continue; }
    look($name);
}
var_dump(defined('late'));
define('late', 'now');
var_dump(defined('late'), constant('late'));
}
--EXPECT--
"App\\LIMIT" true 5
"\\App\\LIMIT" true 5
"App\\Depth" true [1,2]
"App\\limit" false Undefined constant "App\limit"
"plain" true 1.5
"PLAIN" false Undefined constant "PLAIN"
"\\plain" true 1.5
"true" true true
"\\TRUE" true true
"Null" true null
"App\\true" false Undefined constant "App\true"
bool(true)
bool(true)
"php_version_id" false Undefined constant "php_version_id"
"Settings::SIZE" true 3
"Settings::HIDDEN" false Cannot access private constant Settings::HIDDEN
"Settings::NONE" false Undefined constant Settings::NONE
"" false Undefined constant ""
"\\" false Undefined constant ""
bool(false)
bool(false)
bool(true)
string(3) "now"
