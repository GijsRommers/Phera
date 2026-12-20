--TEST--
A readonly redeclaration of an internal property must preserve its non-nullable type
--FILE--
<?php
class Invalid extends Transliterator { public readonly ?string $id; }
--EXPECTF--
Fatal error: Type of Invalid::$id must be string (as in class Transliterator) in %s on line 2
