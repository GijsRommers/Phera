--TEST--
A function that PHP has cannot be declared again
--FILE--
<?php
// A polyfill for a function that PHP has must not be declared, one for
// another function must.
if (!function_exists('stat')) { function stat() { return 'polyfill'; } }
if (!function_exists('not_in_php')) { function not_in_php() { return 'declared'; } }
var_dump(is_array(stat(__FILE__)), not_in_php());

// Each case ends the script, so it gets its own process.
function run(string $code): string
{
    $file = sys_get_temp_dir() . '/redeclared-' . getmypid() . '.php';
    $include = "$file.inc";
    file_put_contents($include, "<?php\n\nfunction stat() {}\necho 'included';");
    file_put_contents($file, str_replace('INCLUDE', "include '$include'", "<?php\n$code"));
    $process = proc_open([PHP_BINARY, $file], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    $output = stream_get_contents($pipes[1]);
    $status = proc_close($process);
    unlink($file);
    unlink($include);
    $output = str_replace([$include, $file], ['INCLUDED', 'FILE'], $output);
    return trim(preg_replace('/\s+/', ' ', $output)) . " ($status)";
}

foreach ([
    "echo 1;\nfunction stat() {}",
    "echo 1;\nfunction StrLen() {}",
    "function function_exists() {}",
    "function compact() {}",
    "echo 1;\nif (true) {\n    function Min() {}\n}\necho 2;",
    "function outer() {\n    function array_map() {}\n}\necho 1;\nouter();\necho 2;",
    "echo 1;\ntry { INCLUDE; } catch (Throwable) { echo 'caught'; } finally { echo 'finally'; }",
    "register_shutdown_function(function () { echo 'shutdown'; });\nINCLUDE;",
    "echo 1;\neval('function strrev() {}');\necho 2;",
    "namespace Mine;\nfunction stat() { return 'mine'; }\necho stat();",
    "class A { function strlen() { return 'method'; } }\necho (new A)->strlen();",
    "namespace Phera\\Http;\nfunction serve() { return 'mine'; }\necho serve();",
    "function a() {}\nfunction A() {}",
    "function a()\n{\n    return 1;\n}\nif (true) {\n    function A() {}\n}",
    "function a() {}\nfunction b() {}\nfunction a() {}",
] as $code) {
    echo str_replace("\n", ' ', $code), "\n    ", run($code), "\n";
}
?>
--EXPECT--
bool(true)
string(8) "declared"
echo 1; function stat() {}
    Fatal error: Cannot redeclare function stat() in FILE on line 3 Stack trace: #0 {main} (255)
echo 1; function StrLen() {}
    Fatal error: Cannot redeclare function StrLen() in FILE on line 3 Stack trace: #0 {main} (255)
function function_exists() {}
    Fatal error: Cannot redeclare function function_exists() in FILE on line 2 Stack trace: #0 {main} (255)
function compact() {}
    Fatal error: Cannot redeclare function compact() in FILE on line 2 Stack trace: #0 {main} (255)
echo 1; if (true) {     function Min() {} } echo 2;
    1 Fatal error: Cannot redeclare function Min() in FILE on line 4 Stack trace: #0 {main} (255)
function outer() {     function array_map() {} } echo 1; outer(); echo 2;
    1 Fatal error: Cannot redeclare function array_map() in FILE on line 3 Stack trace: #0 FILE(6): outer() #1 {main} (255)
echo 1; try { INCLUDE; } catch (Throwable) { echo 'caught'; } finally { echo 'finally'; }
    1 Fatal error: Cannot redeclare function stat() in INCLUDED on line 3 Stack trace: #0 {main} (255)
register_shutdown_function(function () { echo 'shutdown'; }); INCLUDE;
    Fatal error: Cannot redeclare function stat() in INCLUDED on line 3 Stack trace: #0 {main} shutdown (255)
echo 1; eval('function strrev() {}'); echo 2;
    1 Fatal error: Cannot redeclare function strrev() in FILE(3) : eval()'d code on line 1 Stack trace: #0 {main} (255)
namespace Mine; function stat() { return 'mine'; } echo stat();
    mine (0)
class A { function strlen() { return 'method'; } } echo (new A)->strlen();
    method (0)
namespace Phera\Http; function serve() { return 'mine'; } echo serve();
    mine (0)
function a() {} function A() {}
    Fatal error: Cannot redeclare function A() (previously declared in FILE:2) in FILE on line 3 Stack trace: #0 {main} (255)
function a() {     return 1; } if (true) {     function A() {} }
    Fatal error: Cannot redeclare function A() (previously declared in FILE:2) in FILE on line 7 Stack trace: #0 {main} (255)
function a() {} function b() {} function a() {}
    Fatal error: Cannot redeclare function a() (previously declared in FILE:2) in FILE on line 4 Stack trace: #0 {main} (255)
