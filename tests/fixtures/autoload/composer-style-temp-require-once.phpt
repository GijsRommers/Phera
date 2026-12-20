--TEST--
Composer-style autoloader require_once's temporary class files once each
--FILE--
<?php
// A Composer-style autoloader require_once's class files it writes to a
// temporary directory at run time, each file exactly once.
$base = tempnam(sys_get_temp_dir(), 'psr4-');
unlink($base);
mkdir($base . '/src/Acme', 0777, true);
$src = $base . '/src';

file_put_contents($src . '/Acme/Loggable.php', <<<'PHP'
<?php
namespace Acme;

trait Loggable
{
    public function tag(string $message): string
    {
        return '[' . static::class . '] ' . $message;
    }
}

$GLOBALS['psr4_loads'][] = Loggable::class;
PHP);

file_put_contents($src . '/Acme/Widget.php', <<<'PHP'
<?php
namespace Acme;

final class Widget
{
    use Loggable;

    public static function fill(string &$slot, string $value): void
    {
        $slot = $value;
    }
}

$GLOBALS['psr4_loads'][] = Widget::class;
PHP);

spl_autoload_register(function (string $class) use ($src): void {
    $file = $src . '/' . str_replace('\\', '/', $class) . '.php';
    if (is_file($file)) {
        require_once $file;
    }
});

function guarded(Acme\Widget $widget): string
{
    $trace = $widget->tag('start') . ';';
    try {
        try {
            throw new RuntimeException('boom');
        } finally {
            $trace .= 'inner-finally;';
        }
    } catch (RuntimeException $error) {
        $trace .= 'caught:' . $error->getMessage() . ';';
    } finally {
        $trace .= 'outer-finally;';
    }
    return $trace;
}

try {
    var_dump(class_exists('Acme\Widget'), class_exists('Acme\Widget'));
    $widget = new Acme\Widget();
    echo $widget->tag('hello'), "\n";
    $name = 'untouched';
    Acme\Widget::fill($name, 'filled-by-reference');
    echo "name: $name\n";
    echo guarded($widget), "\n";
    var_dump($GLOBALS['psr4_loads']);
} finally {
    unlink($src . '/Acme/Loggable.php');
    unlink($src . '/Acme/Widget.php');
    rmdir($src . '/Acme');
    rmdir($src);
    rmdir($base);
}
--EXPECT--
bool(true)
bool(true)
[Acme\Widget] hello
name: filled-by-reference
[Acme\Widget] start;inner-finally;caught:boom;outer-finally;
array(2) {
  [0]=>
  string(13) "Acme\Loggable"
  [1]=>
  string(11) "Acme\Widget"
}
