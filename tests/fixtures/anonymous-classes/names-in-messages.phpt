--TEST--
Messages name an anonymous class without its file
--FILE--
<?php
set_error_handler(function ($number, $message) {
    echo "[$message] ";
    return true;
});
interface Named {}
$plain = fn() => new class {
    public int $typed = 1;
    public readonly int $once;
    private $hidden = 1;
    const ONE = 1;
    function method(int $x) {}
    private function secret() {}
};
$named = fn() => new class implements Named {
    public int $typed = 1;
    public readonly int $once;
    private $hidden = 1;
    function method(int $x) {}
    private function secret() {}
};
$cases = [
    '$o->created = 1', '$o->missing', '$o->typed = "x"', '$o->once = 5', '$o->once', '$o->hidden',
    '$o->method("x")', '$o->method()', '$o->secret()', '$o->missing()', '$o::missing()', '$o::MISSING', '$o::$missing',
    '$o()', '$o["x"]', '$o["x"] = 1', '(string) $o', '(int) $o', '$o + 1', 'strlen($o)', 'count($o)',
    '(function (int $x) {})($o)', '(function (): int { global $o; return $o; })()', 'clone $o', 'throw $o',
    'match ($o) {}', '[$o => 1]', '"abc"[$o]', 'abs($o)', 'call_user_func([$o, "missing"])', 'array_map([$o, "secret"], [1])',
    'iterator_to_array($o)', '$copy = &$o->once', 'array_sum([$o])', 'implode(",", [$o])', 'serialize($o)',
    '[$one] = $o', '["k" => $one] = $o', 'foreach ([$o] as [$one]) {}', '$o[] .= "x"', '[...$o]',
];
foreach ([$plain, $named] as $make) {
    foreach ($cases as $case) {
        $o = $make();
        echo $case, ': ';
        try {
            eval("$case;");
        } catch (Throwable $error) {
            echo get_class($error), ': ', preg_replace('/, called in.*? on line \d+/', '', $error->getMessage());
        }
        echo "\n";
    }
}
--EXPECTF--
$o->created = 1: [Creation of dynamic property class@anonymous::$created is deprecated] 
$o->missing: [Undefined property: class@anonymous::$missing] 
$o->typed = "x": TypeError: Cannot assign string to property class@anonymous::$typed of type int
$o->once = 5: Error: Cannot modify protected(set) readonly property class@anonymous::$once from global scope
$o->once: Error: Typed property class@anonymous::$once must not be accessed before initialization
$o->hidden: Error: Cannot access private property class@anonymous::$hidden
$o->method("x"): TypeError: class@anonymous(): Argument #1 ($x) must be of type int, string given
$o->method(): ArgumentCountError: Too few arguments to function class@anonymous::method(), 0 passed in %s(36) : eval()'d code on line 1 and exactly 1 expected
$o->secret(): Error: Call to private method class@anonymous::secret() from global scope
$o->missing(): Error: Call to undefined method class@anonymous::missing()
$o::missing(): Error: Call to undefined method class@anonymous::missing()
$o::MISSING: Error: Undefined constant class@anonymous::MISSING
$o::$missing: Error: Access to undeclared static property class@anonymous::$missing
$o(): Error: Object of type class@anonymous is not callable
$o["x"]: Error: Cannot use object of type class@anonymous as array
$o["x"] = 1: Error: Cannot use object of type class@anonymous as array
(string) $o: Error: Object of class class@anonymous could not be converted to string
(int) $o: [Object of class class@anonymous could not be converted to int] 
$o + 1: TypeError: Unsupported operand types: class@anonymous + int
strlen($o): TypeError: strlen(): Argument #1 ($string) must be of type string, class@anonymous given
count($o): TypeError: count(): Argument #1 ($value) must be of type Countable|array, class@anonymous given
(function (int $x) {})($o): TypeError: {closure:%s(36) : eval()'d code:1}(): Argument #1 ($x) must be of type int, class@anonymous given
(function (): int { global $o; return $o; })(): TypeError: {closure:%s(36) : eval()'d code:1}(): Return value must be of type int, class@anonymous returned
clone $o: 
throw $o: Error: Cannot throw objects that do not implement Throwable
match ($o) {}: UnhandledMatchError: Unhandled match case of type class@anonymous
[$o => 1]: TypeError: Cannot access offset of type class@anonymous on array
"abc"[$o]: TypeError: Cannot access offset of type class@anonymous on string
abs($o): TypeError: abs(): Argument #1 ($num) must be of type int|float, class@anonymous given
call_user_func([$o, "missing"]): TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class class@anonymous does not have a method "missing"
array_map([$o, "secret"], [1]): TypeError: array_map(): Argument #1 ($callback) must be a valid callback or null, cannot access private method class@anonymous::secret()
iterator_to_array($o): TypeError: iterator_to_array(): Argument #1 ($iterator) must be of type Traversable|array, class@anonymous given
$copy = &$o->once: Error: Cannot indirectly modify readonly property class@anonymous::$once
array_sum([$o]): [array_sum(): Addition is not supported on type class@anonymous] 
implode(",", [$o]): Error: Object of class class@anonymous could not be converted to string
serialize($o): Exception: Serialization of 'class@anonymous' is not allowed
[$one] = $o: Error: Cannot use object of type class@anonymous as array
["k" => $one] = $o: Error: Cannot use object of type class@anonymous as array
foreach ([$o] as [$one]) {}: Error: Cannot use object of type class@anonymous as array
$o[] .= "x": Error: Cannot use object of type class@anonymous as array
[...$o]: TypeError: Only arrays and Traversables can be unpacked, class@anonymous given
$o->created = 1: [Creation of dynamic property Named@anonymous::$created is deprecated] 
$o->missing: [Undefined property: Named@anonymous::$missing] 
$o->typed = "x": TypeError: Cannot assign string to property Named@anonymous::$typed of type int
$o->once = 5: Error: Cannot modify protected(set) readonly property Named@anonymous::$once from global scope
$o->once: Error: Typed property Named@anonymous::$once must not be accessed before initialization
$o->hidden: Error: Cannot access private property Named@anonymous::$hidden
$o->method("x"): TypeError: Named@anonymous(): Argument #1 ($x) must be of type int, string given
$o->method(): ArgumentCountError: Too few arguments to function Named@anonymous::method(), 0 passed in %s(36) : eval()'d code on line 1 and exactly 1 expected
$o->secret(): Error: Call to private method Named@anonymous::secret() from global scope
$o->missing(): Error: Call to undefined method Named@anonymous::missing()
$o::missing(): Error: Call to undefined method Named@anonymous::missing()
$o::MISSING: Error: Undefined constant Named@anonymous::MISSING
$o::$missing: Error: Access to undeclared static property Named@anonymous::$missing
$o(): Error: Object of type Named@anonymous is not callable
$o["x"]: Error: Cannot use object of type Named@anonymous as array
$o["x"] = 1: Error: Cannot use object of type Named@anonymous as array
(string) $o: Error: Object of class Named@anonymous could not be converted to string
(int) $o: [Object of class Named@anonymous could not be converted to int] 
$o + 1: TypeError: Unsupported operand types: Named@anonymous + int
strlen($o): TypeError: strlen(): Argument #1 ($string) must be of type string, Named@anonymous given
count($o): TypeError: count(): Argument #1 ($value) must be of type Countable|array, Named@anonymous given
(function (int $x) {})($o): TypeError: {closure:%s(36) : eval()'d code:1}(): Argument #1 ($x) must be of type int, Named@anonymous given
(function (): int { global $o; return $o; })(): TypeError: {closure:%s(36) : eval()'d code:1}(): Return value must be of type int, Named@anonymous returned
clone $o: 
throw $o: Error: Cannot throw objects that do not implement Throwable
match ($o) {}: UnhandledMatchError: Unhandled match case of type Named@anonymous
[$o => 1]: TypeError: Cannot access offset of type Named@anonymous on array
"abc"[$o]: TypeError: Cannot access offset of type Named@anonymous on string
abs($o): TypeError: abs(): Argument #1 ($num) must be of type int|float, Named@anonymous given
call_user_func([$o, "missing"]): TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Named@anonymous does not have a method "missing"
array_map([$o, "secret"], [1]): TypeError: array_map(): Argument #1 ($callback) must be a valid callback or null, cannot access private method Named@anonymous::secret()
iterator_to_array($o): TypeError: iterator_to_array(): Argument #1 ($iterator) must be of type Traversable|array, Named@anonymous given
$copy = &$o->once: Error: Cannot indirectly modify readonly property Named@anonymous::$once
array_sum([$o]): [array_sum(): Addition is not supported on type Named@anonymous] 
implode(",", [$o]): Error: Object of class Named@anonymous could not be converted to string
serialize($o): Exception: Serialization of 'Named@anonymous' is not allowed
[$one] = $o: Error: Cannot use object of type Named@anonymous as array
["k" => $one] = $o: Error: Cannot use object of type Named@anonymous as array
foreach ([$o] as [$one]) {}: Error: Cannot use object of type Named@anonymous as array
$o[] .= "x": Error: Cannot use object of type Named@anonymous as array
[...$o]: TypeError: Only arrays and Traversables can be unpacked, Named@anonymous given
