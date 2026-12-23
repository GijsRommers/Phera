--TEST--
A trace of __toString() names the function whose argument is converted
--FILE--
<?php
class Text {
    function __construct(public $text = 'x') {}
    function __toString(): string {
        echo preg_replace('~/\S*?\.php~', 'here', (new Exception)->getTraceAsString()), "\n--\n";
        return $this->text;
    }
}
class Refused { function __toString(): string { throw new Exception('refused'); } }
function one(string $s) { return $s; }
function two(int $n, ?string $s = null, string ...$more) { return $s; }
function secret(#[SensitiveParameter] $password, string $s) { return $s; }
class Taker {
    public string $kept;
    function __construct(string $s) { $this->kept = $s; }
    function method(string $s) { return $s; }
    static function call(string $s) { return $s; }
    function closure() { return function (string $s) { return $s; }; }
    function __invoke(string $s) { return $s; }
}
$text = new Text;
one($text);
two(1, $text, 'a', $text);
secret('hidden', $text);
$taker = new Taker($text);
$taker->method($text);
Taker::call($text);
$taker->closure()($text);
$taker($text);
array_map('one', [$text]);
call_user_func('Taker::call', $text);
strlen($text);
foreach ([
    fn() => one(new Refused),
    fn() => $taker->method(new Refused),
    fn() => (function (): string { return new Refused; })(),
    fn() => (function (): string { return new Text('returned'); })(),
] as $run) {
    try {
        var_dump($run());
    } catch (Throwable $e) {
        do {
            echo get_class($e), ' ', $e->getMessage(), ' on line ', $e->getLine(), "\n", preg_replace('~/\S*?\.php~', 'here', $e->getTraceAsString()), "\n";
        } while ($e = $e->getPrevious());
    }
}
?>
--EXPECTF--
#0 here(10): Text->__toString()
#1 here(22): one(Object(Text))
#2 {main}
--
#0 here(11): Text->__toString()
#1 here(23): two(1, Object(Text), 'a', Object(Text))
#2 {main}
--
#0 here(11): Text->__toString()
#1 here(23): two(1, 'x', 'a', Object(Text))
#2 {main}
--
#0 here(12): Text->__toString()
#1 here(24): secret(Object(SensitiveParameterValue), Object(Text))
#2 {main}
--
#0 here(15): Text->__toString()
#1 here(25): Taker->__construct(Object(Text))
#2 {main}
--
#0 here(16): Text->__toString()
#1 here(26): Taker->method(Object(Text))
#2 {main}
--
#0 here(17): Text->__toString()
#1 here(27): Taker::call(Object(Text))
#2 {main}
--
#0 here(18): Text->__toString()
#1 here(28): Taker->{closure:Taker::closure():18}(Object(Text))
#2 {main}
--
#0 here(19): Text->__toString()
#1 here(29): Taker->__invoke(Object(Text))
#2 {main}
--
#0 here(10): Text->__toString()
#1 [internal function]: one(Object(Text))
#2 here(30): array_map('one', Array)
#3 {main}
--
#0 here(17): Text->__toString()
#1 here(31): Taker::call(Object(Text))
#2 {main}
--
#0 here(32): Text->__toString()
#1 {main}
--
Exception refused on line 9
#0 here(10): Refused->__toString()
#1 here(34): one(Object(Refused))
#2 here(40): {closure:here:34}()
#3 {main}
Exception refused on line 9
#0 here(16): Refused->__toString()
#1 here(35): Taker->method(Object(Refused))
#2 here(40): {closure:here:35}()
#3 {main}
TypeError {closure:{closure:%s:36}:36}(): Return value must be of type string, Refused returned on line 36
#0 here(36): {closure:{closure:here:36}:36}()
#1 here(40): {closure:here:36}()
#2 {main}
Exception refused on line 9
#0 here(36): Refused->__toString()
#1 here(36): {closure:{closure:here:36}:36}()
#2 here(40): {closure:here:36}()
#3 {main}
#0 here(37): Text->__toString()
#1 here(37): {closure:{closure:here:37}:37}()
#2 here(40): {closure:here:37}()
#3 {main}
--
string(8) "returned"
