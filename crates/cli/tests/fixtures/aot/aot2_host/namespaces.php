<?php
// An unqualified call in a namespace keeps the function it found first: the
// global one, if the namespace had none of that name by then.
namespace App;

trait Titles
{
    public function title(string $s): string { return ucwords($s) . (is_null($s) ? 'n' : 's'); }
}
class Page { use Titles; }
class Post { use Titles; }
function title(string $s): string { return ucwords($s) . strlen($s) . (is_null($s) ? 'n' : 's'); }
function either(string $s, bool $first): string
{
    if ($first) {
        return ucwords($s) . (is_string($s) ? 's' : 'n');
    }
    return ucwords($s) . (is_string($s) ? 's' : 'n');
}
function install(): string
{
    eval('namespace App;
        function ucwords($s) { return "mine"; }
        function is_null($s) { return true; }
        function is_string($s) { return false; }
        function trim($s) { return "trimmed"; }');
    return 'x y';
}
function during(bool $install): string { return ucwords($install ? install() : 'a b') . trim(' z '); }
function later(string $s): string { return ucwords($s) . (is_null($s) ? 'n' : 's'); }
function reversed(string $s): string { return strrev($s) . (is_int($s) ? 'i' : 's'); }

for ($i = 0; $i < 3; $i++) {
    echo title('a b'), ' ', either('a b', true), ' ', (new Page())->title('a b'), ' ', reversed('ab'), "\n";
}
// Compiled along with the rest, so the build knows about these.
if ($i) {
    function strrev(string $s): string { return 'own'; }
    function is_int($s) { return true; }
}
function reversed_late(string $s): string { return strrev($s) . (is_int($s) ? 'i' : 's'); }
echo reversed('ab'), ' ', reversed_late('ab'), "\n";
echo during(false), ' ', during(true), ' ', during(false), "\n";
for ($i = 0; $i < 3; $i++) {
    echo title('a b'), ' ', either('a b', true), ' ', either('a b', false), ' ', later('a b'), "\n";
    echo (new Page())->title('a b'), ' ', (new Post())->title('a b'), "\n";
}
