<?php
declare(strict_types=1);

namespace Filters;

function select(array $data): array {
    $out = [];
    foreach ($data as $key => $value) {
        if (str_starts_with($key, "p\0")) {
            $out[] = $value;
            $data['late'] = 'added';
        } elseif (\in_array($key, ['special', 'also', '07'], true)) {
            $out[] = $key;
        }
    }
    return [$out, $key ?? null, $value ?? null];
}

function suffix(array $data): array {
    $out = [];
    foreach ($data as $key => $value) {
        if (\str_ends_with($key, 'last')) {
            $out[] = $value;
        }
    }
    return [$out, $key, $value];
}

function typed(array $data): void {
    $box = new class { public int $n = 0; };
    $value = &$box->n;
    foreach ($data as $key => $value) {
        if (\in_array($key, ['accept'], true)) {
            echo "hit";
        }
    }
}

function observed(array $data): void {
    foreach ($data as $key => $value) {
        if (\str_starts_with($key, 'unused')) {
            echo 'hit';
        } else {
            echo $value;
        }
    }
    echo "\n";
}

$data = [];
for ($i = 0; $i < 25; ++$i) $data["miss$i"] = $i;
if (\function_exists('Phera\snapshot')) \Phera\snapshot();

// Empty iteration cannot bind a namespaced call. Alternate which function
// the very same call site first resolves to on a recycled worker.
echo json_encode(select([])), "\n";
if (($_GET['mutate'] ?? getenv('MUTATE')) === '1') {
    function str_starts_with($key, $prefix) {
        echo "shadow $key\n";
        return $key === 'miss2';
    }
}
echo json_encode(select($data)), "\n";
echo json_encode(select($data + ['special' => 28, "p\0x" => 29, '07' => 30])), "\n";
echo json_encode(select($data + ["p\0x" => 31, 'also' => 32, 'tail' => 33])), "\n";
echo json_encode(suffix($data + ['the-last' => 34, 'tail' => 35])), "\n";
observed($data);

$typed = $data;
$typed['miss5'] = 'invalid';
try {
    typed($typed);
} catch (\TypeError $e) {
    echo "reference type error\n";
}
$hole = $data;
unset($hole['miss4']);
$hole['miss6'] = &$i;
echo json_encode(suffix($hole + ['last' => 36])), "\n";
try {
    suffix($data + [99 => 'numeric key']);
} catch (\TypeError $e) {
    echo "key type error\n";
}
