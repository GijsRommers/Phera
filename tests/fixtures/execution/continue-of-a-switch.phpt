--TEST--
"continue" of a switch warns where it is compiled
--FILE--
<?php
if (false) {
    switch (1) {
        case 1:
            continue;
    }
    while (1) {
        switch (1) {
            case 1:
                continue;
            case 2:
                switch (2) {
                    default:
                        continue 2;
                }
            case 3:
                continue 2;
        }
    }
    switch (1) {
        case 1:
            while (1) {
                continue 2;
            }
    }
}
eval('
while (1) {
    switch (1) { case 1: continue; }
    echo "still in the loop\n";
    break;
}');
set_error_handler(function ($level, $message, $file, $line) { echo "handler: $level $message ($line)\n"; return true; });
eval('function f() { foreach ([1, 2] as $x) { switch ($x) { default:
    continue; } echo $x, "\n"; } } f();');
--EXPECTF--

Warning: "continue" targeting switch is equivalent to "break" in %s on line 5

Warning: "continue" targeting switch is equivalent to "break". Did you mean to use "continue 2"? in %s on line 10

Warning: "continue 2" targeting switch is equivalent to "break 2". Did you mean to use "continue 3"? in %s on line 14

Warning: "continue 2" targeting switch is equivalent to "break 2" in %s on line 23

Warning: "continue" targeting switch is equivalent to "break". Did you mean to use "continue 2"? in %s(27) : eval()'d code on line 3
still in the loop
handler: 2 "continue" targeting switch is equivalent to "break". Did you mean to use "continue 2"? (2)
1
2
