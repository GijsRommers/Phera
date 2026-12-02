<?php
// `array_key_exists($key, $this->attributes)` as Eloquent writes it, in a
// namespace and not: present keys, keys holding null, missing keys, integer
// and numeric-string keys, a dynamic property, a property that `__get`
// answers, an uninitialized typed property, a non-array property, and a
// property holding a reference.

namespace Illuminate\Model {
    #[\AllowDynamicProperties]
    class Model
    {
        protected array $attributes = ['id' => 1, 'name' => 'Ann', 'nothing' => null, 7 => 'seven'];
        public $plain = ['x' => 1];
        public array $typed;
        public $notArray = 'text';
        public $refHolder;

        public function __construct()
        {
            $this->dynamic = ['d' => true];
            $list = ['r' => 1];
            $this->refHolder = &$list;
        }

        public function __get($key)
        {
            echo "__get($key)\n";
            return ['m' => 1];
        }

        public function has($key): bool { return array_key_exists($key, $this->attributes); }
        public function hasGlobal($key): bool { return \array_key_exists($key, $this->attributes); }
        public function hasPlain($key): bool { return array_key_exists($key, $this->plain); }
        public function hasDynamic($key): bool { return array_key_exists($key, $this->dynamic); }
        public function hasMagic($key): bool { return array_key_exists($key, $this->magic); }
        public function hasTyped($key): bool { return array_key_exists($key, $this->typed); }
        public function hasNotArray($key): bool { return array_key_exists($key, $this->notArray); }
        public function hasReference($key): bool { return array_key_exists($key, $this->refHolder); }
        public function hasElement($key): bool { $rows = ['row' => $this->plain]; return array_key_exists($key, $rows['row']); }
    }

    function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

    function run(int $rounds): void
    {
        $m = new Model;
        foreach (['id', 'name', 'nothing', 'missing', 7, '7', 'x', 'd', 'm', 'r', true, null, 1.0] as $key) {
            for ($i = 0; $i < $rounds; $i++) {
                $result = [
                    @$m->has($key), @$m->hasGlobal($key), @$m->hasPlain($key),
                    @$m->hasDynamic($key), @$m->hasReference($key), @$m->hasElement($key),
                ];
            }
            show(var_export($key, true), $result);
        }
        show('magic', $m->hasMagic('m'));
        foreach (['hasTyped', 'hasNotArray'] as $method) {
            try {
                show($method, $m->$method('x'));
            } catch (\Throwable $e) {
                show($method, get_class($e) . ': ' . $e->getMessage());
            }
        }
    }

    run(1);
    run(40);
}
