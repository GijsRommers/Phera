<?php
class T { public $p = 1; public ?Throwable $e = null; function fail($o) { throw new RuntimeException('in ' . $this->p, 3, new LogicException('before')); } } $t = new T; try { $t->fail($t); } catch (Exception $e) { $t->e = $e; }
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $t->p = 2; try { $t->fail([$t]); } catch (Exception $x) { echo $x->getMessage(), $x->getTrace()[0]['function']; } } if ($n == 2) { $e = null; $t->e = null; } if ($n == 3) { set_exception_handler(function ($x) use ($t) { $t->p++; echo get_class($x), $t->p; }); $t->fail($t); }
echo $t->e?->getMessage(), $t->e?->getLine(), $t->e?->getPrevious()->getMessage(), ' ', spl_object_id(new T);
