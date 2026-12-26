<?php
// Which methods are listed depends on the class of the calling code only.
trait Shared { private function sharedPrivate() {} protected function sharedProtected() {} }
class Model {
    use Shared;
    public function a() {} protected function b() {} private function c() {} private static function d() {}
    static function ofStatic() { return get_class_methods(static::class); }
    static function ofSelf() { return get_class_methods(self::class); }
    static function of($class) { return get_class_methods($class); }
    function closure() { return fn($class) => get_class_methods($class); }
    function generator($class) { yield get_class_methods($class); }
    static function callback($class) { return array_map('get_class_methods', [$class])[0]; }
    static function called($class) { return call_user_func('get_class_methods', $class); }
    static function firstClass($class) { return (get_class_methods(...))($class); }
}
class Post extends Model {
    use Shared;
    protected function b() {} private function c() {} protected function e() {} private function f() {}
    static function mine($class) { return get_class_methods($class); }
}
class Page extends Model { protected function b() {} protected function g() {} static function mine($class) { return get_class_methods($class); } }
class Stranger { protected function b() {} private function c() {} static function mine($class) { return get_class_methods($class); } }
class Special extends Post { public function b() {} }
$show = fn(string $what, array $names) => print("$what: " . implode(' ', $names) . "\n");
foreach (['Model', 'Post', 'Page', 'Special', 'Stranger'] as $class) {
    $show("global $class", get_class_methods($class));
    $show("Model $class", Model::of($class));
    $show("Post $class", Post::mine($class));
    $show("Page $class", Page::mine($class));
    $show("Stranger $class", Stranger::mine($class));
    $show("closure $class", (new Post)->closure()($class));
    $show("rebound $class", Closure::bind(fn() => get_class_methods($class), null, Page::class)());
    $show("generator $class", (new Post)->generator($class)->current());
    $show("callback $class", Model::callback($class));
    $show("called $class", Model::called($class));
    $show("first class $class", Model::firstClass($class));
    if (is_callable([$class, 'ofStatic'])) {
        $show("static $class", $class::ofStatic());
        $show("self $class", $class::ofSelf());
    }
}
$show('object', get_class_methods(new Post));
$show('spelling', get_class_methods('\\pOST'));
// The names are the reader's own.
$names = get_class_methods('Post'); $names[0] .= '!'; $names[] = 'more'; sort($names);
$show('changed', $names);
$show('again', get_class_methods('Post'));
echo json_encode(array_flip(get_class_methods('Page'))), "\n";
foreach (['Missing', 1, null] as $wrong) {
    try { get_class_methods($wrong); } catch (TypeError $error) { echo $error->getMessage(), "\n"; }
}
