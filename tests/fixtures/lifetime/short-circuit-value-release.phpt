--TEST--
Temporary receivers and boolean operands are destroyed before the next argument
--FILE--
<?php
class Watched {
    public int $present = 1;
    function __construct(private string $id) { echo "make $id\n"; }
    function __destruct() { echo "drop $this->id\n"; }
}
function watch(string $id) { return new Watched($id); }
function done(string $id): bool { echo "$id\n"; return true; }
var_dump(isset(watch('isset')->present), done('after isset'));
var_dump(isset(watch('or')->present) || done('skipped'), done('after or'));
var_dump(watch('lhs') && done('rhs'), done('after and'));
var_dump(done('lhs') && watch('rhs'), done('after and'));
var_dump(isset(watch('miss')->absent, watch('skipped')->present), done('after miss'));
--EXPECT--
make isset
drop isset
after isset
bool(true)
bool(true)
make or
drop or
after or
bool(true)
bool(true)
make lhs
drop lhs
rhs
after and
bool(true)
bool(true)
lhs
make rhs
drop rhs
after and
bool(true)
bool(true)
make miss
drop miss
after miss
bool(false)
bool(true)
