--TEST--
A compound assignment warns once for each undefined variable
--FILE--
<?php
// Each undefined variable of `$total += $amount` gives one warning.
set_error_handler(function ($level, $message) { echo "[$message]"; return true; });
function add() { for ($i = 0; $i < 3; $i++) { $total += $amount; } echo json_encode($total), "\n"; }
function join_text() { for ($i = 0; $i < 3; $i++) { $text .= $part; } echo json_encode($text), "\n"; }
function subtract_from_null() { $total = null; $total -= $amount; echo json_encode($total), "\n"; }
function subtract_from_number() { $total = 2; $total -= $amount; echo json_encode($total), "\n"; }
function multiply_float() { $total = 1.5; $total *= $amount; echo json_encode($total), "\n"; }
function append_to_text() { $text = 'a'; $text .= $part; echo json_encode($text), "\n"; }
function known_right_side() { $total += 3; $text .= 'x'; echo json_encode([$total, $text]), "\n"; }
function with_itself() { $total += $total; echo json_encode($total), "\n"; }
function while_loop() { $i = 0; while ($i < 3) { $i++; $total += $amount; } echo json_encode($total), "\n"; }
function references() { global $shared; $shared += $amount; $alias = &$other; $alias += $amount; echo json_encode([$shared, $other]), "\n"; }
function other_operators() {
    $a **= $x; $b <<= $x; $c >>= $x; $d &= $x; $e |= $x; $f ^= $x;
    echo json_encode([$a, $b, $c, $d, $e, $f]), "\n";
}
foreach (['add', 'join_text', 'subtract_from_null', 'subtract_from_number', 'multiply_float', 'append_to_text',
    'known_right_side', 'with_itself', 'while_loop', 'references', 'other_operators'] as $case) {
    echo "$case: ";
    $case();
}
for ($i = 0; $i < 3; $i++) { $missing += $nowhere; }
$text .= $nowhere;
?>
--EXPECT--
add: [Undefined variable $amount][Undefined variable $total][Undefined variable $amount][Undefined variable $amount]0
join_text: [Undefined variable $part][Undefined variable $text][Undefined variable $part][Undefined variable $part]""
subtract_from_null: [Undefined variable $amount]0
subtract_from_number: [Undefined variable $amount]2
multiply_float: [Undefined variable $amount]0
append_to_text: [Undefined variable $part]"a"
known_right_side: [Undefined variable $total][Undefined variable $text][3,"x"]
with_itself: [Undefined variable $total][Undefined variable $total]0
while_loop: [Undefined variable $amount][Undefined variable $total][Undefined variable $amount][Undefined variable $amount]0
references: [Undefined variable $amount][Undefined variable $amount][0,0]
other_operators: [Undefined variable $x][Undefined variable $a][Undefined variable $x][Undefined variable $b][Undefined variable $x][Undefined variable $c][Undefined variable $x][Undefined variable $d][Undefined variable $x][Undefined variable $e][Undefined variable $x][Undefined variable $f][1,0,0,0,0,0]
[Undefined variable $nowhere][Undefined variable $missing][Undefined variable $nowhere][Undefined variable $nowhere][Undefined variable $nowhere][Undefined variable $text]
