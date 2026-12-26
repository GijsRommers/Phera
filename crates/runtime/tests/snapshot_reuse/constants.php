<?php
// n <= 4
// What a request does with the values of constants stays its own.
trait Named { const NAMES = ['trait' => ['t']]; }
class Settings {
    use Named;
    const LIST = ['b' => [2, 1], 'a' => ['deep' => ['er' => 0]]];
    const TEXT = 'text';
    const float RATE = 1;
    const BUILT = [self::TEXT => self::LIST, 'names' => self::NAMES];
    public array $list = self::LIST;
    public static array $shared = self::LIST;
}
$warm = [Settings::LIST, Settings::BUILT['text'], Settings::RATE];
Phera\snapshot();
$n = (int) ($_GET['n'] ?? getenv('SNAPSHOT_REUSE_N'));
function show($what) { echo $what, ' ', json_encode([Settings::LIST, Settings::BUILT, Settings::TEXT, Settings::RATE, Settings::$shared, new Settings]), "\n"; }
show('before');
$list = $n === 1 ? Settings::LIST : [];
switch ($n) {
    case 1:
        $list['b'][] = 'pushed';
        $list['a']['deep']['er'] = 1;
        ksort($list);
        break;
    case 2:
        $deep = &$warm[0]['a']['deep'];
        $deep['er'] = 'by reference';
        foreach ($warm[1] as $key => &$item) { $item = $key; }
        break;
    case 3:
        Settings::$shared['b'] = null;
        array_walk_recursive(Settings::$shared, function (&$value) { $value = 'walked'; });
        break;
    case 4:
        $text = Settings::TEXT;
        $text .= '!';
        $text[0] = 'T';
        $list = Settings::BUILT;
        $list['text']['a'] = $text;
        unset($list['names']['trait'][0]);
        break;
}
show('after');
echo json_encode([$list, $warm]), "\n";
