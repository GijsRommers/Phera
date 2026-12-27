--TEST--
A hot line that runs in the scope of several classes with a private property of one name
--FILE--
<?php
// One hot line that runs in the scope of several classes, from an included
// file and from a rebound closure: each scope has its own private property.
const ROUNDS = 3000;

$notices = [];
set_error_handler(function (int $level, string $message) use (&$notices): bool {
    $notices[$message] = ($notices[$message] ?? 0) + 1;
    return true;
});

class P {
    private array $v = ['k' => 'P', 'n' => ['m' => 1]];
    public static function go(object $o, string $file): string { return include $file; }
    public static function seen(object $o): string { return json_encode($o->v); }
}
class Q extends P {
    private array $v = ['k' => 'Q', 'n' => ['m' => 2]];
    public static function go(object $o, string $file): string { return include $file; }
    public static function seen(object $o): string { return json_encode($o->v); }
}
class S {
    public static function go(object $o, string $file): string { return include $file; }
}
class M extends P {
    public function __get(string $name): array { return ['k' => "magic $name", 'n' => ['m' => 3]]; }
    public static function go(object $o, string $file): string { return include $file; }
}

$bodies = [
    'read' => '$t = ""; for ($i = 0; $i < ROUNDS; $i++) { $t = $o->v["k"] . $o->v["n"]["m"]; } return $t;',
    'quiet' => '$t = ""; for ($i = 0; $i < ROUNDS; $i++) { $t = ($o->v["k"] ?? "none") . (isset($o->v["n"]["m"]) ? "set" : "unset"); } return $t;',
    'write' => 'for ($i = 0; $i < ROUNDS; $i++) { $o->v["w"] = $i; $o->v["n"]["x"] = "$i"; } return "written";',
    'below' => '$rows = ["a" => ["o" => $o]]; $t = ""; for ($i = 0; $i < ROUNDS; $i++) { $t = $rows["a"]["o"]->v["k"] ?? "none"; } return $t;',
];
$scopes = ['P', 'Q', 'S', 'M', null, 'Q', 'P'];
foreach ($bodies as $name => $body) {
    $file = tempnam(sys_get_temp_dir(), 'inc');
    file_put_contents($file, "<?php $body");
    $bound = eval("return static function (object \$o): string { $body };");
    foreach (['Q', 'M', 'P'] as $made) {
        foreach ($scopes as $scope) {
            foreach (['include', 'closure'] as $way) {
                $o = new $made;
                echo "$name $made in ", $scope ?? 'no class', " by $way: ";
                try {
                    if ($way === 'closure') {
                        echo $scope ? Closure::bind($bound, null, $scope)($o) : $bound($o);
                    } else {
                        echo $scope ? $scope::go($o, $file) : include $file;
                    }
                } catch (Error $e) {
                    echo $e->getMessage();
                }
                echo ' ', P::seen($o), $made === 'Q' ? Q::seen($o) : '', "\n";
            }
        }
    }
    unlink($file);
}
echo json_encode($notices), "\n";
--EXPECT--
read Q in P by include: P1 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in P by closure: P1 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in Q by include: Q2 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in Q by closure: Q2 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in S by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in S by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in M by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in M by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in no class by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in no class by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in Q by include: Q2 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in Q by closure: Q2 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in P by include: P1 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read Q in P by closure: P1 {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
read M in P by include: P1 {"k":"P","n":{"m":1}}
read M in P by closure: P1 {"k":"P","n":{"m":1}}
read M in Q by include: magic v3 {"k":"P","n":{"m":1}}
read M in Q by closure: magic v3 {"k":"P","n":{"m":1}}
read M in S by include: magic v3 {"k":"P","n":{"m":1}}
read M in S by closure: magic v3 {"k":"P","n":{"m":1}}
read M in M by include: magic v3 {"k":"P","n":{"m":1}}
read M in M by closure: magic v3 {"k":"P","n":{"m":1}}
read M in no class by include: magic v3 {"k":"P","n":{"m":1}}
read M in no class by closure: magic v3 {"k":"P","n":{"m":1}}
read M in Q by include: magic v3 {"k":"P","n":{"m":1}}
read M in Q by closure: magic v3 {"k":"P","n":{"m":1}}
read M in P by include: P1 {"k":"P","n":{"m":1}}
read M in P by closure: P1 {"k":"P","n":{"m":1}}
read P in P by include: P1 {"k":"P","n":{"m":1}}
read P in P by closure: P1 {"k":"P","n":{"m":1}}
read P in Q by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in Q by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in S by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in S by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in M by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in M by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in no class by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in no class by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in Q by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in Q by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
read P in P by include: P1 {"k":"P","n":{"m":1}}
read P in P by closure: P1 {"k":"P","n":{"m":1}}
quiet Q in P by include: Pset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in P by closure: Pset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in Q by include: Qset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in Q by closure: Qset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in S by include: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in S by closure: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in M by include: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in M by closure: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in no class by include: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in no class by closure: noneunset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in Q by include: Qset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in Q by closure: Qset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in P by include: Pset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet Q in P by closure: Pset {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
quiet M in P by include: Pset {"k":"P","n":{"m":1}}
quiet M in P by closure: Pset {"k":"P","n":{"m":1}}
quiet M in Q by include: magic vset {"k":"P","n":{"m":1}}
quiet M in Q by closure: magic vset {"k":"P","n":{"m":1}}
quiet M in S by include: magic vset {"k":"P","n":{"m":1}}
quiet M in S by closure: magic vset {"k":"P","n":{"m":1}}
quiet M in M by include: magic vset {"k":"P","n":{"m":1}}
quiet M in M by closure: magic vset {"k":"P","n":{"m":1}}
quiet M in no class by include: magic vset {"k":"P","n":{"m":1}}
quiet M in no class by closure: magic vset {"k":"P","n":{"m":1}}
quiet M in Q by include: magic vset {"k":"P","n":{"m":1}}
quiet M in Q by closure: magic vset {"k":"P","n":{"m":1}}
quiet M in P by include: Pset {"k":"P","n":{"m":1}}
quiet M in P by closure: Pset {"k":"P","n":{"m":1}}
quiet P in P by include: Pset {"k":"P","n":{"m":1}}
quiet P in P by closure: Pset {"k":"P","n":{"m":1}}
quiet P in Q by include: noneunset {"k":"P","n":{"m":1}}
quiet P in Q by closure: noneunset {"k":"P","n":{"m":1}}
quiet P in S by include: noneunset {"k":"P","n":{"m":1}}
quiet P in S by closure: noneunset {"k":"P","n":{"m":1}}
quiet P in M by include: noneunset {"k":"P","n":{"m":1}}
quiet P in M by closure: noneunset {"k":"P","n":{"m":1}}
quiet P in no class by include: noneunset {"k":"P","n":{"m":1}}
quiet P in no class by closure: noneunset {"k":"P","n":{"m":1}}
quiet P in Q by include: noneunset {"k":"P","n":{"m":1}}
quiet P in Q by closure: noneunset {"k":"P","n":{"m":1}}
quiet P in P by include: Pset {"k":"P","n":{"m":1}}
quiet P in P by closure: Pset {"k":"P","n":{"m":1}}
write Q in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}{"k":"Q","n":{"m":2}}
write Q in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}{"k":"Q","n":{"m":2}}
write Q in Q by include: written {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2,"x":"2999"},"w":2999}
write Q in Q by closure: written {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2,"x":"2999"},"w":2999}
write Q in S by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in S by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in M by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in M by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in no class by include: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in no class by closure: Cannot access private property Q::$v {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
write Q in Q by include: written {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2,"x":"2999"},"w":2999}
write Q in Q by closure: written {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2,"x":"2999"},"w":2999}
write Q in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}{"k":"Q","n":{"m":2}}
write Q in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}{"k":"Q","n":{"m":2}}
write M in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write M in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write M in Q by include: written {"k":"P","n":{"m":1}}
write M in Q by closure: written {"k":"P","n":{"m":1}}
write M in S by include: written {"k":"P","n":{"m":1}}
write M in S by closure: written {"k":"P","n":{"m":1}}
write M in M by include: written {"k":"P","n":{"m":1}}
write M in M by closure: written {"k":"P","n":{"m":1}}
write M in no class by include: written {"k":"P","n":{"m":1}}
write M in no class by closure: written {"k":"P","n":{"m":1}}
write M in Q by include: written {"k":"P","n":{"m":1}}
write M in Q by closure: written {"k":"P","n":{"m":1}}
write M in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write M in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write P in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write P in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write P in Q by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in Q by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in S by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in S by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in M by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in M by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in no class by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in no class by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in Q by include: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in Q by closure: Cannot access private property P::$v {"k":"P","n":{"m":1}}
write P in P by include: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
write P in P by closure: written {"k":"P","n":{"m":1,"x":"2999"},"w":2999}
below Q in P by include: P {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in P by closure: P {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in Q by include: Q {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in Q by closure: Q {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in S by include: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in S by closure: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in M by include: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in M by closure: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in no class by include: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in no class by closure: none {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in Q by include: Q {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in Q by closure: Q {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in P by include: P {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below Q in P by closure: P {"k":"P","n":{"m":1}}{"k":"Q","n":{"m":2}}
below M in P by include: P {"k":"P","n":{"m":1}}
below M in P by closure: P {"k":"P","n":{"m":1}}
below M in Q by include: magic v {"k":"P","n":{"m":1}}
below M in Q by closure: magic v {"k":"P","n":{"m":1}}
below M in S by include: magic v {"k":"P","n":{"m":1}}
below M in S by closure: magic v {"k":"P","n":{"m":1}}
below M in M by include: magic v {"k":"P","n":{"m":1}}
below M in M by closure: magic v {"k":"P","n":{"m":1}}
below M in no class by include: magic v {"k":"P","n":{"m":1}}
below M in no class by closure: magic v {"k":"P","n":{"m":1}}
below M in Q by include: magic v {"k":"P","n":{"m":1}}
below M in Q by closure: magic v {"k":"P","n":{"m":1}}
below M in P by include: P {"k":"P","n":{"m":1}}
below M in P by closure: P {"k":"P","n":{"m":1}}
below P in P by include: P {"k":"P","n":{"m":1}}
below P in P by closure: P {"k":"P","n":{"m":1}}
below P in Q by include: none {"k":"P","n":{"m":1}}
below P in Q by closure: none {"k":"P","n":{"m":1}}
below P in S by include: none {"k":"P","n":{"m":1}}
below P in S by closure: none {"k":"P","n":{"m":1}}
below P in M by include: none {"k":"P","n":{"m":1}}
below P in M by closure: none {"k":"P","n":{"m":1}}
below P in no class by include: none {"k":"P","n":{"m":1}}
below P in no class by closure: none {"k":"P","n":{"m":1}}
below P in Q by include: none {"k":"P","n":{"m":1}}
below P in Q by closure: none {"k":"P","n":{"m":1}}
below P in P by include: P {"k":"P","n":{"m":1}}
below P in P by closure: P {"k":"P","n":{"m":1}}
{"Indirect modification of overloaded property M::$v has no effect":60000}
