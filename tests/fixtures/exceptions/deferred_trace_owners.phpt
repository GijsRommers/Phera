--TEST--
An unread Throwable trace keeps its arguments alive and participates in cycle collection
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class TraceArgument {
    public ?Throwable $failure = null;
    function __construct(private string $label) {}
    function __destruct() { echo $this->label, "\n"; }
}
function snapshotFailure($first, $second) {
    return new RuntimeException('failure');
}
$failure = snapshotFailure(new TraceArgument('first'), new TraceArgument('second'));
echo "captured\n";
unset($failure);
echo "released\n";
$arg = new TraceArgument('cycle');
$arg->failure = snapshotFailure($arg, 42);
unset($arg);
var_dump(gc_collect_cycles());
?>
--EXPECT--
captured
first
second
released
cycle
int(5)
