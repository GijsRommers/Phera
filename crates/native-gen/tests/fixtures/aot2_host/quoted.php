<?php
// Constants of classes in other files.
require __DIR__ . '/quoted/before.php';
require __DIR__ . '/quoted/names.php';
require __DIR__ . '/quoted/uses.php';

$uses = new Uses();
echo json_encode($uses->all(5)), "\n";
foreach ([Names::LONG, 'ab', 'the first text of a file without functions', 'x'] as $text) {
    echo $uses->name($text), ' ';
}
echo "\n";
