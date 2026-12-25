<?php
class X { private $p = 1; public ?X $x = null; function m() { return $this->p; } } $x = new X; $r = new ReflectionProperty(X::class, 'p'); $rm = new ReflectionMethod($x, 'm'); $ro = new ReflectionObject($x); $d = new DateTime('2024-02-28 10:00:00 UTC'); $i = new DateInterval('P1D'); $im = new DateTimeImmutable('2020-01-01 UTC'); $per = new DatePeriod($im, $i, 2); $all = [$r, $rm, $d, $i, $x];
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $r->setValue($x, 2); $d->modify('+2 days'); } if ($n == 2) { $all[2]->setTimezone(new DateTimeZone('Europe/Brussels')); $i->d = 9; } if ($n == 3) { $x->x = new X; $r->setValue($x->x, 'inner'); $im = $im->add($i); }
echo $rm->invoke($x), $r->getValue($x), $x->x ? $rm->invoke($x->x) : '', ' ', $d->format('c'), ' ', $im->add($i)->format('c'), ' '; foreach ($per as $q) echo $q->format('md'), ' '; var_dump($all, $ro->hasProperty('p'));
