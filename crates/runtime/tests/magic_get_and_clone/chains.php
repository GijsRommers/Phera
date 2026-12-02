<?php
// Property chains with `__get` in the middle: `$m->author->name` reads
// `$m->author` and then `->name` of what that gave, one property per read.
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
        $shown = str_replace(__DIR__, '%DIR%', json_encode($r));
        echo "$name n=$n r=$shown out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}

class Temp
{
    public $n = 'temp';
    public function __destruct() { echo "destruct temp\n"; }
}

class Author
{
    public $name = 'Ann';
    public ?Author $next = null;
    protected array $attributes = ['email' => 'ann@example.com', 'nothing' => null];

    public function __get($key)
    {
        echo "Author::__get($key)\n";
        return $this->attributes[$key] ?? null;
    }

    public function __isset($key)
    {
        echo "Author::__isset($key)\n";
        return isset($this->attributes[$key]);
    }
}

class Model
{
    public $declared;
    public $nothing = null;
    public $number = 5;
    private $secret;

    public function __construct()
    {
        $this->declared = new Author;
        $this->secret = new Author;
    }

    public function __get($key)
    {
        echo "Model::__get($key)\n";
        return match ($key) {
            'author' => new Author,
            'self' => $this,
            'null' => null,
            'scalar' => 42,
            'text' => 'abc',
            'list' => ['k' => new Author],
            'temp' => new Temp,
            'boom' => throw new RuntimeException("boom $key"),
            'again' => $this->again,
            'other' => $this->author->name,
            default => null,
        };
    }

    public function __isset($key)
    {
        echo "Model::__isset($key)\n";
        return !in_array($key, ['missing', 'null'], true);
    }

    public function secretName()
    {
        return $this->secret->name;
    }
}

class Plain
{
    public $b;
    public $c = 'plain';
}

t('magic-declared', function ($n) { $m = new Model; $r = []; for ($i = 0; $i < $n; $i++) { $r = $m->author->name; } return $r; });
t('magic-magic', function ($n) { $m = new Model; for ($i = 0; $i < $n; $i++) { $r = $m->author->email; } return $r; });
t('three-steps', function ($n) { $m = new Model; for ($i = 0; $i < $n; $i++) { $r = $m->self->author->email; } return $r; });
t('four-steps', function ($n) { $m = new Model; for ($i = 0; $i < $n; $i++) { $r = $m->self->self->author->name; } return $r; });
t('declared-magic', function ($n) { $m = new Model; for ($i = 0; $i < $n; $i++) { $r = $m->declared->email; } return $r; });
t('declared-declared', function ($n) { $p = new Plain; $p->b = new Plain; for ($i = 0; $i < $n; $i++) { $r = $p->b->c; } return $r; });
t('private-in-scope', function ($n) { $m = new Model; for ($i = 0; $i < $n; $i++) { $r = $m->secretName(); } return $r; });
t('private-out-of-scope', function ($n) { $m = new Model; return $m->secret->name; });
t('magic-null', function ($n) { $m = new Model; return $m->null->name; });
t('magic-scalar', function ($n) { $m = new Model; return $m->scalar->name; });
t('magic-string', function ($n) { $m = new Model; return $m->text->name; });
t('declared-null', function ($n) { $m = new Model; return $m->nothing->name; });
t('declared-scalar', function ($n) { $m = new Model; return $m->number->name; });
t('undefined-middle', function ($n) { $p = new Plain; return $p->undefined->c; });
t('magic-then-index', function ($n) { $m = new Model; return $m->list['k']->name; });
t('magic-index-magic', function ($n) { $m = new Model; return $m->list['k']->email; });
t('author-then-method', function ($n) { $m = new Model; return strtoupper($m->author->name); });
t('in-expression', function ($n) { $m = new Model; return $m->author->name . '/' . $m->author->email; });
t('echo', function ($n) { $m = new Model; echo $m->author->name, "\n"; return null; });
t('exception-middle', function ($n) { $m = new Model; return $m->boom->name; });
t('exception-caught', function ($n) {
    $m = new Model;
    for ($i = 0; $i < $n; $i++) {
        try { $r = $m->boom->name; } catch (RuntimeException $e) { $r = $e->getMessage(); }
    }
    return [$r, $m->author->name];
});
t('recursion-guard', function ($n) { $m = new Model; return $m->again->name; });
t('recursion-other-name', function ($n) { $m = new Model; return $m->other; });
t('temp-destructor-echo', function ($n) { $m = new Model; echo "before\n"; echo $m->temp->n, "\n"; echo "after\n"; return null; });
t('temp-destructor-assign', function ($n) { $m = new Model; echo "before\n"; $v = $m->temp->n; echo "after $v\n"; return $v; });
t('temp-destructor-return', function ($n) { $m = new Model; return (function () use ($m) { return $m->temp->n; })(); });
t('isset', function ($n) {
    $m = new Model;
    return [isset($m->author->name), isset($m->author->email), isset($m->author->nope), isset($m->missing->name), isset($m->null->name), isset($m->declared->name), isset($m->nothing->name)];
});
t('empty', function ($n) {
    $m = new Model;
    return [empty($m->author->name), empty($m->author->email), empty($m->author->nothing), empty($m->missing->name), empty($m->null->name)];
});
t('coalesce', function ($n) {
    $m = new Model;
    return [$m->author->name ?? 'd', $m->author->nope ?? 'd', $m->missing->name ?? 'd', $m->null->name ?? 'd', $m->nothing->name ?? 'd'];
});
t('nullsafe', function ($n) {
    $m = new Model;
    $none = null;
    return [$m?->author->name, $m->author?->email, $m->null?->name, $none?->author->name, $m->self?->author?->name, $m?->null?->name];
});
t('nullsafe-warning', function ($n) { $m = new Model; return $m?->null->name; });
t('write-through', function ($n) {
    $m = new Model;
    $m->declared->name = 'Bob';
    $m->declared->name .= '!';
    $m->author->name = 'lost';
    return [$m->declared->name, $m->author->name];
});
t('unset-through', function ($n) { $m = new Model; unset($m->declared->name); return isset($m->declared->name); });
t('reference-through', function ($n) { $m = new Model; $r = &$m->declared->name; $r = 'ref'; return $m->declared->name; });
t('reference-through-magic', function ($n) { $m = new Model; $r = &$m->author->name; $r = 'ref'; return $r; });
t('multiline', function ($n) {
    $m = new Model;
    return $m
        ->author
        ->name;
});
t('this-chain', function ($n) {
    $o = new class {
        public $inner;
        public function __construct() { $this->inner = new Model; }
        public function read() { return $this->inner->author->name; }
    };
    for ($i = 0; $i < $n; $i++) { $r = $o->read(); }
    return $r;
});
t('class-change', function ($n) {
    $m = new Model;
    $p = new Plain;
    $p->b = new Plain;
    $out = [];
    foreach ([$m, $p, $m, $p] as $o) { $out[] = $o->b?->c ?? $o->author->name; }
    return $out;
});
class Registry { public static $model; public static $plain; }
Registry::$model = new Model;
t('undefined-base', function ($n) { return $undefined->a->b; });
t('undefined-base-quiet', function ($n) { return [isset($undefined->a->b), $undefined->a->b ?? 'd', empty($undefined->a->b)]; });
t('static-base', function ($n) { return [Registry::$model->author->name, Registry::$model->declared->email, isset(Registry::$model->author->name), Registry::$plain->a->b ?? 'd']; });
t('new-base', function ($n) { return (new Model)->author->email; });
t('new-base-destructor', function ($n) { echo "start\n"; $v = (new Model)->temp->n; echo "end\n"; return $v; });
t('dynamic-names', function ($n) { $m = new Model; $a = 'author'; $e = 'email'; return [$m->$a->name, $m->author->$e, $m->{'self'}->author->name]; });
t('array-middle', function ($n) { $p = new Plain; $p->b = ['c' => 1]; return [isset($p->b->c), $p->b->c ?? 'd', empty($p->b->c)]; });
t('isset-destructor', function ($n) { $m = new Model; echo "before\n"; $r = isset($m->temp->n); echo "after\n"; return $r; });
t('coalesce-destructor', function ($n) { $m = new Model; echo "before\n"; $r = $m->temp->n ?? 'd'; echo "after\n"; return $r; });
t('index-key-order', function ($n) {
    $m = new Model;
    $i = 0;
    $p = new Plain;
    $p->b = new Plain;
    $p->b->c = ['x', 'y', 'z'];
    $r = [$p->b->c[$i++], $p->b->c[$i++], isset($p->b->c[$i++]), $i];
    return $r;
});
