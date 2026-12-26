<?php
// Every way to name a class with a string, with the name in every spelling.
namespace App\Models {
    interface Marker {}
    trait Dates {}
    enum Level: int { case Low = 1; }
    class Base { const TAG = 'base'; public static $made = 0; static function make() { return static::class; } }
    class Post extends Base implements Marker { use Dates; const TAG = 'post'; function __construct(public $title = 'none') {} }
    class Été {}
    class X {}
    class Seven77 {}
    class Eight888 {}
    class ANameThatIsLongerThanSixtyFourBytesSoThatItNeedsMoreThanASmallBufferToFold extends Base {}
    class_alias(Post::class, 'Short\Article');
    class_alias('ArrayObject', 'App\Models\Items');
}

namespace {
    spl_autoload_register(function ($name) { echo '  load(', bin2hex($name), ")\n"; });

    function show($value) {
        return match (true) {
            is_object($value) => $value::class,
            default => var_export($value, true),
        };
    }

    function attempt($what, $run) {
        try {
            $answer = show($run());
        } catch (Throwable $error) {
            $answer = $error::class . ': ' . bin2hex($error->getMessage());
        }
        echo '  ', $what, ' ', $answer, "\n";
    }

    $post = new App\Models\Post;
    $names = [];
    foreach ([
        'App\Models\Post', 'App\Models\Base', 'App\Models\Marker', 'App\Models\Dates', 'App\Models\Level',
        'App\Models\Été', 'App\Models\X', 'App\Models\Seven77', 'App\Models\Eight888',
        'App\Models\ANameThatIsLongerThanSixtyFourBytesSoThatItNeedsMoreThanASmallBufferToFold',
        'Short\Article', 'App\Models\Items', 'ArrayObject', 'stdClass', 'Closure', 'Countable',
        'App\Models\Missing', 'App\Models\Pos', 'App\Models\Postt', 'App[Models\Post', 'App\Models\{ost', '',
    ] as $name) {
        array_push($names, $name, strtolower($name), strtoupper($name), '\\' . $name);
    }
    array_push($names, '\\\\App\Models\Post', 'App\Models\Post ', "App\\Models\\Post\0", "App\\Models\\Post\xff", "\xff", '\\', 'App\Models\éTÉ');

    foreach ($names as $name) {
        echo bin2hex($name), ' ', preg_replace('/[^ -~]/', '?', $name), "\n";
        foreach (['class_exists', 'interface_exists', 'trait_exists', 'enum_exists'] as $exists) {
            attempt($exists, fn() => $exists($name, false));
        }
        attempt('instanceof', fn() => $post instanceof $name);
        attempt('if', function () use ($post, $name) { if ($post instanceof $name) { return 'yes'; } return 'no'; });
        attempt('is_a', fn() => is_a($post, $name));
        attempt('is_a string', fn() => is_a('App\Models\Post', $name, true));
        attempt('is_subclass_of', fn() => is_subclass_of($post, $name));
        // Phera hands a name that is not UTF-8 to an autoloader with replacement
        // characters, and PHP ends its messages at a zero byte.
        if (!preg_match('//u', $name) || str_contains($name, "\0")) continue;
        attempt('autoload', fn() => class_exists($name));
        attempt('is_a first', fn() => is_a($name, 'App\Models\Base', true));
        attempt('is_subclass_of first', fn() => is_subclass_of($name, 'app\models\base', false));
        attempt('get_parent_class', fn() => get_parent_class($name));
        attempt('method_exists', fn() => method_exists($name, 'MAKE'));
        attempt('property_exists', fn() => property_exists($name, 'made'));
        attempt('class_parents', fn() => @class_parents($name, false));
        attempt('new', fn() => new $name);
        attempt('static call', fn() => $name::make());
        attempt('constant', fn() => $name::TAG);
        attempt('constant()', fn() => constant("$name::TAG"));
        attempt('static property', fn() => $name::$made);
        attempt('callable', fn() => is_callable([$name, 'make']));
        attempt('callback', fn() => call_user_func([$name, 'make']));
        attempt('reflection', fn() => (new ReflectionClass($name))->getName());
        attempt('method', fn() => (new ReflectionMethod($name, 'make'))->class);
        attempt('bound', function () use ($name) {
            $bound = @Closure::bind(fn() => 1, null, $name);
            return $bound ? (new ReflectionFunction($bound))->getClosureScopeClass()?->name : 'refused';
        });
    }

    // A name that only becomes a class later, and one declared in between.
    $later = 'Made\LATER';
    foreach ([1, 2, 3] as $round) {
        attempt("later $round", fn() => class_exists($later, false));
        attempt("alias $round", fn() => class_exists('made\Other', false));
        if ($round === 1) eval('namespace Made; class Later {}');
        if ($round === 2) class_alias('made\later', 'Made\OTHER');
    }
    attempt('alias twice', fn() => @class_alias('Made\Later', 'MADE\Other'));
    set_error_handler(fn($level, $message) => print("  warning $message\n"));
    attempt('new of nothing', function () { return new $nothing; });
    restore_error_handler();
    attempt('new of a number', function () { $class = 7; return new $class; });
    attempt('new of an object', function () use ($post) { return new $post; });
    $anonymous = new class extends App\Models\Base {};
    attempt('new of an anonymous class', fn() => (new $anonymous) instanceof $anonymous);
    attempt('its name', function () use ($anonymous) { $name = $anonymous::class; return (new $name) instanceof $anonymous; });
}
