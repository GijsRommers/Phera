<?php
class Keep { static $cache; public $c; public $rows; } $rows = ['r' => [new Keep, new Keep], 's' => 'scalar']; Keep::$cache = $rows; $k = new Keep; $k->rows = $rows; $k->c = ['pure' => [1, 2, ['x']]]; $pure = $k->c;
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { Keep::$cache['r'][0]->c = 'seen by all'; Keep::$cache['r'][] = 1; $k->c['pure'][2][0] = 'y'; } if ($n == 2) { $k->rows = null; $rows = null; Keep::$cache['r'][1] = null; } if ($n == 3) { $k->rows['r'][1]->rows = $k; $k->rows['r'] = array_slice($k->rows['r'], 1); }
var_dump(Keep::$cache, $k, $rows, $pure);
