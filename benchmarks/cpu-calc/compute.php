<?php
declare(strict_types=1);

function mandelbrot(int $size): string
{
    $pixels = '';
    for ($y = 0; $y < $size; ++$y) {
        $cy = 2 * $y / $size - 1;
        for ($x = 0; $x < $size; ++$x) {
            $cx = 2 * $x / $size - 1.5;
            $r = $i = 0.0;
            for ($n = 0; $n < 50 && $r * $r + $i * $i <= 4; ++$n) {
                $next = $r * $r - $i * $i + $cx;
                $i = 2 * $r * $i + $cy;
                $r = $next;
            }
            $pixels .= chr($n);
        }
    }
    return $pixels;
}

function nbody(int $steps): string
{
    // Five bodies in a plane, with G = 1. Accumulate pairwise velocity changes.
    $mass = [1.0, 0.001, 0.002, 0.0003, 0.0001];
    $x = [0.0, 1.0, -2.0, 3.0, -4.0];
    $y = $vx = array_fill(0, 5, 0.0);
    $vy = [0.0, 1.0, -0.71, 0.58, -0.5];
    $dt = 0.001;
    for ($step = 0; $step < $steps; ++$step) {
        for ($i = 0; $i < 5; ++$i) {
            for ($j = $i + 1; $j < 5; ++$j) {
                $dx = $x[$i] - $x[$j];
                $dy = $y[$i] - $y[$j];
                $d2 = $dx * $dx + $dy * $dy;
                $scale = $dt / ($d2 * sqrt($d2));
                $vx[$i] -= $dx * $scale * $mass[$j];
                $vy[$i] -= $dy * $scale * $mass[$j];
                $vx[$j] += $dx * $scale * $mass[$i];
                $vy[$j] += $dy * $scale * $mass[$i];
            }
        }
        for ($i = 0; $i < 5; ++$i) {
            $x[$i] += $dt * $vx[$i];
            $y[$i] += $dt * $vy[$i];
        }
    }
    $result = '';
    for ($i = 0; $i < 5; ++$i) {
        $result .= sprintf('%.9f,%.9f;', $x[$i], $y[$i]);
    }
    return $result;
}

function multiplyAtA(array $vector): array
{
    foreach ([false, true] as $transpose) {
        $out = [];
        foreach ($vector as $i => $_) {
            $sum = 0.0;
            foreach ($vector as $j => $value) {
                $sum += $value / (($i + $j) * ($i + $j + 1) / 2 + ($transpose ? $j : $i) + 1);
            }
            $out[] = $sum;
        }
        $vector = $out;
    }
    return $vector;
}

function spectralNorm(int $size): string
{
    $u = array_fill(0, $size, 1.0);
    for ($i = 0; $i < 10; ++$i) {
        $v = multiplyAtA($u);
        $u = multiplyAtA($v);
    }
    $uv = $vv = 0.0;
    foreach ($v as $i => $value) {
        $uv += $u[$i] * $value;
        $vv += $value * $value;
    }
    return sprintf('%.9f', sqrt($uv / $vv));
}

function fannkuch(int $n): string
{
    $perm = range(0, $n - 1);
    $count = [];
    $r = $n;
    $checksum = $max = $index = 0;
    while (true) {
        while ($r > 1) {
            $count[$r - 1] = $r;
            --$r;
        }
        $copy = $perm;
        $flips = 0;
        while ($copy[0] !== 0) {
            for ($i = 0, $j = $copy[0]; $i < $j; ++$i, --$j) {
                $tmp = $copy[$i];
                $copy[$i] = $copy[$j];
                $copy[$j] = $tmp;
            }
            ++$flips;
        }
        $max = max($max, $flips);
        $checksum += $index++ % 2 ? -$flips : $flips;
        while (true) {
            if ($r === $n) {
                return "$checksum,$max";
            }
            $first = $perm[0];
            for ($i = 0; $i < $r; ++$i) {
                $perm[$i] = $perm[$i + 1];
            }
            $perm[$r] = $first;
            if (--$count[$r] > 0) {
                break;
            }
            ++$r;
        }
    }
}

final class Tree
{
    private ?Tree $left = null;
    private ?Tree $right = null;

    public function __construct(int $depth)
    {
        if ($depth > 0) {
            $this->left = new Tree($depth - 1);
            $this->right = new Tree($depth - 1);
        }
    }

    public function check(): int
    {
        return $this->left === null ? 1 : 1 + $this->left->check() + $this->right->check();
    }
}

function trees(int $depth): string
{
    $longLived = new Tree($depth);
    $total = (new Tree($depth + 1))->check();
    for ($d = 4; $d <= $depth; $d += 2) {
        for ($i = 0; $i < (1 << ($depth - $d + 4)); ++$i) {
            $total += (new Tree($d))->check();
        }
    }
    return (string) ($total + $longLived->check());
}

function sieve(int $limit): string
{
    $composite = array_fill(0, 1 + ($limit >> 5), 0);
    $composite[0] = 3;
    for ($i = 2; $i * $i <= $limit; ++$i) {
        if (($composite[$i >> 5] & (1 << ($i & 31))) === 0) {
            for ($j = $i * $i; $j <= $limit; $j += $i) {
                $composite[$j >> 5] |= 1 << ($j & 31);
            }
        }
    }
    return implode(',', $composite);
}

function matrix(int $size): string
{
    $a = $b = $out = [];
    for ($i = 0; $i < $size; ++$i) {
        for ($j = 0; $j < $size; ++$j) {
            $a[$i][$j] = ($i + 3 * $j) % 17;
            $b[$i][$j] = ($i * $j + 1) % 23;
        }
    }
    for ($i = 0; $i < $size; ++$i) {
        for ($j = 0; $j < $size; ++$j) {
            $sum = 0;
            for ($k = 0; $k < $size; ++$k) {
                $sum += $a[$i][$k] * $b[$k][$j];
            }
            $out[] = $sum;
        }
    }
    return implode(',', $out);
}

function messages(int $count): string
{
    $result = '';
    for ($i = 0; $i < $count; ++$i) {
        $json = json_encode(['id' => $i, 'message' => "Order #$i: mail user$i@example.org"]);
        $data = json_decode($json, true);
        $clean = preg_replace('/[\w.]+@[\w.]+/', '[redacted]', $data['message']);
        $result .= hash_hmac('sha256', $clean, 'bench', true);
    }
    return $result;
}

$result = match (getenv('BENCH_CASE') ?: 'mandelbrot') {
    'mandelbrot' => mandelbrot(128),
    'n-body' => nbody(10000),
    'spectral-norm' => spectralNorm(100),
    'fannkuch-redux' => fannkuch(8),
    'binary-trees' => trees(12),
    'sieve' => sieve(500000),
    'matrix' => matrix(80),
    'json-crypto-regex' => messages(10000),
};
echo hash('sha256', $result), "\n";
