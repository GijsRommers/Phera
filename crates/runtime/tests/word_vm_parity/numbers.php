<?php
// Integers where they overflow into floats, and what IEEE 754 makes special.

function fails(Closure $call): void
{
    try {
        var_dump($call());
    } catch (Throwable $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}

function boundaries(int $most, int $least): void
{
    var_dump($most, $least, $most + 1, $least - 1, $most - 1, $least + 1, $most * 2, -$least, $most * -1);
    $up = $most;
    $up++;
    $down = $least;
    $down--;
    $sum = $most;
    $sum += 1;
    $product = $most;
    $product *= $least;
    var_dump($up, $down, $sum, $product, $most + $least, $most - $least);
}

// An integer past 47 bits no longer fits in the value word itself.
function wide(int $edge): void
{
    var_dump($edge, $edge + 1, ($edge + 1) * 4, -$edge - 1, -$edge - 2, ($edge + 1) - 1);
    var_dump($edge + 1 === 140737488355328, $edge + 1 == 140737488355328.0, [$edge + 1 => 'key']);
    for ($i = 0; $i < 3; $i++) {
        $edge++;
    }
    var_dump($edge, $edge % 1000, $edge >> 40, $edge & 0xFF, ~$edge);
}

function loops(): void
{
    $sum = PHP_INT_MAX - 5;
    for ($i = 0; $i < 10; $i++) {
        $sum += 1;
    }
    var_dump($sum);
    $power = 1;
    for ($i = 0; $i < 70; $i++) {
        $power *= 2;
    }
    var_dump($power);
    for ($i = PHP_INT_MAX - 1, $steps = 0; is_int($i); $i++) {
        $steps++;
    }
    var_dump($steps, $i);
}

function floats(float $zero, float $nan): void
{
    var_dump(-$zero, $zero * -1, $zero === -$zero, 1.5 - 1.5, -1.5 + 1.5, round(-0.4));
    echo -$zero, ' ', 1.5e3, ' ', 0.1 + 0.7, ' ', 1 / 3, ' ', 1e100, ' ', 2.0, "\n";
    var_dump($nan == $nan, $nan === $nan, $nan != $nan, $nan < 1.0, $nan > 1.0, $nan <= $nan, $nan <=> 1.0);
    var_dump(INF, -INF, INF - INF, INF > PHP_INT_MAX, 0.1 + 0.2 == 0.3, 1.0 === 1, 1.0 == 1);
    var_dump(is_nan($nan), [$nan] == [$nan], [$zero] === [-$zero], max(-$zero, $zero));
    var_dump(9007199254740993 == 9007199254740992.0, (int) 1e19, (int) -1.9, 7.0 % 4);
}

function operators(): void
{
    var_dump(intdiv(7, 2), 7 % 3, -7 % 3, 7 / 2, 6 / 2, 2 ** 10, 2 ** 63, 2 ** -1, 1 <=> 2);
    var_dump(1 << 62, 1 << 63, 1 << 64, -1 >> 63, 5 & 3, 5 | 3, 5 ^ 3, ~5);
    var_dump('5' + '5.5', '10' == '1e1', 'abc' == 0, null == false, [] == false, '0' == false, '' == null);
    var_dump('abc' <=> 'abd', '10' < '9', '10' < '9a', [1, 2] <=> [1, 3], true && false, true xor true);
    var_dump((int) '12abc', (float) '1.5x', (string) 1.0, (bool) '0', '5' . 6, +'3', -'4.5');
    fails(fn() => 1 % 0);
    fails(fn() => 1 / 0);
    fails(fn() => intdiv(PHP_INT_MIN, -1));
    fails(fn() => 1 << -1);
    fails(fn() => [] + 1);
    fails(fn() => '5 apples' + 3);
    fails(fn() => 'apples' + 3);
}

boundaries(PHP_INT_MAX, PHP_INT_MIN);
wide(140737488355327);
loops();
floats(0.0, NAN);
operators();
