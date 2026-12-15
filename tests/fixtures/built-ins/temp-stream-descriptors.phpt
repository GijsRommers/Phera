--TEST--
Gzip and stream_select use temporary file descriptors without losing the cursor
--FILE--
<?php
foreach (['rb9', 'wb2'] as $mode) {
    $stream = gzopen('php://temp', $mode);
    var_dump(stream_get_meta_data($stream)['mode']);
    var_dump($mode === 'rb9' ? gzread($stream, 5) : gzwrite($stream, 'abc'));
    var_dump(gzclose($stream));
}

class SelectTemp {
    public $context;
    public static $stream;
    public function stream_open($path, $mode, $options, &$opened) { return true; }
    public function stream_cast($as) { return self::$stream; }
}
stream_wrapper_register('selecttemp', SelectTemp::class);
SelectTemp::$stream = fopen('php://temp', 'w+b');
fwrite(SelectTemp::$stream, 'abcdef');
fseek(SelectTemp::$stream, 2);
$read = ['wrapped' => fopen('selecttemp://test', 'r')];
$write = [SelectTemp::$stream];
$except = null;
var_dump(stream_select($read, $write, $except, 0), isset($read['wrapped']), count($write));
var_dump(ftell(SelectTemp::$stream), stream_get_contents(SelectTemp::$stream));
--EXPECT--
string(3) "rb9"
string(0) ""
bool(true)
string(3) "wb2"
int(3)
bool(true)
int(2)
bool(true)
int(1)
int(2)
string(4) "cdef"
