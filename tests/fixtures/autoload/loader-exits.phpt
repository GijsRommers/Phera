--TEST--
A loader that ends the script, and classes that are loaded at the end
--FILE--
<?php
class Held { function __construct(public $name) {} function __destruct() { echo "gone $this->name ", class_exists('AtEnd') ? 'loaded' : 'missing', "\n"; } }
$held = new Held('global');
register_shutdown_function(function () { echo "shutdown\n"; echo InShutdown::C, "\n"; });
spl_autoload_register(function ($name) {
    $local = new Held("local of $name");
    echo "load $name ", count(debug_backtrace()), "\n";
    if ($name === 'Ends') exit("bye\n");
    eval("class $name { const C = 1; }");
});
function run() { try { echo First::C, "\n"; new Ends; } finally { echo "not reached\n"; } }
run();
--EXPECT--
load First 2
gone local of First load AtEnd 4
gone local of AtEnd loaded
loaded
1
load Ends 2
bye
gone local of Ends loaded
shutdown
load InShutdown 2
gone local of InShutdown loaded
1
gone global loaded
