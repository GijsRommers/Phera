--TEST--
Arguments convert, and classes of callables load, once and in the order of the parameters
--FILE--
<?php
// The same without strict types: arguments convert once, in their order.
spl_autoload_register(function ($class) { echo "  load $class\n"; if (str_starts_with($class, 'Lazy')) eval("class $class { static function go() {} }"); });
set_error_handler(function ($number, $message, $file, $line) { echo "  handler: $message at $line\n"; return true; });
class Name { function __construct(public $name) {} function __toString(): string { echo "  text of $this->name\n"; return $this->name; } }
function all(int $number, string $text, callable $call, ?string $other = null, callable|string ...$more) { return [$number, $text, $other, count($more)]; }
function back($value): callable|string|null { return $value; }
function text($value): string|callable { try { return $value; } finally { echo "  finally\n"; } }
class Bad { function __toString(): string { throw new Exception('no text'); } }
function show($title, $run) {
    echo "$title\n";
    try { echo '  ', json_encode($run()), "\n"; }
    catch (Throwable $error) { do { echo '  ', get_class($error), ': ', preg_replace('/, called in .*/', '', $error->getMessage()), ' at ', $error->getLine(), "\n"; } while ($error = $error->getPrevious()); }
}
show('order', fn() => all(1.5, new Name('a'), ['LazyA', 'go'], new Name('b'), ['LazyB', 'go'], new Name('c'), 'LazyC::go'));
show('refused last', fn() => all(1.5, new Name('d'), ['LazyD', 'go'], new Name('e'), ['Absent', 'go']));
show('refused first', fn() => all('x', new Name('f'), ['LazyF', 'go']));
show('text refused', fn() => all(1, new Bad, ['LazyG', 'go']));
show('back', fn() => [back(['LazyH', 'go']), back(new Name('h')), back('LazyI::go')]);
show('back refused', fn() => back(['Absent', 'go']));
show('finally text', fn() => text(new Name('j')));
show('finally text refused', fn() => text(new Bad));
show('finally class', fn() => text(['LazyJ', 'go']));
show('array_map', fn() => array_map('all', [1.5, 2], [new Name('k'), 'l'], [['LazyK', 'go'], 'LazyL::go']));
$object = new class { function __call($name, $arguments) { return all(...$arguments); } };
show('magic', fn() => $object->any(2.5, new Name('m'), ['LazyM', 'go']));
--EXPECT--
order
    handler: Implicit conversion from float 1.5 to int loses precision at 6
  text of a
  load LazyA
  text of b
  load LazyB
  text of c
[1,"a","b",3]
refused last
    handler: Implicit conversion from float 1.5 to int loses precision at 6
  text of d
  load LazyD
  text of e
  load Absent
  TypeError: all(): Argument #5 must be of type callable|string, array given at 6
refused first
    TypeError: all(): Argument #1 ($number) must be of type int, string given at 6
text refused
    Exception: no text at 9
back
    load LazyH
  text of h
[["LazyH","go"],"h","LazyI::go"]
back refused
    load Absent
  TypeError: back(): Return value must be of type callable|string|null, array returned at 7
finally text
    text of j
  finally
"j"
finally text refused
    finally
  TypeError: text(): Return value must be of type callable|string, Bad returned at 8
  Exception: no text at 9
finally class
    load LazyJ
  finally
["LazyJ","go"]
array_map
    handler: Implicit conversion from float 1.5 to int loses precision at 6
  text of k
  load LazyK
  load LazyL
[[1,"k",null,0],[2,"l",null,0]]
magic
    handler: Implicit conversion from float 2.5 to int loses precision at 6
  text of m
  load LazyM
[2,"m",null,0]
