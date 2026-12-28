<?php
$modes = ['native' => [], 'emulated' => [PDO::ATTR_EMULATE_PREPARES => true], 'unnamed' => [Pdo\Pgsql::ATTR_DISABLE_PREPARES => true]]; $text = 'TEXT';
$open = fn ($options) => new PDO('pgsql:host=127.0.0.1;port=54329;dbname=phera_test', 'phera', 'phera', $options);
require __DIR__ . '/bound_by_value.inc';
