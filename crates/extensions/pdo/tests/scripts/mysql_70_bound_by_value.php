<?php
$modes = ['native' => [PDO::ATTR_EMULATE_PREPARES => false], 'emulated' => [PDO::ATTR_EMULATE_PREPARES => true]]; $text = 'CHAR';
$open = fn ($options) => new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test', 'phera', 'phera', $options);
require __DIR__ . '/bound_by_value.inc';
