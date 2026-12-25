<?php
class Load { public $asked = []; function load($c) { $this->asked[] = $c; if ($c === 'Made') { eval('class Made { public $x = 1; static $s = 0; }'); } } } class Err { public $n = 0; function on($no, $m) { $this->n++; if ($m !== 'Undefined variable $undefined') echo "[$m]"; return true; } }
$l = new Load; spl_autoload_register([$l, 'load']); $err = new Err; set_error_handler([$err, 'on']); echo $undefined;
Phera\snapshot();
$n = $_GET['n'];
var_dump(class_exists('Made', false)); if ($n == 1) { $m = new Made; $m->x++; Made::$s++; var_dump($m, Made::$s); } if ($n == 2) { restore_error_handler(); spl_autoload_unregister([$l, 'load']); } else { echo $other; } if ($n == 3) { class_exists('Nope'); $err->on(1, 'direct'); }
var_dump($l->asked, $err->n, count(spl_autoload_functions()));
