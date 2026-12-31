--TEST--
Superglobals and elements of $GLOBALS read from functions: values, warnings, aliases, unset and releases
--FILE--
<?php
namespace App;

set_error_handler(function (int $level, string $message, string $file, int $line) {
    echo "[$line] $message\n";
    return true;
});

$_GET = ['page' => '3', 'list' => ['a' => ['b' => 'deep'], 'n' => null], '7' => 'seven', 'q' => 'text'];
$_POST = [];
$_ENV['APP_KEY'] = 'secret';
$plain = 'file scope';
$object = new class(['k' => 'offset']) extends \ArrayObject { public string $name = 'property'; };


function show(mixed $value): void { echo json_encode($value), "\n"; }
function change(array &$array): void { $array['changed'] = true; }
function keep(array $array): array { $array['kept'] = true; return $array; }

function reads(string $key, int $number): void
{
    show($_GET['page']);
    show($_GET[$key]['a']['b']);
    show($_GET[$number]);
    show($_GET["$number"]);
    show($_GET['none'] ?? 'default');
    show($_GET['list']['n'] ?? 'null counts as missing');
    show($_GET['list']['x']['y'] ?? 'missing on the way');
    show($_GET['q'][1] ?? 'none');
    show($_GET['q']['x'] ?? 'no such offset');
    show([isset($_GET['page']), isset($_GET['list']['n']), isset($_GET['page']['x']), isset($_GET['none'])]);
    show([empty($_GET['page']), empty($_GET['none']), empty($_POST), !$_POST]);
    show([array_key_exists('n', $_GET['list']), array_key_exists("{$key}", $_GET), \array_key_exists('APP_KEY', $_ENV)]);
    show([count($_GET), count($_GET['list']), \strlen($_ENV['APP_KEY']), (int) $_GET['page'] + 1]);
    foreach ($_GET as $name => $value) {
        echo $name, ' ';
    }
    echo "\n";
}

function warnings(): void
{
    show($_GET['none']);
    show($_GET['list']['x']);
    show($_GET['q'][9]);
    try {
        show($_GET['page']['x']['y']);
    } catch (\TypeError $error) {
        echo $error->getLine(), ' ', $error->getMessage(), "\n";
    }
    $value = $_GET
        ['list']
        ['also none'];
    show(keep($_POST));
    show(strtoupper($_POST['none'] ?? 'x') . strtoupper($_GET['missing']));
    show($_GET[1.5]);
    show($_GET[null] ?? 'null key');
}

function writes(): void
{
    $copy = $_GET;
    $_GET['page'] = 4;
    show([$copy['page'], $_GET['page']]);

    $alias = &$_GET['page'];
    $alias = 5;
    show($_GET['page']);
    show($_GET);
    unset($alias);

    $all = &$_POST;
    $all['through'] = 'reference';
    show([$_POST, $_POST['through'], isset($_POST['through'])]);
    change($_POST);
    show($_POST);
    keep($_POST);
    show($_POST);
    $all = ['replaced' => 1];
    show($_POST['replaced']);
    unset($_POST['replaced']);
    show([$_POST, $_POST['replaced'] ?? 'gone']);

    $_POST['n'] ??= 0;
    $_POST['n']++;
    $_POST['n'] += 2;
    $_POST['s'][] = 'x';
    $_POST['s'][] = 'y';
    show($_POST);
    foreach ($_POST['s'] as &$item) {
        $item .= '!';
    }
    unset($item);
    show($_POST['s']);
}

function table(string $name): void
{
    show($GLOBALS['plain']);
    show($GLOBALS[$name]);
    show(isset($GLOBALS['nothing']));
    show($GLOBALS['nothing'] ?? 'nothing');
    $GLOBALS['made'] = ['by' => 'function'];
    show($GLOBALS['made']['by']);
    global $made;
    $made['by'] = 'alias';
    show($GLOBALS['made']['by']);
    show($GLOBALS['made']);
    unset($GLOBALS['made']);
    show([isset($GLOBALS['made']), $made]);
    show($GLOBALS['object']['k']);
    show($GLOBALS['object']->name);
    show($GLOBALS['made']);
}

function removed(): void
{
    unset($_COOKIE['x']);
    $_COOKIE = null;
    show($_COOKIE['x'] ?? 'null has no elements');
    show(isset($_COOKIE['x']));
    show($_COOKIE['x']);
    $_COOKIE = 'text';
    show($_COOKIE[0]);
    show(isset($_COOKIE['x']));
    unset($GLOBALS['_COOKIE']);
    show($_COOKIE ?? 'unset');
    show(isset($_COOKIE['x']));
    show($_COOKIE);
}

final class Watched
{
    public function __construct(private string $name) {}
    public function __destruct() { echo "released {$this->name}\n"; }
}

function releases(): void
{
    $_REQUEST = ['object' => new Watched('one')];
    show(isset($_REQUEST['object']));
    $held = $_REQUEST['object'];
    $_REQUEST['object'] = new Watched('two');
    echo "replaced\n";
    $held = $_REQUEST['none'] ?? null;
    echo "after one\n";
    $_REQUEST = [];
    echo "after two\n";
}

function generated(): \Generator
{
    yield $_GET['page'];
    yield from $_GET['list'];
}

for ($round = 0; $round < 2; $round++) {
    $_GET['page'] = '3';
    $_POST = [];
    $_COOKIE = [];
    reads('list', 7);
    warnings();
    writes();
    table('plain');
    removed();
    releases();
    foreach (generated() as $key => $value) {
        show([$key, $value]);
    }
    show($_GET['page']);
    $name = '_GET';
    show(isset($GLOBALS[$name]['page']));
}
--EXPECT--
"3"
"deep"
"seven"
"seven"
"default"
"null counts as missing"
"missing on the way"
"e"
"no such offset"
[true,false,false,false]
[false,true,true,true]
[true,true,true]
[4,2,6,4]
page list 7 q 
[43] Undefined array key "none"
null
[44] Undefined array key "x"
null
[45] Uninitialized string offset 9
""
47 Cannot access offset of type string on string
[53] Undefined array key "also none"
{"kept":true}
[55] Undefined array key "missing"
[55] strtoupper(): Passing null to parameter #1 ($string) of type string is deprecated
"X"
[56] Implicit conversion from float 1.5 to int loses precision
[56] Undefined array key 1
null
[57] Using null as an array offset is deprecated, use an empty string instead
"null key"
["3",4]
5
{"page":5,"list":{"a":{"b":"deep"},"n":null},"7":"seven","q":"text"}
[{"through":"reference"},"reference",true]
{"through":"reference","changed":true}
{"through":"reference","changed":true}
1
[[],"gone"]
{"n":3,"s":["x","y"]}
["x!","y!"]
"file scope"
"file scope"
false
"nothing"
"function"
"alias"
{"by":"alias"}
[false,{"by":"alias"}]
"offset"
"property"
[113] Undefined global variable $made
null
"null has no elements"
false
[122] Trying to access array offset on null
null
"t"
false
"unset"
false
[129] Undefined global variable $_COOKIE
null
true
replaced
released one
after one
released two
after two
[0,5]
["a",{"b":"deep"}]
["n",null]
5
true
"3"
"deep"
"seven"
"seven"
"default"
"null counts as missing"
"missing on the way"
"e"
"no such offset"
[true,false,false,false]
[false,true,true,true]
[true,true,true]
[4,2,6,4]
page list 7 q 
[43] Undefined array key "none"
null
[44] Undefined array key "x"
null
[45] Uninitialized string offset 9
""
47 Cannot access offset of type string on string
[53] Undefined array key "also none"
{"kept":true}
[55] Undefined array key "missing"
[55] strtoupper(): Passing null to parameter #1 ($string) of type string is deprecated
"X"
[56] Implicit conversion from float 1.5 to int loses precision
[56] Undefined array key 1
null
[57] Using null as an array offset is deprecated, use an empty string instead
"null key"
["3",4]
5
{"page":5,"list":{"a":{"b":"deep"},"n":null},"7":"seven","q":"text"}
[{"through":"reference"},"reference",true]
{"through":"reference","changed":true}
{"through":"reference","changed":true}
1
[[],"gone"]
{"n":3,"s":["x","y"]}
["x!","y!"]
"file scope"
"file scope"
false
"nothing"
"function"
"alias"
{"by":"alias"}
[false,{"by":"alias"}]
"offset"
"property"
[113] Undefined global variable $made
null
"null has no elements"
false
[122] Trying to access array offset on null
null
"t"
false
"unset"
false
[129] Undefined global variable $_COOKIE
null
true
replaced
released one
after one
released two
after two
[0,5]
["a",{"b":"deep"}]
["n",null]
5
true
