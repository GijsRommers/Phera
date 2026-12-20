<?php
// Each of the 94 built-ins with a kernel: first with arguments the kernel
// takes, then with some it leaves to the ordinary call.

/** Prints a call's result, or what it threw. */
function show(string $label, Closure $call): void
{
    try {
        echo $label, ' = ', json_encode(['r' => $call()], JSON_PRESERVE_ZERO_FRACTION), "\n";
    } catch (Throwable $error) {
        echo $label, ' ! ', get_class($error), ': ', $error->getMessage(), "\n";
    }
}

function strings(string $text, string $long): void
{
    var_dump(strlen($text), strlen(''), strlen($long));
    var_dump(substr($long, 3), substr($long, -5, 3), substr($long, 100), substr($long, 2, -2), substr($text, 0, null));
    var_dump(strpos($long, 'o'), strpos($long, 'o', 5), strpos($long, 'zz'), strpos($long, 'l', -3));
    var_dump(stripos($long, 'WORLD'), strrpos($long, 'o'), strripos($long, 'O'), strrpos($long, 'o', -5));
    var_dump(str_contains($long, 'lo w'), str_starts_with($long, 'Hello'), str_ends_with($long, 'ld'), str_ends_with($long, ''));
    var_dump(str_replace('l', 'LL', $long), str_replace('q', 'x', $long), str_replace('Hello', '', $long));
    var_dump(str_replace('o', '0', $long, $count), $count);
    var_dump(str_replace(['H', 'w'], ['J', 'W'], $long));
    var_dump(strtolower($long), strtoupper($long), strtoupper("\xC3\xA9t\xC3\xA9"));
    var_dump(trim("  $text \n"), ltrim("  $text "), rtrim("$text\0\t"), trim('--a-b--', '-'), trim('abcxcba', 'a..c'));
    var_dump(explode(',', 'a,b,,c'), explode(',', 'a,b,c', 2), explode(',', 'a,b,c', -1), explode(', ', ''));
    var_dump(implode(', ', [1, 'two', 3.5, true, null]), implode(['a', 'b']), implode(',', []));
    var_dump(sprintf('%05d|%s', 42, 'x'), sprintf('%.2f%%', 99.555), sprintf('%x', 255), sprintf('%-6s|%+d', $text, 7));
    var_dump(str_repeat('ab', 3), str_repeat($text, 0), strlen(str_repeat($long, 50)));
    var_dump(substr_replace($long, 'J', 0), substr_replace($long, 'there', 6), substr_replace($long, 'x', -2, 1));
    var_dump(strtr($long, 'lo', '01'), strtr($long, ['Hello' => 'Bye', 'world' => 'moon']));
    var_dump(rawurlencode('a b&c=d/é~'), urlencode('a b&c=d/é~'));
}

function arrays(array $list, array $map): void
{
    var_dump(array_key_exists('a', $map), array_key_exists('1', $list), key_exists('zz', $map), array_key_exists(null, $map));
    var_dump(in_array(3, $list), in_array('3', $list, true), in_array('x', $map), array_search('3', $list), array_search(9, $list));
    var_dump(array_keys($map), array_keys($list, 3), array_values($map));
    var_dump(array_merge($list, $map), array_merge($map, ['a' => 'new', 7 => 'seven']), array_merge());
    var_dump(array_slice($list, 1), array_slice($list, -2, 1), array_slice($map, 1, 2), array_slice($list, 1, 2, true));
    $stack = $list;
    var_dump(array_push($stack, 'x'), array_push($stack, 'y', 'z'), array_pop($stack), array_shift($stack), $stack, $list);
    $none = [];
    var_dump(array_pop($none), array_shift($none));
    var_dump(array_flip(['x', 'y', 5]), array_reverse($map), array_reverse($list, true));
    var_dump(array_is_list($list), array_is_list($map), count($list), count($none), count([1, [2, 3]], COUNT_RECURSIVE));
    var_dump(is_array($list), is_array('no'), iterator_to_array($map), iterator_to_array(new ArrayIterator($map), false));
    var_dump(json_encode($map), json_encode([1.0, "é", null]), json_encode($list, JSON_PRETTY_PRINT));
    var_dump(json_decode('{"a":[1,2.5,{"b":null}]}', true), json_decode('[1', true), json_last_error());
}

function multibyte(string $text): void
{
    var_dump(mb_strlen($text), mb_strlen($text, '8bit'), mb_substr($text, 1, 3), mb_substr($text, -2), mb_strpos($text, 'ï'));
    var_dump(mb_strtolower($text), mb_strtoupper($text), mb_check_encoding($text, 'UTF-8'), mb_check_encoding("\xff", 'UTF-8'));
    var_dump(mb_convert_encoding($text, 'UTF-8', 'UTF-8'), bin2hex(mb_convert_encoding($text, 'ISO-8859-1', 'UTF-8')));
}

function patterns(string $text): void
{
    var_dump(preg_match('/(\w+) (\w+)/', $text), preg_match('/(\w+) (?<second>\w+)/', $text, $groups), $groups);
    var_dump(preg_match('/nothing/', $text, $groups), $groups, preg_match('/l/', $text, $at, PREG_OFFSET_CAPTURE), $at);
    var_dump(preg_replace('/o/', '0', $text), preg_replace('/(l+)/', '<$1>', $text, 1), preg_replace(['/H/', '/e/'], '_', $text));
}

function dates(): void
{
    date_default_timezone_set('Europe/Brussels');
    var_dump(date('Y-m-d H:i:s T', 86400 * 365), gmdate('D, d M Y H:i:s', 1700000000), date('L jS F', 951782400));
    var_dump(strtotime('2024-02-29 12:00:00'), strtotime('1 January 2000 UTC'), strtotime('no date'), strtotime('+1 day', 0));
    var_dump(is_int(time()), time() >= 1700000000, is_float(microtime(true)), is_string(microtime()));
    var_dump(date('H:i:s', mktime(5, 6, 7)), mktime(1, 2, 3, 4, 5, 2006));
    $date = new DateTimeImmutable('2024-07-01 10:20:30');
    var_dump($date->format('Y-m-d'), $date->format('H:i:s P'), $date->getTimestamp());
    $zone = new DateTimeZone('America/New_York');
    var_dump(timezone_offset_get($zone, $date), $zone->getOffset($date), $date->modify('+1 month')->format('Y-m-d'));
}

interface Shape
{
    public function area(int $scale = 1): float;
}

abstract class Base implements Shape
{
    public function __construct(protected ?string $name, $untyped, int $size = 3) {}

    abstract protected function unit(): string;
}

class Square extends Base
{
    public function area(int $scale = 1): float
    {
        return 4.0 * $scale;
    }

    protected function unit(): string
    {
        return 'm';
    }
}

function objects(): void
{
    $square = new Square('s', 1);
    var_dump(spl_object_id($square), spl_object_hash($square));
    var_dump(class_parents($square), class_implements($square), class_uses($square));
    var_dump(class_parents('Square'), class_implements('Base'));
}

function reflection(): void
{
    foreach (['Square', 'Base', 'Shape', 'ArrayIterator'] as $name) {
        $class = new ReflectionClass($name);
        echo $class->getName(), ' ';
        var_dump($class->isInstantiable(), $class->isAbstract(), $class->isInterface());
    }
    $constructor = (new ReflectionClass('Square'))->getConstructor();
    var_dump($constructor->getName(), $constructor->isPublic(), $constructor->isAbstract());
    var_dump((new ReflectionClass('Shape'))->getConstructor());
    foreach ($constructor->getParameters() as $parameter) {
        echo $parameter->getName(), ' ';
        var_dump($parameter->hasType(), $parameter->isOptional(), $parameter->isDefaultValueAvailable(), $parameter->allowsNull());
    }
    $unit = new ReflectionMethod('Base', 'unit');
    var_dump($unit->getName(), $unit->isPublic(), $unit->isAbstract());
}

function characters(): void
{
    foreach (['abc', 'ABC', 'a1', '12', '', ' ', "\n\t", '!?', 'x y', 'fF09', "\x7f"] as $text) {
        echo json_encode($text), ':';
        foreach ([ctype_alnum($text), ctype_alpha($text), ctype_cntrl($text), ctype_digit($text),
            ctype_graph($text), ctype_lower($text), ctype_print($text), ctype_punct($text),
            ctype_space($text), ctype_upper($text), ctype_xdigit($text)] as $answer) {
            echo $answer ? '1' : '0';
        }
        echo "\n";
    }
}

function digests(): void
{
    var_dump(hash('sha256', 'abc'), hash('crc32b', 'abc'), bin2hex(hash('md5', '', true)));
    var_dump(hash_hmac('sha256', 'data', 'key'), hash_hmac('sha1', 'data', str_repeat('k', 100)));
    var_dump(hash_equals('secret', 'secret'), hash_equals('secret', 'public'), hash_equals('a', 'ab'));
}

/** Arguments no kernel takes: the general call converts, warns or throws. */
function declined(): void
{
    show('strlen(12345)', fn() => strlen(12345));
    show('strlen([])', fn() => strlen([]));
    show('strlen(null)', fn() => @strlen(null));
    show('substr(12345, "1")', fn() => substr(12345, '1'));
    show('strpos past the end', fn() => strpos('abc', 'a', 10));
    show('explode without separator', fn() => explode('', 'abc'));
    show('implode of nothing', fn() => implode(',', 'abc'));
    show('str_repeat -1', fn() => str_repeat('a', -1));
    show('count(null)', fn() => count(null));
    show('count of a Countable', fn() => count(new ArrayIterator([1, 2])));
    show('array_merge with an int', fn() => array_merge([1], 2));
    show('array_key_exists of a float', fn() => array_key_exists(1.0, [0, 1]));
    show('array_flip of a float', fn() => @array_flip([1.5, 'a']));
    show('hash of no algorithm', fn() => hash('none', 'abc'));
    show('sprintf with too few', fn() => sprintf('%d %d', 1));
    show('too many', fn() => strlen('a', 'b'));
    show('mb_strlen of no encoding', fn() => mb_strlen('a', 'nope'));
    show('preg_match of a bad pattern', fn() => @preg_match('/(/', 'a'));
    show('date of a string', fn() => date('Y', '86400'));
    show('reflecting no class', fn() => (new ReflectionClass('Nothing'))->getName());
}

/** Most of these have an instruction of their own when they are written out. */
function by_name(array $list, object $object): void
{
    $calls = [
        ['strlen', 'abc'], ['count', $list], ['is_array', $list], ['array_key_exists', 1, $list],
        ['sprintf', '%s-%d', 'a', 5], ['iterator_to_array', new ArrayIterator($list)],
        ['class_parents', $object], ['class_implements', $object], ['class_uses', $object],
    ];
    foreach ($calls as $arguments) {
        $function = array_shift($arguments);
        var_dump($function(...$arguments));
    }
    [$id, $hash] = ['spl_object_id', 'spl_object_hash'];
    var_dump($id($object) === spl_object_id($object), $hash($object) === spl_object_hash($object));
}

strings('abc', 'Hello world');
arrays([1, 2, 3, 2], ['a' => 1, 'b' => [2], 5 => 'five']);
multibyte('Naïve ÉTÉ');
patterns('Hello world');
dates();
objects();
reflection();
characters();
digests();
by_name([3, 2, 1], new Square('t', 1));
declined();
