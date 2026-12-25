--TEST--
The namespace of a constant's name is case-insensitive, the constant's own name is not
--FILE--
<?php
namespace Foo\Bar {
    const Abc = 5;
    define('Other\Space\LIMIT', 7);
    define('foo\bar\LATE', 1);

    function show(string $name): void {
        for ($round = 0; $round < 2; ++$round) {
            echo defined($name) ? 'yes ' : 'no ';
            try {
                echo constant($name), "\n";
            } catch (\Error $error) {
                echo $error->getMessage(), "\n";
            }
        }
    }

    foreach (['Foo\Bar\Abc', 'foo\bar\Abc', '\FOO\BAR\Abc', 'Foo\Bar\ABC', 'other\SPACE\LIMIT', 'Other\Space\limit', 'FOO\Bar\LATE'] as $name) {
        show($name);
    }
    echo Abc, ' ', LATE, ' ', \foo\bar\Abc, ' ', \OTHER\space\LIMIT, "\n";
    var_dump(define('FOO\bar\Abc', 6), define('foo\bar\ABC', 8));
    echo \Foo\Bar\Abc, ' ', \Foo\Bar\ABC, "\n";
    print_r(get_defined_constants(true)['user']);
    try {
        echo \Foo\BAR\abc;
    } catch (\Error $error) {
        echo $error->getMessage(), "\n";
    }
}
--EXPECTF--
yes 5
yes 5
yes 5
yes 5
yes 5
yes 5
no Undefined constant "Foo\Bar\ABC"
no Undefined constant "Foo\Bar\ABC"
yes 7
yes 7
no Undefined constant "Other\Space\limit"
no Undefined constant "Other\Space\limit"
yes 1
yes 1
5 1 5 7

Warning: Constant foo\bar\Abc already defined, this will be an error in PHP 9 in %s on line 22
bool(false)
bool(true)
5 8
Array
(
    [Foo\Bar\Abc] => 5
    [Other\Space\LIMIT] => 7
    [foo\bar\LATE] => 1
    [foo\bar\ABC] => 8
)
Undefined constant "Foo\BAR\abc"
