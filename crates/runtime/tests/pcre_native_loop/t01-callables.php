<?php
// Every kind of callback preg_replace_callback takes, and every kind of
// value one returns. Each case runs twice: the second run is hot.
class Formatter
{
    private string $prefix = 'X';

    public function run(string $subject): string
    {
        $suffix = '!';
        return preg_replace_callback(
            '/(\w)(\d)?/',
            function (array $m) use ($suffix): string {
                return $this->prefix . $m[1] . $suffix;
            },
            $subject,
        );
    }

    public function arrow(string $subject): string
    {
        return preg_replace_callback('/\w/', fn ($m) => $this->prefix . $m[0], $subject);
    }

    public function upper(array $m): string
    {
        return strtoupper($m[0]);
    }

    private function hidden(array $m): string
    {
        return "<hidden $m[0]>";
    }

    public function viaHidden(string $subject): string
    {
        return preg_replace_callback('/\w+/', [$this, 'hidden'], $subject);
    }

    public static function wrap(array $m): string
    {
        return "<$m[0]>";
    }

    public function __invoke(array $m): string
    {
        return "[$m[0]]";
    }
}

class Text
{
    public function __construct(private string $text)
    {
    }

    public function __toString(): string
    {
        echo "(toString {$this->text})";
        return $this->text;
    }
}

function braces($m)
{
    return '{' . $m[0] . '}';
}

function generator($m)
{
    yield $m[0];
}

$f = new Formatter();
for ($round = 0; $round < 2; $round++) {
    echo "round $round\n";
    echo $f->run('a1 b c3'), "\n";
    echo $f->arrow('ab'), "\n";
    echo $f->viaHidden('hello world'), "\n";
    echo preg_replace_callback('/\w+/', 'braces', 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', 'BRACES', 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', [$f, 'upper'], 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', ['Formatter', 'wrap'], 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', 'Formatter::wrap', 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', $f, 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', $f->upper(...), 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', braces(...), 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', fn ($m) => ucfirst($m[0]), 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', 'implode', 'hello world'), "\n";
    echo preg_replace_callback('/\w+/', static fn (array $m): string => "s$m[0]", 'ab cd'), "\n";
    echo preg_replace_callback('/\w+/', function (&$m) { $m[0] = 'r'; return $m[0]; }, 'ab cd'), "\n";
    echo preg_replace_callback(pattern: '/\w+/', callback: fn ($m) => 'n', subject: 'ab cd'), "\n";
    echo preg_replace_callback('/\d/', fn ($m) => $m[0] + 1, 'a1b2'), "\n";
    try {
        var_dump(preg_replace_callback('/\w+/', 'generator', 'ab'));
    } catch (Throwable $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    // What a callback returns, as a string.
    var_dump(preg_replace_callback('/\d/', fn ($m) => null, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => 42, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => -7, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => 1.5, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => 0.1 + 0.2, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => 1e100, 'a1'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => -0.0, 'a1'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => true, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => false, 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => [1], 'a1b2'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => NAN, 'a1'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => INF, 'a1'));
    var_dump(preg_replace_callback('/\d/', fn ($m) => new Text("t$m[0]"), 'a1b2', -1, $count), $count);
    var_dump(preg_replace_callback('/\d/', fn ($m) => $m, 'a1'));
    $text = 'shared';
    var_dump(preg_replace_callback('/\d/', function ($m) use (&$text) { return $text; }, 'a1'));
}
ini_set('precision', '5');
var_dump(preg_replace_callback('/\d/', fn ($m) => M_PI, 'a1'));
