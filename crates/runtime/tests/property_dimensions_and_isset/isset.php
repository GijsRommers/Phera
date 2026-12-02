<?php
// `isset()`, `empty()` and `??` of properties that call `__isset` and
// `__get`, entered by the interpreter loop.
// Every case runs at counts 1, 3 and 300 so that it is seen cold and hot.
error_reporting(E_ALL);
ini_set('display_errors', '1');

function t(string $name, callable $f): void
{
    foreach ([1, 3, 300] as $n) {
        ob_start();
        try {
            $r = $f($n);
        } catch (\Throwable $e) {
            $r = get_class($e) . ':' . $e->getMessage() . '@' . $e->getLine();
        }
        $o = str_replace(__DIR__, '%DIR%', ob_get_clean());
        echo "$name n=$n r=", json_encode($r), " out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}

class Model
{
    protected array $attributes = ['name' => 'Ann', 'zero' => 0, 'null' => null, 'empty' => ''];
    protected array $relations = [];
    private $secret = 'hidden';
    public $pub = 'public';
    public $pubNull = null;

    public function __construct(array $relations = []) { $this->relations = $relations; }

    public function __get($key)
    {
        echo "__get($key)\n";
        if ($key === 'boom') { throw new RuntimeException('get boom'); }
        if ($key === 'self') { return isset($this->self) ? 'inner set' : 'inner unset'; }
        return $this->attributes[$key] ?? $this->relations[$key] ?? null;
    }

    public function __isset($key)
    {
        echo "__isset($key)\n";
        if ($key === 'issetboom') { throw new LogicException('isset boom'); }
        if ($key === 'boom') { return true; }
        if ($key === 'self') { return isset($this->self) || true; }
        if ($key === 'numeric') { return 1; }
        if ($key === 'stringy') { return '0'; }
        return isset($this->attributes[$key]) || isset($this->relations[$key]) || array_key_exists($key, $this->attributes);
    }

    public function inside() { return [isset($this->secret), $this->secret ?? 'x', isset($this->name), empty($this->zero)]; }
}

class GetOnly
{
    public function __get($key) { echo "__get($key)\n"; return $key === 'there' ? 'value' : null; }
}

class IssetOnly
{
    public function __isset($key) { echo "__isset($key)\n"; return true; }
}

class TypedIsset
{
    public function __get(string $key): string { echo "__get($key)\n"; return strtoupper($key); }
    public function __isset(string $key): bool { echo "__isset($key)\n"; $key = 'changed'; return true; }
}

t('isset', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->name), isset($m->zero), isset($m->null), isset($m->missing), isset($m->numeric), isset($m->stringy)]; }
    return $r;
});
t('empty', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [empty($m->name), empty($m->zero), empty($m->null), empty($m->empty), empty($m->missing)]; }
    return $r;
});
t('coalesce', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [$m->name ?? 'd', $m->zero ?? 'd', $m->null ?? 'd', $m->missing ?? 'd', $m->empty ?? 'd']; }
    return $r;
});
t('out of scope and inside', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->secret), $m->secret ?? 'd', empty($m->secret), $m->inside()]; }
    return $r;
});
t('declared public', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->pub), isset($m->pubNull), $m->pubNull ?? 'd', empty($m->pub)]; }
    return $r;
});
t('dynamic property wins', function ($n) {
    $r = [];
    for ($i = 0; $i < $n; $i++) {
        $m = new GetOnly; $m->dyn = 0;
        $r = [isset($m->dyn), empty($m->dyn), $m->dyn ?? 'd'];
        unset($m->dyn);
        $r[] = [isset($m->dyn), $m->dyn ?? 'd'];
    }
    return $r;
});
t('get only', function ($n) {
    $m = new GetOnly; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->there), empty($m->there), $m->there ?? 'd', $m->missing ?? 'd']; }
    return $r;
});
t('isset only', function ($n) {
    $m = new IssetOnly; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->a), empty($m->a), $m->a ?? 'd']; }
    return $r;
});
t('typed and changed parameter', function ($n) {
    $m = new TypedIsset; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->abc), empty($m->abc), $m->abc ?? 'd']; }
    return $r;
});
t('recursion guard', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $r = [isset($m->self), $m->self ?? 'd', empty($m->self)]; }
    return $r;
});
t('isset throws', function ($n) {
    $m = new Model;
    for ($i = 0; $i < $n; $i++) { $x = isset($m->issetboom); }
});
t('isset throws then guard is gone', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) {
        try { $x = $m->issetboom ?? 'd'; } catch (LogicException $e) { $r[] = $e->getMessage(); }
        $r[] = isset($m->name);
    }
    return array_slice($r, 0, 4);
});
t('get after isset throws', function ($n) {
    $m = new Model;
    for ($i = 0; $i < $n; $i++) { $x = $m->boom ?? 'd'; }
});
t('empty get throws', function ($n) {
    $m = new Model;
    for ($i = 0; $i < $n; $i++) { $x = empty($m->boom); }
});
t('chained', function ($n) {
    $user = new Model; $chirp = new Model(['user' => $user]); $holder = new stdClass; $holder->model = $chirp; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [$chirp->user->name, isset($chirp->user->name), $chirp->user->missing ?? 'd', isset($holder->model->user),
            $holder->model->name ?? 'd', empty($holder->model->zero), $chirp->nothing->name ?? 'd'];
    }
    return $r;
});
t('this inside a method', function ($n) {
    $m = new class extends Model {
        public function probe() { return [isset($this->name), $this->missing ?? 'd', empty($this->zero)]; }
    };
    $r = [];
    for ($i = 0; $i < $n; $i++) { $r = $m->probe(); }
    return $r;
});
t('different classes at one site', function ($n) {
    $objects = [new Model, new GetOnly, new IssetOnly, new stdClass, new TypedIsset]; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [];
        foreach ($objects as $o) { $r[] = [isset($o->name), $o->name ?? 'd', empty($o->name)]; }
    }
    return $r;
});
t('assigned result', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $a = isset($m->name); $b = isset($m->missing); $c = !isset($m->name); $r = [$a, $b, $c, isset($m->name, $m->zero), isset($m->name, $m->missing)]; }
    return $r;
});
