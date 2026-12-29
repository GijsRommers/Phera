<?php
declare(strict_types=1);

class ParentCalc {
    public static function change(int $i): int { return $i + 2; }
    protected function factor(): int { return 7; }
    private function hidden($x) { return "private:$x"; }
    public function hiddenFromParent($n) { return $this->hidden($n+2); }
    public static function late($n) { return static::change($n); }
    public static function fixed($n) { return self::change($n); }
    public function compose() { return static::level() + self::factor(); }
    public static function level() { return 4; }
    public function mixed(int $x) { return $x * 7; }
    public function offset($n) { return $this->mixed($n + 2); }
    public function callInstance($n) {
        $n += 2;
        $n *= 3;
        $n -= 4;
        $n *= 2;
        return $this->mixed($n + 1);
    }
    public function callStatic($n) {
        $n += 2;
        $n *= 3;
        $n -= 4;
        $n *= 2;
        return static::change($n);
    }
    public function run($n) {
        $s=0;
        for ($i=0; $i<$n; ++$i) $s += static::change($i);
        return $s;
    }
}
class ChildCalc extends ParentCalc {
    public static function change(int $i): int { return $i * 3; }
    public static function level() { return 12; }
    public function mixed(int $x) { return $x - 3; }
    public function hidden($x) { return "child:$x"; }
    public static function inherited($x) { return parent::change($x); }
    public function __call($name,$args) { return $name . $args[0]; }
    public static function __callStatic($name,$args) { return $name . $args[0]; }
}
function viaObject(ParentCalc $o,$x) { return $o->mixed($x*2); }
function viaName($x) { return ParentCalc::change($x); }
function aggregate(ParentCalc $o) {
    $s=0;
    for ($i=0; $i<180000; ++$i) $s += $o->compose() + ChildCalc::level();
    return $s;
}
function arithmeticLoop($n) {
    $s=0;
    for ($i=0; $i<$n; ++$i) $s += ParentCalc::change($i) + ChildCalc::change($i);
    return $s;
}
function guardedSum($a) {
    $s=0;
    try {
        foreach ($a as $v) $s+=$v;
        return $s;
    } finally { $s++; }
}
class Effects {
    public static function write(&$a,$b) { $a[]=$b; }
    public static function fail($a) { throw new Exception("failure " . $a); }
    public static function reenter($f,$n) { return $f($n); }
    #[Deprecated("old")]
    public static function old($n) { return $n+1; }
    #[NoDiscard]
    public static function required($n) { return $n+2; }
    public function __destruct() { echo "drop\n"; }
}
function discard($x) { Effects::required($x); }
function deprecatedCall($x) { return Effects::old($x); }
function boom($x) { return Effects::fail($x); }
function callback($f,$n) { return Effects::reenter($f,$n); }
function missing($o,$i) { return $o->absent($i+2); }
function missingStatic($i) { return ChildCalc::unavailable($i); }
function writeThrough(&$a,$b) { Effects::write($a,$b); }
function denied($x) { return $x->factor(); }
function undefinedSend() { return ParentCalc::change($absent); }

$p=new ParentCalc;
$c=new ChildCalc;
$a=[];
$copy=$a;
$ref=&$a;
$data=range(1,128);
for ($i=0;$i<96;++$i) {
    $o=$i%2?$p:$c;
    $log[]=[$o->callInstance($i),$o->callStatic($i),viaName($i),viaObject($o,$i),$o->offset($i),
            $o->hiddenFromParent($i),$o::fixed($i),$o::late($i),ChildCalc::inherited($i),
            missing($c,$i),missingStatic($i),guardedSum($data)];
    writeThrough($ref,$i);
}
echo md5(serialize([$log,$a,$copy])),"\n";
echo arithmeticLoop(260000)," ",$p->run(260000)," ",$c->run(260000),"\n";
echo aggregate($p)," ",aggregate($c)," ",aggregate($p),"\n";
echo callback(fn($v)=>viaName($v),7),"\n";
writeThrough($a,new Effects());
unset($a,$ref);
set_error_handler(function ($level,$message) {
    echo "$level $message\n";
    return true;
});
discard(4);
echo deprecatedCall(7),"\n";
foreach ([fn()=>viaName("3"),fn()=>boom(12),fn()=>denied($p),fn()=>undefinedSend(),fn()=>viaName(PHP_INT_MAX)] as $fail) {
    try { $fail(); } catch (Throwable $e) {
        echo get_class($e)," ",$e->getMessage()," ",$e->getTrace()[0]['function'],"\n";
    }
}
restore_error_handler();
