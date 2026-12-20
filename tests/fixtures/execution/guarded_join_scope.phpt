--TEST--
Computed native arguments respect late static binding and repeated constant deprecations
--FILE--
<?php
namespace ConstantScope;

class Base {
    const KEY = 'base';
    #[\Deprecated]
    const OLD = 'base';

    public static function check($text) {
        $matches = [];
        try {
            for ($i = 0; $i < 2; ++$i) {
                if (preg_match('/^'.static::KEY.'$/', $text, $matches)) {
                    echo 'static ', (string)$matches[0], "\n";
                }
                if (preg_match('/^'.self::KEY.'$/', $text, $matches)) {
                    echo 'self ', (string)$matches[0], "\n";
                }
                if (preg_match('/^'.Base::OLD.'$/', $text, $matches)) {
                    echo 'old ', (string)$matches[0], "\n";
                }
            }
        } finally {
            echo "done\n";
        }
    }
}

class Child extends Base {
    const KEY = 'child';
}

set_error_handler(function ($level, $error) {
    echo "$level $error\n";
    return true;
});
Child::check('child');
Child::check('base');
restore_error_handler();
--EXPECT--
static child
16384 Constant ConstantScope\Base::OLD is deprecated
static child
16384 Constant ConstantScope\Base::OLD is deprecated
done
self base
16384 Constant ConstantScope\Base::OLD is deprecated
old base
self base
16384 Constant ConstantScope\Base::OLD is deprecated
old base
done
