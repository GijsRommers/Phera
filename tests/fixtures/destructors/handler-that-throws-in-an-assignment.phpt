--TEST--
An object that an assignment replaces is destroyed when the error handler throws
--FILE--
<?php
class D {
    function __construct(public $id) {}
    function __destruct() { echo "~{$this->id} "; }
}
$throw = false;
set_error_handler(function ($level, $message) {
    global $throw;
    echo "<$message> ";
    if ($throw) {
        throw new Exception($message);
    }
    return true;
});
function variable() { $d = new D(1); $d = $x; echo 'next '; }
function element() { $d = [new D(2)]; $d[0] = $x; echo 'next '; }
function caught() { $d = new D(3); try { $d = $x; } catch (Exception $e) { echo 'inside '; } echo gettype($d), ' '; }
function finally_() { $d = new D(4); try { $d = $x; echo 'next '; } finally { echo 'finally '; } }
function operator() { $d = new D(5); $d = $x . 'k'; echo 'next '; }
foreach ([false, true] as $throw) {
    foreach (['variable', 'element', 'caught', 'finally_', 'operator'] as $name) {
        try {
            $name();
        } catch (Exception $e) {
            echo 'caught ';
        }
        unset($e);
        echo "after $name\n";
    }
}
--EXPECT--
<Undefined variable $x> ~1 next after variable
<Undefined variable $x> ~2 next after element
<Undefined variable $x> ~3 NULL after caught
<Undefined variable $x> ~4 next finally after finally_
<Undefined variable $x> ~5 next after operator
<Undefined variable $x> ~1 caught after variable
<Undefined variable $x> ~2 caught after element
<Undefined variable $x> ~3 inside NULL after caught
<Undefined variable $x> ~4 finally caught after finally_
<Undefined variable $x> ~5 caught after operator
