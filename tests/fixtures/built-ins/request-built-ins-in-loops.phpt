--TEST--
Paths, INI values, queries and headers in loops that run long
--FILE--
<?php
// Built-ins that read the request, called often enough for every loop.
set_error_handler(function ($level, $text, $file, $line) {
    static $seen = [];
    $text = preg_replace('/started at .*:/', 'started at FILE:', $text);
    $seen[$text] ??= print "[$line] $text\n";
    return true;
});

final class Page
{
    public $tags = ['b' => 'x y', 'c' => [1, true, null, 2.5]];
    private $hidden = 'no';
}

function paths(int $rounds): array
{
    $found = [];
    for ($i = 0; $i < $rounds; $i++) {
        $path = "/srv/app$i/file.$i.php";
        $found = [
            basename($path), basename($path, '.php'), basename('.php', '.php'),
            dirname($path), dirname($path, 2), dirname('/'), dirname(''),
            pathinfo($path), pathinfo($path, PATHINFO_FILENAME),
        ];
    }
    return $found;
}

function settings(int $rounds): array
{
    $found = [];
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 5) {
            ini_set('precision', '5');
        }
        $found[(string) ini_get('precision')] = ini_get('no.such.option');
        $found['M'] = ini_parse_quantity('2M');
        $found['bad'] = ini_parse_quantity('2X');
    }
    ini_restore('precision');
    return $found;
}

function queries(int $rounds): string
{
    $page = new Page();
    $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        $text = http_build_query([$i, 'p' => $page], 'n', '&amp;', PHP_QUERY_RFC3986) . ' ' . http_build_query(['a b' => ['c' => "d\u{e9}"]]);
    }
    return $text;
}

function head(int $rounds): array
{
    $sent = 0;
    $file = $line = null;
    for ($i = 0; $i < $rounds; $i++) {
        header("X-Round: $i");
        header("X-Bad: a\nb");
        header_remove('X-Round');
        $sent += (int) headers_sent($file, $line);
    }
    return [$sent, $file === __FILE__, $line];
}

function failing(int $rounds): string
{
    $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        try {
            $text = dirname('/a/b', $rounds - $i - 1);
        } catch (ValueError $error) {
            $text .= ' ' . get_class($error) . ': ' . $error->getMessage()
                . ' ' . $error->getTrace()[0]['function'] . ' ' . $error->getLine();
        }
    }
    return $text;
}

ob_start();
$before = head(3000);
echo ob_get_clean();
echo json_encode($before), "\n";
echo json_encode(paths(3000), JSON_UNESCAPED_SLASHES), "\n";
echo json_encode(settings(3000)), "\n";
echo queries(3000), "\n";
echo json_encode(head(3000)), "\n";
echo failing(3000), "\n";
--EXPECT--
[61] Header may not contain more than a single header, new line detected
[0,false,0]
["file.2999.php","file.2999",".php","/srv/app2999","/srv","/","",{"dirname":"/srv/app2999","basename":"file.2999.php","extension":"php","filename":"file.2999"},"file.2999"]
[39] Invalid quantity "2X": unknown multiplier "X", interpreting as "2" for backwards compatibility
{"14":false,"M":2097152,"bad":2,"5":false}
n0=2999&amp;p%5Btags%5D%5Bb%5D=x%20y&amp;p%5Btags%5D%5Bc%5D%5B0%5D=1&amp;p%5Btags%5D%5Bc%5D%5B1%5D=1&amp;p%5Btags%5D%5Bc%5D%5B3%5D=2.5 a+b%5Bc%5D=d%C3%A9
[60] Cannot modify header information - headers already sent by (output started at FILE:84)
[3000,true,84]
/a ValueError: dirname(): Argument #2 ($levels) must be greater than or equal to 1 dirname 73
