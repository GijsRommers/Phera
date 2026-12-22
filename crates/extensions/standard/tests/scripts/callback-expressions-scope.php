<?php
set_error_handler(function ($severity, $message) {
    echo 'diagnostic ', $severity, ' ', $message, "\n";
    return true;
});
class VisibilityBase {
    public static function twice($x) { return static::class . ':' . (2 * $x); }
    private static function hidden($x) { return 'hidden:' . $x; }
    protected function protectedItem($x) { return 'protected:' . $x; }
    public function inside() {
        foreach ([['SELF', 'twice'], ['Static', 'twice'], 'SELF::Twice', 'Static::TWICE',
                  [self::class, 'hidden'],
                  [$this, 'protectedItem']] as $cb) {
            var_dump(is_callable($cb));
            try {
                var_dump(array_map($cb, [2, 3]));
            } catch (Throwable $e) {
                echo $e::class, ' ', $e->getMessage(), "\n";
            }
        }
    }
}
class VisibilityLeaf extends VisibilityBase {}
class MagicCallback {
    public function __call($method, $args) { return 'object:' . $method . $args[0]; }
    public static function __callStatic($method, $args) { return 'static:' . $method . $args[0]; }
}
abstract class CallbackAbstract { abstract public static function work($x); }
trait CallbackTrait { public static function work($x) { return $x + 1; } }
class UsesCallbackTrait { use CallbackTrait; }
class_alias(VisibilityLeaf::class, 'CallbackAlias');
spl_autoload_register(function ($name) {
    echo 'load ', $name, "\n";
    if ($name === 'ColdMap') {
        class ColdMap { public static function work($x) { return $x * 4; } }
    }
    if ($name === 'AutoCallback') {
        class AutoCallback { public static function work($x) { return $x + 4; } }
    }
});
$o = new VisibilityLeaf;
$o->inside();
foreach ([['vISibILityLeAf', 'TWICE'], ['\\VisibilityLeaf', 'TwIcE'],
          ['CALLBACKALIAS', 'Twice'], [$o, 'TWICE'], [VisibilityBase::class, 'hidden'],
          [new VisibilityBase, 'protectedItem'], [new MagicCallback, 'missing'], [MagicCallback::class, 'MISSING'],
          [CallbackAbstract::class, 'work'],
          [UsesCallbackTrait::class, 'work'], ['\\AutoCallback', 'WORK'], ['UnknownCb', 'work']] as $cb) {
    var_dump(is_callable($cb));
    try {
        var_dump(array_map($cb, [1, 2]));
    } catch (Throwable $e) {
        echo $e::class;
        if ($cb[0] !== CallbackAbstract::class) echo ' ', $e->getMessage();
        echo "\n";
    }
}
var_dump(array_map(['\\ColdMap', 'WORK'], [10, 11]), is_callable(['coldmap', 'work']));
restore_error_handler();
