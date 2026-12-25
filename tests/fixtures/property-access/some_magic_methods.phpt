--TEST--
Undeclared properties of classes with only some of the magic methods
--FILE--
<?php
// Undeclared properties of classes that have only some of the magic methods.
#[AllowDynamicProperties]
class OnlySet {
    public $known = 0;
    public array $log = [];
    public function __set($name, $value) { $this->log[] = "set $name=$value"; }
}
#[AllowDynamicProperties]
class OnlyGet {
    public $known = 0;
    public array $log = [];
    public function __get($name) { $this->log[] = "get $name"; return "magic $name"; }
}
#[AllowDynamicProperties]
class Stores {
    public $known = 0;
    public array $log = [];
    public function __set($name, $value) { $this->log[] = "store $name"; $this->$name = $value; }
    public function __unset($name) { $this->log[] = "unset $name"; }
}
class StoresMore extends Stores { public $extra = 1; }
#[AllowDynamicProperties]
class None { public $known = 0; public array $log = []; }
class Declares { public $extra = 'declared'; public $known = 0; public array $log = []; }

function write(object $o, $value) { $o->extra = $value; }
function read(object $o) { return $o->extra; }
function quiet(object $o) { return $o->extra ?? 'none'; }
function drop(object $o) { unset($o->extra); }
function count_up(object $o) { $o->extra++; }
function both(object $o, $value) { $o->extra = $value; $seen = $o->extra ?? 'none'; $o->extra = $seen; return $seen; }

set_error_handler(function ($level, $message) { echo "  [$message]\n"; return true; });

$classes = [OnlySet::class, OnlyGet::class, Stores::class, StoresMore::class, None::class, Declares::class];
echo "one class at a time\n";
foreach ($classes as $class) {
    $o = new $class;
    for ($i = 0; $i < 3; $i++) {
        write($o, $i);
        echo $class, ' ', var_export(read($o), true), ' ', var_export(quiet($o), true), "\n";
    }
    drop($o);
    echo '  dropped: ', var_export(quiet($o), true), "\n";
    write($o, 'again');
    write($o, 'twice');
    echo '  ', var_export(both($o, 'both'), true), "\n";
    echo '  ', implode(', ', $o->log), "\n";
}

echo "all classes at one site\n";
$objects = array_map(fn($class) => new $class, $classes);
for ($i = 0; $i < 2; $i++) {
    foreach ($objects as $o) {
        write($o, $i);
        write($o, $i + 10);
        count_up($o);
        echo $o::class, ' ', var_export(read($o), true), ' ', var_export(both($o, $i), true), "\n";
        drop($o);
        drop($o);
    }
}
foreach ($objects as $o) {
    echo $o::class, ': ', implode(', ', $o->log), "\n";
}

echo "a dynamic property from outside the magic method\n";
$o = new OnlySet;
write($o, 1);
(function () { $this->log[] = 'inside'; })->call($o);
foreach (['extra' => 'array'] as $name => $value) {
    $o = (object) [$name => $value];
    write($o, 2);
    echo read($o), "\n";
}
$copy = unserialize('O:7:"OnlySet":1:{s:5:"extra";s:5:"there";}');
echo read($copy), "\n";
write($copy, 'direct');
write($copy, 'direct again');
echo read($copy), ' ', count($copy->log), "\n";
drop($copy);
write($copy, 'now magic');
echo quiet($copy), ' ', implode(', ', $copy->log), "\n";
--EXPECT--
one class at a time
OnlySet   [Undefined property: OnlySet::$extra]
NULL 'none'
OnlySet   [Undefined property: OnlySet::$extra]
NULL 'none'
OnlySet   [Undefined property: OnlySet::$extra]
NULL 'none'
  dropped: 'none'
  'none'
  set extra=0, set extra=1, set extra=2, set extra=again, set extra=twice, set extra=both, set extra=none
OnlyGet 0 0
OnlyGet 1 1
OnlyGet 2 2
  dropped: 'magic extra'
  'both'
  get extra
Stores 0 0
Stores 1 1
Stores 2 2
  dropped: 'none'
  'both'
  store extra, store extra
StoresMore 0 0
StoresMore 1 1
StoresMore 2 2
  dropped: 'none'
  'both'
  store extra
None 0 0
None 1 1
None 2 2
  dropped: 'none'
  'both'
  
Declares 0 0
Declares 1 1
Declares 2 2
  dropped: 'none'
  'both'
  
all classes at one site
  [Undefined property: OnlySet::$extra]
OnlySet 1 0
OnlyGet 11 0
Stores 11 0
StoresMore 11 0
None 11 0
Declares 11 0
  [Undefined property: OnlySet::$extra]
OnlySet 1 1
OnlyGet 12 1
Stores 12 1
StoresMore 12 1
None 12 1
Declares 12 1
OnlySet: set extra=0, set extra=10, set extra=1, set extra=11
OnlyGet: 
Stores: store extra, unset extra, store extra, unset extra
StoresMore: unset extra, store extra, unset extra
None: 
Declares: 
a dynamic property from outside the magic method
2
there
direct again 0
none set extra=now magic
