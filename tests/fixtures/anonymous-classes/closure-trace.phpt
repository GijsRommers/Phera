--TEST--
Anonymous class closure names retain their declaration site only in structured traces
--FILE--
<?php
$object = new class {
    public function run() {
        $callback = function () { throw new Exception(); };
        $callback();
    }
};
try {
    $object->run();
} catch (Throwable $e) {
    $frame = $e->getTrace()[0];
    $name = get_class($object);
    var_dump($frame['class'] === $name, $frame['function'] === '{closure:' . $name . '::run():4}');
    echo str_replace(__FILE__, 'file.php', $e->getTraceAsString()), "\n";
}
--EXPECT--
bool(true)
bool(true)
#0 file.php(5): class@anonymous->{closure:class@anonymous()
#1 file.php(9): class@anonymous->run()
#2 {main}
