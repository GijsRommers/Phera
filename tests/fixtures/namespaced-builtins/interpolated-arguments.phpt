--TEST--
An interpolated string as the argument of a built-in in a namespace: evaluated once, in PHP's order, with its warnings, calls and destructors
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
// The guarded form of a built-in call compiles its arguments once more. An
// interpolated string among them is evaluated once, in PHP's order, with the
// same warnings, calls and destructors.
namespace App;
set_error_handler(function ($code, $text, $file, $line) { echo "[$text:$line]"; return true; });
final class Named {
    public array $parts = ['k' => 'key', 2 => 'two'];
    public ?Named $next = null;
    public function __construct(public string $name) {}
    public function name(string $more = ''): string { echo "<$this->name$more>"; return $this->name; }
    public function other(string $name): Named { return new Named($name); }
    public function __toString(): string { echo "($this->name)"; if ($this->name === 'bad') { throw new \RuntimeException('no text'); } return $this->name; }
    public function __destruct() { echo "~$this->name"; }
}
function keys(Named $object, string $a, array $values, int $n): string {
    $found = '';
    $found .= array_key_exists("{$a}.{$object->name}", $values) ? 'A' : '-';
    $found .= array_key_exists("$a.$object->name.{$object->parts['k']}$object->name", $values) ? 'B' : '-';
    $found .= str_contains("x{$object->name('!')}$n", "$n") ? 'C' : '-';
    $found .= strlen("$object-$object->name-$n");
    $found .= in_array("{$object->parts[$n]}", ["tw{$object->parts['k'][-1]}", "two"], true) ? 'D' : '-';
    $found .= strtoupper(<<<TEXT
        {$object->next?->name}line $values[x] $n
          last {$object->name(more: "?")}
        TEXT);
    return $found;
}
$object = new Named('one');
for ($round = 0; $round < 3; $round++) {
    echo keys($object, 'a', ['a.one' => 1, 'x' => 'ix'], 2), "\n";
}
// A temporary object dies after its text is taken, before the next argument.
function temporary(): int { return strlen("{$GLOBALS['object']->other('t1')}") + substr_count("a{$GLOBALS['object']->other('t2')}a", "{$GLOBALS['object']->name('s')}"); }
echo temporary(), "\n";
function parts($list, $object): void {
    echo strlen("$missing|$list|{$list['none']}|{$object->none}"),
        is_string("$list") ? 's' : '-', is_null("$object") ? 'n' : '-', "\n";
    if (is_null("$object->name") || !is_numeric("{$object->parts[2]}")) { echo "condition\n"; }
}
parts([1], $object); parts([1], $object);
foreach (['bad', 'good'] as $name) {
    try { echo strlen("before {$object->other($name)} after"), "\n"; }
    catch (\RuntimeException $e) { echo $e->getMessage(), ':', $e->getLine(), ' ', $e->getTrace()[0]['function'], "\n"; }
}
unset($e);
// The argument declares the function: this call keeps the built-in, a later one does not.
final class Late { public function __toString(): string {
    if (!\function_exists('App\ucfirst')) { function ucfirst($text) { return "mine($text)"; } }
    return 'late';
} }
function late($value) { return ucfirst("$value!"); }
function later($value) { return ucfirst("$value!"); }
$late = new Late; echo late($late), late($late), later($late), "\n";
function trim(&$text) { return $text; }
try { echo trim("a$round"), "\n"; } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { echo str_repeat("a$round", -$round), "\n"; } catch (\ValueError $e) { echo $e->getMessage(), ' ', $e->getLine(), ' ', json_encode($e->getTrace()[0]['args'] ?? null), "\n"; }
echo "end\n";
--EXPECT--
<one!>(one)<one?>A-C9DLINE IX 2
  LAST ONE
<one!>(one)<one?>A-C9DLINE IX 2
  LAST ONE
<one!>(one)<one?>A-C9DLINE IX 2
  LAST ONE
(t1)~t1(t2)~t2<ones>2
[Undefined variable $missing:37][Array to string conversion:37][Undefined array key "none":37][Undefined property: App\Named::$none:37]8[Array to string conversion:38]s(one)-
condition
[Undefined variable $missing:37][Array to string conversion:37][Undefined array key "none":37][Undefined property: App\Named::$none:37]8[Array to string conversion:38]s(one)-
condition
(bad)~badno text:13 __toString
(good)~good17
Late!Late!mine(late!)
App\trim(): Argument #1 ($text) could not be passed by reference
str_repeat(): Argument #2 ($times) must be greater than or equal to 0 57 ["a3",-3]
end
~one
