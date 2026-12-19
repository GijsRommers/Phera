<?php
// The kinds of work Zend/bench.php of PHP does, written for this test and
// with checked results: loops, calls, string building, arrays and floats.

function simple(int $n): int
{
    $a = 0;
    for ($i = 0; $i < $n; $i++) {
        $a++;
    }
    $half = 0;
    for ($i = 0; $i < $n; $i++) {
        if ($i % 2 == 0) {
            $half += $i;
        } elseif ($i % 3 == 0) {
            $half -= 1;
        }
    }
    return $a + $half;
}

function hallo(string $text): string
{
    return $text;
}

function simple_calls(int $n): int
{
    $length = 0;
    for ($i = 0; $i < $n; $i++) {
        $length += strlen(hallo('hallo'));
    }
    return $length;
}

function mandelbrot(int $size): string
{
    $picture = '';
    for ($row = 0; $row < $size; $row++) {
        for ($column = 0; $column < $size * 2; $column++) {
            $cr = $column / $size - 1.5;
            $ci = 2.0 * $row / $size - 1.0;
            $zr = $zi = 0.0;
            $left = 50;
            while ($left > 0 && $zr * $zr + $zi * $zi < 4.0) {
                $next = $zr * $zr - $zi * $zi + $cr;
                $zi = 2.0 * $zr * $zi + $ci;
                $zr = $next;
                $left--;
            }
            $picture .= $left === 0 ? '*' : '.';
        }
        $picture .= "\n";
    }
    return $picture;
}

function ackermann(int $m, int $n): int
{
    if ($m === 0) {
        return $n + 1;
    }
    return ackermann($m - 1, $n === 0 ? 1 : ackermann($m, $n - 1));
}

function fibonacci(int $n): int
{
    return $n < 2 ? 1 : fibonacci($n - 2) + fibonacci($n - 1);
}

function hexadecimal_keys(int $n): int
{
    $keys = [];
    for ($i = 1; $i <= $n; $i++) {
        $keys[dechex($i)] = $i;
    }
    $found = 0;
    for ($i = $n; $i > 0; $i--) {
        if (isset($keys[(string) $i])) {
            $found++;
        }
    }
    return $found;
}

function random(int $limit): int
{
    static $state = 42;
    $state = ($state * 3877 + 29573) % 139968;
    return $state % $limit;
}

function heapsort(int $n): array
{
    $heap = [];
    for ($i = 1; $i <= $n; $i++) {
        $heap[$i] = random(1000);
    }
    $parent = ($n >> 1) + 1;
    $end = $n;
    while (true) {
        if ($parent > 1) {
            $value = $heap[--$parent];
        } else {
            $value = $heap[$end];
            $heap[$end] = $heap[1];
            if (--$end === 1) {
                $heap[1] = $value;
                return $heap;
            }
        }
        $at = $parent;
        $child = $parent << 1;
        while ($child <= $end) {
            if ($child < $end && $heap[$child] < $heap[$child + 1]) {
                $child++;
            }
            if ($value >= $heap[$child]) {
                break;
            }
            $heap[$at] = $heap[$child];
            $at = $child;
            $child += $child;
        }
        $heap[$at] = $value;
    }
}

function matrix(int $size): array
{
    $count = 1;
    $left = [];
    for ($i = 0; $i < $size; $i++) {
        for ($j = 0; $j < $size; $j++) {
            $left[$i][$j] = $count++;
        }
    }
    $product = [];
    for ($i = 0; $i < $size; $i++) {
        for ($j = 0; $j < $size; $j++) {
            $sum = 0;
            for ($k = 0; $k < $size; $k++) {
                $sum += $left[$i][$k] * $left[$k][$j];
            }
            $product[$i][$j] = $sum;
        }
    }
    return $product;
}

function nested_loop(int $n): int
{
    $x = 0;
    for ($a = 0; $a < $n; $a++) {
        for ($b = 0; $b < $n; $b++) {
            for ($c = 0; $c < $n; $c++) {
                for ($d = 0; $d < $n; $d++) {
                    $x++;
                }
            }
        }
    }
    return $x;
}

function sieve(int $limit): int
{
    $composite = array_fill(0, $limit + 1, false);
    $count = 0;
    for ($i = 2; $i <= $limit; $i++) {
        if ($composite[$i]) {
            continue;
        }
        $count++;
        for ($multiple = $i + $i; $multiple <= $limit; $multiple += $i) {
            $composite[$multiple] = true;
        }
    }
    return $count;
}

function concatenate(int $n): int
{
    $text = '';
    while ($n-- > 0) {
        $text .= "hello\n";
    }
    return strlen($text);
}

var_dump(
    simple(5000),
    simple_calls(2000),
    md5(mandelbrot(20)),
    ackermann(2, 9),
    fibonacci(15),
    hexadecimal_keys(2000),
    md5(implode(',', heapsort(500))),
    md5(json_encode(matrix(12))),
    nested_loop(8),
    sieve(3000),
    concatenate(3000),
);
echo mandelbrot(12);
