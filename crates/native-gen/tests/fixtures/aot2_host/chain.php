<?php
function echoWord(string $word): string { return $word; }
function makeWord(string $key): string {
    return echoWord($key . "xyz");
}
function matchWord(string $pattern, string $key) {
    $word = makeWord($key);
    $matches = ["old"];
    $saved = $matches;
    $ok = preg_match($pattern, $word, $matches);
    return [$ok, $matches, $saved, preg_last_error()];
}
function relay(string $pattern, string $s) {
    return matchWord($pattern, $s);
}
set_error_handler(function ($severity, $message) {
    echo "warning ", $severity, " ", implode("/", array_column(debug_backtrace(), "function")), "\n";
    return true;
});
foreach (['/^(a+)/', '/^z/', '/[/', '/./u'] as $pattern) {
    var_dump(relay($pattern, "aaaa"));
}
var_dump(relay('/./u', "\xff"));
restore_error_handler();

// A diagnostic can throw after the native consumed its inputs.
set_error_handler(function () { throw new RuntimeException("captured"); });
try { relay('/[/', "aaaa"); }
catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
finally { restore_error_handler(); }
var_dump(relay('/^(b+)/', "bb"));

// A forwarding call still owes the caller's return conversion and finally.
function asNumber(string $word): int { return strlen($word); }
function asFloat(string $key): float { return asNumber(makeWord($key)); }
function asInt(string $key): int { return makeWord($key); }
function cleanup(string $key) {
    try { return makeWord($key); }
    finally { echo "done\n"; }
}
var_dump(asFloat("ab"), cleanup("test"));
try { asInt("abc"); }
catch (TypeError $e) { echo $e->getMessage(), "\n"; }

trait Stamp {}
interface Tagged {}
class RootTag implements Tagged {}
class ItemTag extends RootTag { use Stamp; }
function relations($item) {
    return [class_uses($item), class_implements($item, false), class_parents($item)];
}
var_dump(relations("itemtag"), relations(new ItemTag()));
spl_autoload_register(function ($name) {
    echo "loading ", $name, "\n";
    if ($name === "LateTag") { class LateTag extends ItemTag {} }
});
var_dump(relations("LateTag"));

trait ExtraStamp { use Stamp; }
class LabeledTag { use ExtraStamp; }
function nestedTraits($item): array {
    $names = class_uses($item);
    foreach ($names as $name) {
        $names += nestedTraits($name);
    }
    return $names;
}
var_dump(nestedTraits("LabeledTag"));
function joinKeys(array $a, array $b) {
    $saved = $a;
    $a += $b;
    return [$saved, $a, $b + $a];
}
$cell = "original";
$joined = joinKeys([3 => "left"], [3 => "right", 7 => &$cell]);
$cell = "changed";
var_dump($joined);

// The input must be read before the output variable changes.
function sharedSubject(string $pattern, string $text) {
    $result = $text;
    $ok = preg_match($pattern, $result, $result);
    return [$ok, $result, $text];
}
var_dump(sharedSubject('/^(a+)/', str_repeat('a', 12)));

// A release can reenter PHP while the first call commits its output.
class PreviousOutput {
    function __destruct() {
        preg_match('/(inside)/', 'inside', $m);
        echo $m[1], "\n";
    }
}
function replaceOutput(string $pattern, string $text) {
    $m = [new PreviousOutput];
    $ok = preg_match($pattern, $text, $m);
    echo "after\n";
    return [$ok, $m, $pattern, $text];
}
var_dump(replaceOutput('/(test)/', str_repeat('test', 3)));
