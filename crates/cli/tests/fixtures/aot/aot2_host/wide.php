<?php
// More registers in use at an exit than one word has bits.

final class Walked
{
    public int $a = 1;
    public string $b = 'two';
    public function __destruct() { echo "gone\n"; }
}

function wide(int $n, $table, callable $watch): string
{
    $v0 = $n + 0;
    $v1 = 'text-' . $n . '-1';
    $v2 = $n * 2.5;
    $v3 = $n + 3;
    $v4 = 'text-' . $n . '-4';
    $v5 = $n * 5.5;
    $v6 = $n + 6;
    $v7 = 'text-' . $n . '-7';
    $v8 = $n * 8.5;
    $v9 = $n + 9;
    $v10 = 'text-' . $n . '-10';
    $v11 = $n * 11.5;
    $v12 = $n + 12;
    $v13 = 'text-' . $n . '-13';
    $v14 = $n * 14.5;
    $v15 = $n + 15;
    $v16 = 'text-' . $n . '-16';
    $v17 = $n * 17.5;
    $v18 = $n + 18;
    $v19 = 'text-' . $n . '-19';
    $v20 = $n * 20.5;
    $v21 = $n + 21;
    $v22 = 'text-' . $n . '-22';
    $v23 = $n * 23.5;
    $v24 = $n + 24;
    $v25 = 'text-' . $n . '-25';
    $v26 = $n * 26.5;
    $v27 = $n + 27;
    $v28 = 'text-' . $n . '-28';
    $v29 = $n * 29.5;
    $v30 = $n + 30;
    $v31 = 'text-' . $n . '-31';
    $v32 = $n * 32.5;
    $v33 = $n + 33;
    $v34 = 'text-' . $n . '-34';
    $v35 = $n * 35.5;
    $v36 = $n + 36;
    $v37 = 'text-' . $n . '-37';
    $v38 = $n * 38.5;
    $v39 = $n + 39;
    $v40 = 'text-' . $n . '-40';
    $v41 = $n * 41.5;
    $v42 = $n + 42;
    $v43 = 'text-' . $n . '-43';
    $v44 = $n * 44.5;
    $v45 = $n + 45;
    $v46 = 'text-' . $n . '-46';
    $v47 = $n * 47.5;
    $v48 = $n + 48;
    $v49 = 'text-' . $n . '-49';
    $v50 = $n * 50.5;
    $v51 = $n + 51;
    $v52 = 'text-' . $n . '-52';
    $v53 = $n * 53.5;
    $v54 = $n + 54;
    $v55 = 'text-' . $n . '-55';
    $v56 = $n * 56.5;
    $v57 = $n + 57;
    $v58 = 'text-' . $n . '-58';
    $v59 = $n * 59.5;
    $v60 = $n + 60;
    $v61 = 'text-' . $n . '-61';
    $v62 = $n * 62.5;
    $v63 = $n + 63;
    $v64 = 'text-' . $n . '-64';
    $v65 = $n * 65.5;
    $v66 = $n + 66;
    $v67 = 'text-' . $n . '-67';
    $v68 = $n * 68.5;
    $v69 = $n + 69;
    $v70 = 'text-' . $n . '-70';
    $v71 = $n * 71.5;
    $seen = '';
    foreach ($table as $key => $value) {
        $seen .= $key . '=' . $value . ' ';
    }
    $seen .= $watch($n);
    $seen .= $v0 . ',';
    $seen .= $v2 . ',';
    $seen .= $v4 . ',';
    $seen .= $v6 . ',';
    $seen .= $v8 . ',';
    $seen .= $v10 . ',';
    $seen .= $v12 . ',';
    $seen .= $v14 . ',';
    $seen .= $v16 . ',';
    $seen .= $v18 . ',';
    $seen .= $v20 . ',';
    $seen .= $v22 . ',';
    $seen .= $v24 . ',';
    $seen .= $v26 . ',';
    $seen .= $v28 . ',';
    $seen .= $v30 . ',';
    $seen .= $v32 . ',';
    $seen .= $v34 . ',';
    $seen .= $v36 . ',';
    $seen .= $v38 . ',';
    $seen .= $v40 . ',';
    $seen .= $v42 . ',';
    $seen .= $v44 . ',';
    $seen .= $v46 . ',';
    $seen .= $v48 . ',';
    $seen .= $v50 . ',';
    $seen .= $v52 . ',';
    $seen .= $v54 . ',';
    $seen .= $v56 . ',';
    $seen .= $v58 . ',';
    $seen .= $v60 . ',';
    $seen .= $v62 . ',';
    $seen .= $v64 . ',';
    $seen .= $v66 . ',';
    $seen .= $v68 . ',';
    $seen .= $v70 . ',';
    $seen .= $v1 . ';';
    $seen .= $v3 . ';';
    $seen .= $v5 . ';';
    $seen .= $v7 . ';';
    $seen .= $v9 . ';';
    $seen .= $v11 . ';';
    $seen .= $v13 . ';';
    $seen .= $v15 . ';';
    $seen .= $v17 . ';';
    $seen .= $v19 . ';';
    $seen .= $v21 . ';';
    $seen .= $v23 . ';';
    $seen .= $v25 . ';';
    $seen .= $v27 . ';';
    $seen .= $v29 . ';';
    $seen .= $v31 . ';';
    $seen .= $v33 . ';';
    $seen .= $v35 . ';';
    $seen .= $v37 . ';';
    $seen .= $v39 . ';';
    $seen .= $v41 . ';';
    $seen .= $v43 . ';';
    $seen .= $v45 . ';';
    $seen .= $v47 . ';';
    $seen .= $v49 . ';';
    $seen .= $v51 . ';';
    $seen .= $v53 . ';';
    $seen .= $v55 . ';';
    $seen .= $v57 . ';';
    $seen .= $v59 . ';';
    $seen .= $v61 . ';';
    $seen .= $v63 . ';';
    $seen .= $v65 . ';';
    $seen .= $v67 . ';';
    $seen .= $v69 . ';';
    $seen .= $v71 . ';';
    return $seen;
}

function calls(array $trace): string
{
    return implode(' ', array_map(fn ($frame) => ($frame['function'][0] === '{' ? 'closure' : $frame['function']) . count($frame['args'] ?? []), $trace));
}

$sum = 0;
for ($i = 0; $i < 20; $i++) {
    $sum += strlen(wide($i, ['x' => $i], fn ($n) => (string) $n));
}
echo $sum, "\n";
echo wide(3, new Walked(), fn ($n) => calls(debug_backtrace())), "\n";
try {
    wide(4, ['x' => 1], function ($n) { throw new LogicException("at $n"); });
} catch (LogicException $e) {
    echo $e->getMessage(), ' ', count($e->getTrace()), ' ', $e->getTrace()[1]['function'], "\n";
}
echo wide(PHP_INT_MAX - 40, ['y' => 'z'], fn ($n) => 'big'), "\n";
