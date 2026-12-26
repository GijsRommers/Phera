--TEST--
Closures of methods made at one place in the code: names, identity and scope
--FILE--
<?php
trait Greets
{
    public function hello(int $times = 1): string { return static::class . " hello $times"; }
    public static function make(): string { return static::class . ' made'; }
}
class Person
{
    use Greets { hello as protected quiet; make as build; }

    private string $secret = 'person';

    private function tell(): string { return $this->secret; }
    public function all(): array
    {
        return [$this->hello(...), $this->quiet(...), self::make(...), static::build(...), $this->tell(...)];
    }
    public function tellOf(Person $other): Closure { return $other->tell(...); }
}
class Child extends Person
{
    private string $secret = 'child';

    private function tell(): string { return 'not this one'; }
}

foreach ([new Person, new Child, new Person] as $person) {
    $all = $person->all();
    foreach ($all as $closure) {
        is_callable($closure, true, $name);
        echo $name, ': ', $closure(), ', ', (new ReflectionFunction($closure))->getName(), "\n";
    }
    var_dump($all[0] == $person->hello(...), $all[0] === $person->hello(...), $all[0] == $all[1]);
    var_dump($all[2] == $all[3], $all[0] == (new Person)->hello(...), $person->hello(...)(times: 3));
    echo $person->tellOf(new Child)(), "\n";
}
var_dump((new Child)->hello(...));
--EXPECT--
Person::hello: Person hello 1, hello
Person::quiet: Person hello 1, quiet
Person::make: Person made, make
Person::build: Person made, build
Person::tell: person, tell
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
string(14) "Person hello 3"
person
Person::hello: Child hello 1, hello
Person::quiet: Child hello 1, quiet
Person::make: Child made, make
Person::build: Child made, build
Person::tell: person, tell
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
string(13) "Child hello 3"
person
Person::hello: Person hello 1, hello
Person::quiet: Person hello 1, quiet
Person::make: Person made, make
Person::build: Person made, build
Person::tell: person, tell
bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
string(14) "Person hello 3"
person
object(Closure)#1 (3) {
  ["function"]=>
  string(13) "Person::hello"
  ["this"]=>
  object(Child)#2 (2) {
    ["secret":"Person":private]=>
    string(6) "person"
    ["secret":"Child":private]=>
    string(5) "child"
  }
  ["parameter"]=>
  array(1) {
    ["$times"]=>
    string(10) "<optional>"
  }
}
