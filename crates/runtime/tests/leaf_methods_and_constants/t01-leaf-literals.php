<?php
// Methods whose body is one literal `return`, called often enough for every
// tier, with return types that take the literal as it is and ones that
// convert it or reject it.
class Base {
    public function yes() { return true; }
    public function no(): bool { return false; }
    public function onlyFalse(): false { return false; }
    public function onlyTrue(): true { return true; }
    public function name(): string { return 'id'; }
    public function keyType() { return 'int'; }
    public function ratio(): float { return 1.5; }
    public function list(): array { return ['a', 'b']; }
    public function nothing() { return null; }
    public function maybe(): ?string { return null; }
    public function empty() {}
    public function done(): void {}
    public function doneReturn(): void { return; }
    public function mixedNull(): mixed { return null; }
    public function intFromBool(): int { return true; }
    public function stringFromFloat(): string { return 2.5; }
    public function floatFromString(): float { return '2.5'; }
    public function intFromString(): int { return 'x'; }
    public function nullFromString(): ?int { return '7'; }
    private function secret() { return 'base secret'; }
    public function callSecret() { return $this->secret(); }
    protected function guarded() { return 'guarded'; }
    #[\Deprecated]
    public function old() { return 'old'; }
    public static function make() { return 'made'; }
    public static function lsb() { return static::make(); }
}
class Child extends Base {
    public function name(): string { return 'uuid'; }
    private function secret() { return 'child secret'; }
    public function callGuarded() { return $this->guarded(); }
    public static function make() { return 'child made'; }
}

function show($value) { var_export($value); echo "\n"; }

$objects = [new Base, new Child];
$total = 0;
for ($i = 0; $i < 2000; $i++) {
    $o = $objects[$i % 2];
    $total += ($o->yes() ? 1 : 0) + ($o->no() ? 10 : 0) + strlen($o->name()) + strlen($o->keyType());
    $total += (int) ($o->ratio() * 2) + count($o->list()) + ($o->nothing() === null ? 1 : 0);
    $total += $o->empty() === null ? 1 : 0;
    $total += $o->onlyTrue() && !$o->onlyFalse() ? 1 : 0;
    $o->done();
}
echo $total, "\n";
foreach ($objects as $o) {
    echo get_class($o), "\n";
    foreach (['yes', 'no', 'onlyFalse', 'onlyTrue', 'name', 'keyType', 'ratio', 'list', 'nothing', 'maybe', 'empty', 'done', 'doneReturn', 'mixedNull', 'intFromBool', 'stringFromFloat', 'floatFromString', 'nullFromString', 'callSecret'] as $method) {
        echo $method, ': ';
        show($o->$method());
        echo '  direct: ';
        show(match ($method) {
            'intFromBool' => $o->intFromBool(),
            'stringFromFloat' => $o->stringFromFloat(),
            'floatFromString' => $o->floatFromString(),
            'nullFromString' => $o->nullFromString(),
            'name' => $o->name(),
            'ratio' => $o->ratio(),
            default => $o->$method(),
        });
    }
    try { $o->intFromString(); } catch (TypeError $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; }
    try { $o->guarded(); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
echo (new Child)->callGuarded(), "\n";
// Arguments to a method without parameters are still evaluated.
function side() { echo "side effect\n"; return 1; }
show((new Base)->yes(side(), side()));
// Static calls of literal methods.
show(Base::make());
show(Child::make());
show(Base::lsb());
show(Child::lsb());
for ($i = 0; $i < 3; $i++) { show((new Base)->old()); }
