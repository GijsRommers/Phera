--TEST--
Structured traces keep anonymous class identity while printed traces use the prefix
--FILE--
<?php
$object = new class {
    public function run() {
        $frame = debug_backtrace()[0];
        var_dump($frame['class'] === get_class($this), $frame['type'], $frame['function']);
        debug_print_backtrace();
        throw new Exception();
    }
};
$name = "class@anonymous\0" . __FILE__ . ':2$0';
var_dump(get_class($object) === $name, (new ReflectionClass($object))->getName() === $name);
ob_start();
try {
    $object->run();
} catch (Throwable $e) {
    var_dump($e->getTrace()[0]['class'] === $name);
    echo $e->getTraceAsString(), "\n";
}
echo str_replace(__FILE__, 'file.php', ob_get_clean());
--EXPECT--
bool(true)
bool(true)
bool(true)
string(2) "->"
string(3) "run"
#0 file.php(14): class@anonymous->run()
bool(true)
#0 file.php(14): class@anonymous->run()
#1 {main}
