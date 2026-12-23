--TEST--
file_put_contents() with a list that holds objects
--FILE--
<?php
// PHP writes the elements one by one, each converted as `(string)` does.
class Text
{
    public function __construct(private string $text) {}
    public function __toString(): string
    {
        echo "[$this->text]";
        return $this->text === 'refuse' ? throw new Exception('refused') : $this->text;
    }
}
class Wrapper
{
    public $context;
    public function stream_open($path, $mode, $options, &$opened) { return true; }
    public function stream_write($data) { echo "<$data>"; return $data === 'short' ? 2 : strlen($data); }
    public function stream_close() { echo "closed\n"; }
}
stream_wrapper_register('test', 'Wrapper');
$file = tempnam(sys_get_temp_dir(), 'put');
$lists = [
    [new Text('ab'), 'cd', 1, 2.5, null, true, new Text('')],
    ['a', new Text('refuse'), 'b', new Text('not asked'), 4],
    ['a', new stdClass],
    [],
];
foreach ($lists as $list) {
    foreach ([$file, 'test://file', "php://filter/write=string.toupper/resource=$file"] as $name) {
        try {
            var_dump(@file_put_contents($name, $list));
        } catch (Throwable $error) {
            echo get_class($error), ': ', $error->getMessage(), "\n";
        }
        if ($name !== 'test://file') {
            var_dump(file_get_contents($file));
        }
    }
}
var_dump(@file_put_contents('test://file', ['one', 'short', 'never']), error_get_last()['message']);
unlink($file);
--EXPECT--
[ab][]int(9)
string(9) "abcd12.51"
[ab]<ab><cd><1><2.5><1>[]closed
int(9)
[ab][]int(9)
string(9) "ABCD12.51"
[refuse]Exception: refused
string(3) "ab4"
<a>[refuse]Exception: refused
[refuse]Exception: refused
string(3) "AB4"
Error: Object of class stdClass could not be converted to string
string(1) "a"
<a>Error: Object of class stdClass could not be converted to string
Error: Object of class stdClass could not be converted to string
string(1) "A"
int(0)
string(0) ""
closed
int(0)
int(0)
string(0) ""
<one><short><ort><never>closed
int(13)
string(59) "file_put_contents(): Failed to write 1 bytes to test://file"
