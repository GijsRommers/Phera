<?php
// Includes files that only declare something, from every scope. A later
// request finds the classes that an earlier one linked.
$count = 0; $seen = [];
spl_autoload_register(function ($class) {
    global $count, $seen;
    $count++;
    $seen[] = $class . '<' . implode(',', array_map(fn($f) => (str_starts_with($f['function'], '{') ? '{}' : $f['function']) . '@' . basename($f['file'] ?? '-') . ':' . ($f['line'] ?? 0), debug_backtrace()));
    $file = __DIR__ . '/lib/' . $class . '.php';
    if (is_file($file)) { $result = include $file; $seen[] = var_export($result, true); }
});
set_error_handler(function ($no, $text, $file, $line) { global $seen; $seen[] = "$text@" . basename($file) . ":$line"; return true; });
function load($name) { $local = 'mine'; $ref = &$local; $got = include __DIR__ . "/lib/$name.php"; $ref .= '!'; return [$local, $got, array_keys(get_defined_vars())]; }
class Holder { public $x = 1; function load($name) { $result = require_once __DIR__ . "/lib/$name.php"; return [$this->x, $result, static::class]; } }
echo json_encode([load('Alone'), load('Functions'), load('Nothing'), (new Holder)->load('InMethod'), (new Holder)->load('InMethod')]), "\n";
$x = 5; $r = include __DIR__ . '/lib/AtGlobal.php'; echo $x, $r, isset($GLOBALS['x']) ? 'set' : 'unset', "\n";
echo (new Child)->name(), ' ', (new Titled)->name(), ' ', Suit::Hearts->name, ' ', two(), ' ', (new Several2)->n(), "\n";
new Reports;
echo json_encode([class_exists('Conditional'), class_exists('NoSuch'), (new Texts)->show()]), "\n";
echo json_encode($seen), $count, "\n";
echo implode(',', array_map('basename', get_included_files())), "\n";
echo implode(',', (function () { $own = array_slice(get_declared_classes(), -13); sort($own); return $own; })()), "\n", (new ReflectionClass('Child'))->getStartLine(), "\n";
try { load('Broken'); } catch (Error $e) { echo get_class($e), ' ', $e->getMessage(), ' ', basename($e->getFile()), $e->getLine(), "\n"; }
register_shutdown_function(function () { echo "\n", json_encode(array_slice(error_get_last(), 0, 2)), "\n"; });
echo json_encode((new ReflectionFunction('one'))->getFileName() === __DIR__ . '/lib/Functions.php'), "\n";
load('Alone');
