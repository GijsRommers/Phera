--TEST--
Native capture output preserves aliases, warnings, COW and destructor order across repeated calls
--FILE--
<?php
function checkOutput() {
    $out = ['old'];
    $alias =& $out;
    $warnings = 0;
    set_error_handler(function ($level, $message) use (&$warnings) {
        ++$warnings;
        echo substr($message, 0, 12), "\n";
        return true;
    });
    foreach ([
        ['/(?<group>a)(*MARK:first)/', 'a'],
        ['/z/', 'a'],
        ['/a\Kb/', 'ab'],
        ['/[/', 'x'],
        ['/./u', "\xff"],
        ['/^/', ''],
        ['/(x)/', 'x'],
    ] as [$pattern, $subject]) {
        $before = $out;
        $status = preg_match($pattern, $subject, $out);
        echo json_encode([$status, preg_last_error(), $alias, $before]), "\n";
    }
    restore_error_handler();
    echo "warnings=", $warnings, "\n";
    $alias = 'ab';
    preg_match('/(.)/', $alias, $out);
    echo json_encode($alias), "\n";
    $alias = '/b/';
    preg_match($alias, 'abc', $out);
    echo json_encode($alias), "\n";
}
checkOutput();

class WatchDrop {
    function __destruct() { echo "drop\n"; }
}
function checkDrop() {
    $cell = new WatchDrop;
    $out =& $cell;
    preg_match('/z/', 'abc', $out);
    echo json_encode($cell), "\n";
}
checkDrop();
--EXPECT--
[1,0,{"0":"a","group":"a","1":"a","MARK":"first"},["old"]]
[0,0,[],{"0":"a","group":"a","1":"a","MARK":"first"}]
[1,0,["b"],[]]
preg_match()
[false,1,["b"],["b"]]
[false,4,[],["b"]]
[1,0,[""],[]]
[1,0,["x","x"],[""]]
warnings=1
["a","a"]
["b"]
drop
[]
