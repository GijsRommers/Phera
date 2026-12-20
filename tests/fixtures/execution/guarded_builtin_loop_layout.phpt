--TEST--
Looped namespace guards retain first binding, overrides by reference, and exception regions
--FILE--
<?php
namespace App;
class Reporter {
    function show($label, $n) { echo "$label=$n\n"; }
}
function run($items, $reporter) {
    $text = 'abc';
    foreach ($items as $i) {
        $size = strlen($text);
        if ($i === 0) {
            function strlen(&$value) {
                $value .= '!';
                return 100 + \strlen($value);
            }
            function strpos(&$value, $needle) {
                if ($value === 'abc!!') {
                    throw new \RuntimeException('caught');
                }
                return \strpos($value, $needle);
            }
        }
        $override = strlen($text);
        $reporter->show($text, $size + $override);
        try {
            echo strpos($text, 'b'), "\n";
        } catch (\RuntimeException $error) {
            echo $error->getMessage(), "\n";
        } finally {
            echo "done $i\n";
        }
    }
}
run([0, 1, 2], new Reporter);
--EXPECT--
abc!=107
1
done 0
abc!!=109
caught
done 1
abc!!!=111
1
done 2
