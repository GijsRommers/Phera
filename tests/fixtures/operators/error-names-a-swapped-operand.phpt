--TEST--
The type error of a symmetric operator names a pipe, yield or eval before a call's value
--FILE--
<?php
function a() { return []; }
function n() { return null; }
function gen($which) {
    $a = [];
    $n = null;
    return match ($which) {
        'pipe, call' => (1 |> (fn($x) => [])) * n(),
        'call, pipe' => n() * (1 |> (fn($x) => [])),
        'yield, call' => (yield []) * n(),
        'eval, call' => eval('return [];') * n(),
        'yield, variable' => (yield []) * $n,
        'variable, yield' => $a * (yield null),
        'pipe, variable' => (1 |> (fn($x) => [])) * $n,
        'variable, pipe' => $a * (1 |> (fn($x) => null)),
        'call, call' => a() * n(),
        'temporary, call' => (array) null * n(),
        'call, temporary' => n() * (array) null,
        'literal, call' => [] * n(),
        'call, literal' => n() * [],
    };
}
foreach (['pipe, call', 'call, pipe', 'yield, call', 'eval, call', 'yield, variable', 'variable, yield',
    'pipe, variable', 'variable, pipe', 'call, call', 'temporary, call', 'call, temporary', 'literal, call',
    'call, literal'] as $which) {
    try {
        $generator = gen($which);
        while ($generator->valid()) {
            $generator->send($generator->current());
        }
    } catch (TypeError $e) {
        echo $which, ': ', $e->getMessage(), "\n";
    }
}
--EXPECT--
pipe, call: Unsupported operand types: array * null
call, pipe: Unsupported operand types: null * array
yield, call: Unsupported operand types: array * null
eval, call: Unsupported operand types: array * null
yield, variable: Unsupported operand types: null * array
variable, yield: Unsupported operand types: array * null
pipe, variable: Unsupported operand types: null * array
variable, pipe: Unsupported operand types: array * null
call, call: Unsupported operand types: array * null
temporary, call: Unsupported operand types: null * array
call, temporary: Unsupported operand types: null * array
literal, call: Unsupported operand types: null * array
call, literal: Unsupported operand types: null * array
