--TEST--
Direct local operands preserve undefined warnings, conversion reentry, aliases and destruction
--FILE--
<?php
namespace LocalOperands;
class Conversion {
    public function __construct(public string $name) {}
    public function __toString() {
        echo "string $this->name\n";
        if ($this->name === "bad") throw new \Exception("conversion");
        return $this->name;
    }
    public function __destruct() { echo "drop $this->name\n"; }
}
function convert($input) {
    try {
        return strtoupper((string) $input);
    } finally {
        echo "finally\n";
    }
}
function check($v) { return $v instanceof Conversion; }
function negate($v) { return !$v; }
function number($v) { return (int)$v; }
function maybe($condition) {
    if ($condition) $value = 7;
    return (int)$value;
}
function aliased(&$value) {
    $old = (string) $value;
    $value = "changed";
    return $old;
}
echo convert(new Conversion("ok")), "\n";
try { convert(new Conversion("bad")); }
catch (\Exception $e) { echo $e->getMessage(), "\n"; }
var_dump(check(new Conversion("type")), check(null), negate(0), number("12"));
set_error_handler(function ($severity, $message) {
    echo $message, "\n";
    var_dump(number("34"));
    return true;
});
var_dump(maybe(true), maybe(false), negate(NAN));
restore_error_handler();
$value = new Conversion("alias");
echo aliased($value), "/", $value, "\n";
--EXPECT--
string ok
finally
drop ok
OK
string bad
finally
conversion
drop type
bool(true)
bool(false)
bool(true)
int(12)
Undefined variable $value
int(34)
unexpected NAN value was coerced to bool
int(34)
int(7)
int(0)
bool(false)
string alias
drop alias
alias/changed
drop bad
