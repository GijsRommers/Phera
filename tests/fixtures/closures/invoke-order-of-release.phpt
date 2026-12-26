--TEST--
Closure::__invoke(): what is released when, and by-reference parameters
--FILE--
<?php
#[AllowDynamicProperties]
class Named
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~$this->name "; }
}
$closure = function ($argument) {
    $local = new Named('local');
    echo 'body ';
};
$captured = new Named('captured');
function plain($argument) { echo 'plain '; }
for ($i = 0; $i < 3; ++$i) {
    $closure->__invoke(new Named('argument'));
    echo "|\n";
    $kept = new Named('kept');
    $closure->__invoke($kept);
    echo '| ';
    unset($kept);
    echo "|\n";
    (function ($argument) use ($captured) { echo $captured->name, ' '; })->__invoke(new Named('argument'));
    echo "|\n";
    plain(...)->__invoke(new Named('argument'));
    echo "|\n";
    $own = new Named('own');
    $own->self = function () use (&$own) { $own = null; echo 'released '; };
    $own->self->__invoke();
    echo "|\n";
}
$add = function (&$number, int $by = 1) { $number += $by; };
$number = 1;
for ($i = 0; $i < 3; ++$i) {
    $add->__invoke($number);
    $add->__invoke($number, 10);
    $add->__invoke($number, '5');
    echo $number, ' ';
}
--EXPECT--
body ~local ~argument |
body ~local | ~kept |
captured ~argument |
plain ~argument |
~own released |
body ~local ~argument |
body ~local | ~kept |
captured ~argument |
plain ~argument |
~own released |
body ~local ~argument |
body ~local | ~kept |
captured ~argument |
plain ~argument |
~own released |
17 33 49 ~captured 