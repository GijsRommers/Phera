<?php
$modes = ['native' => []]; $text = 'TEXT'; $open = fn ($options) => new PDO('sqlite::memory:', null, null, $options);
require __DIR__ . '/bound_by_value.inc';
