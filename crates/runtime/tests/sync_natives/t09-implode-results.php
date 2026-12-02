<?php
// `implode()` and `join()` results of every length class: empty, one
// byte, short enough to live inline (up to 38 bytes), just over, and long;
// with an empty separator, integers, booleans, null, references, and
// values that need the general conversion (floats, `__toString()`, arrays).
// Global and namespaced calls, in and out of functions, cold and hot.

namespace {
    class Name { public function __construct(private string $n) {} public function __toString(): string { return $this->n; } }

    function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

    function cases(): array
    {
        $ref = 'ref';
        $withRef = ['a', &$ref, 'b'];
        return [
            'empty' => [',', []],
            'one-empty' => [',', ['']],
            'one-byte' => [',', ['x']],
            'two-bytes' => ['', ['x', 'y']],
            'single' => [',', ['single piece']],
            'single-int' => [',', [-42]],
            'short' => [', ', ['a', 'bb', 'ccc']],
            'empty-glue' => ['', ['ab', 'cd', 'ef']],
            'ints' => ['-', [0, -1, 1234567890, PHP_INT_MAX, PHP_INT_MIN]],
            'scalars' => ['|', [true, false, null, 7, 'x']],
            'exactly-38' => ['', [str_repeat('a', 30), '12345678']],
            'exactly-39' => ['', [str_repeat('a', 30), '123456789']],
            'glue-crosses' => [str_repeat('-', 20), ['abcdefghij', 'klmnopqrst', 'uvwxyz']],
            'long' => [', ', array_map(fn ($i) => "item number $i", range(1, 40))],
            'reference' => ['+', $withRef],
            'floats' => [',', [1.5, 0.1 + 0.2, -0.0, 1e100]],
            'objects' => [' & ', [new Name('Ann'), new Name('Bob')]],
            'mixed-object' => ['/', ['x', new Name(str_repeat('y', 40)), 3]],
            'utf8' => ['·', ['é', 'ü', '日本']],
        ];
    }

    function plain(int $rounds): void
    {
        foreach (cases() as $label => [$glue, $pieces]) {
            for ($i = 0; $i < $rounds; $i++) {
                $joined = implode($glue, $pieces);
                $other = join($glue, $pieces);
            }
            show($label, [$joined, strlen($joined), $joined === $other]);
        }
        show('one-argument', implode(['a', 'b', 3]));
        show('nested-array', @implode(',', ['a', ['b']]));
        try {
            implode(',', 'not an array');
        } catch (\TypeError $e) {
            show('type-error', $e->getMessage());
        }
        $parts = [];
        for ($i = 0; $i < 5; $i++) {
            $parts[] = $i;
            $short = implode('.', $parts);
            $short .= '!';
            show("grow $i", $short);
        }
    }

    plain(1);
    plain(50);
    $top = implode(',', ['top', 'level']);
    show('top-level', $top);
}

namespace App {
    function namespaced(): void
    {
        foreach (\cases() as $label => [$glue, $pieces]) {
            \show("ns $label", implode($glue, $pieces));
        }
    }
    namespaced();
}
