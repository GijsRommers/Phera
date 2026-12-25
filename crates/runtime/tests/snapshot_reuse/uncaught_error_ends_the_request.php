<?php
class Ctx { public $open = 0; public $parts = []; function in($f) { $this->open++; $this->parts[] = $this->open; $f($this); $this->open--; } } $ctx = new Ctx; set_exception_handler(function ($e) use ($ctx) { echo get_class($e), $ctx->open, count($ctx->parts); });
Phera\snapshot();
$n = $_GET['n'];
$ctx->in(function ($c) use ($n) { $c->in(function ($c) use ($n) { if ($n == 1) throw new DomainException; if ($n == 2) $c->missing(); if ($n == 3) exit('exit' . $c->open); }); }); echo $ctx->open, json_encode($ctx->parts);
