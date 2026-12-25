--TEST--
A built-in called directly releases its arguments before the value it replaces
--FILE--
<?php
// $x = builtin(...): the arguments go before the value $x had.
class Token
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~$this->name "; }
}
function tokens() { return [new Token('argument')]; }
function search() { $x = new Token('old'); $x = array_search('n', [new Token('argument'), 'n'], true); echo "after $x\n"; }
function made() { $x = new Token('old'); $x = array_search('n', tokens(), true); var_dump($x); }
function counted() { $x = new Token('old'); $x = count(tokens()); echo "after $x\n"; }
function mapped() { $x = new Token('old'); $x = array_map(fn($t) => 1, tokens()); echo 'after ', count($x), "\n"; }
function reduced() { $x = new Token('old'); $x = array_reduce(tokens(), fn($c, $t) => 2); echo "after $x\n"; }
function same() { $x = [new Token('old')]; $x = array_slice($x, 0, 0); echo 'after ', count($x), "\n"; }
function kept() { $x = new Token('old'); try { $x = array_search('n', new Token('argument')); } catch (TypeError $e) { unset($e); echo $x->name, "\n"; } echo "end "; }
function warned() { $x = new Token('old'); $x = array_sum([new Token('argument'), 1]); echo "after $x\n"; }
set_error_handler(function ($n, $m) { echo "[$m] "; return true; });
for ($i = 0; $i < 3; $i++) { search(); made(); counted(); mapped(); reduced(); same(); kept(); echo "\n"; warned(); }
--EXPECT--
~argument ~old after 1
~argument ~old bool(false)
~argument ~old after 1
~argument ~old after 1
~argument ~old after 2
~old after 0
~argument old
end ~old 
[array_sum(): Addition is not supported on type Token] ~argument ~old after 1
~argument ~old after 1
~argument ~old bool(false)
~argument ~old after 1
~argument ~old after 1
~argument ~old after 2
~old after 0
~argument old
end ~old 
[array_sum(): Addition is not supported on type Token] ~argument ~old after 1
~argument ~old after 1
~argument ~old bool(false)
~argument ~old after 1
~argument ~old after 1
~argument ~old after 2
~old after 0
~argument old
end ~old 
[array_sum(): Addition is not supported on type Token] ~argument ~old after 1
