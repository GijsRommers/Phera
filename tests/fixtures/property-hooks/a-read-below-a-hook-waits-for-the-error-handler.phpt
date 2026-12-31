--TEST--
A read below a hooked property gives its value after the error handler ran
--FILE--
<?php
class Refused extends Exception {}
class Box {
    public string $text { get => 'hook'; }
    public array $list { get { return ['a' => ['b' => 1]]; } }
    public $any { get => 7; set { $this->any = $value; } }
    public int $count = 0 { get => $this->count; set(int $value) { echo "(set) "; $this->count = $value; } }
    function past() { return $this->text[9]; }
    function leading() { return $this->text['1x']; }
    function cast() { $byte = $this->text[true]; return $byte; }
    function argument() { return strlen($this->text['1x']); }
    function user() { return same($this->text['1x'], $this->text[2]); }
    function joined() { return '<' . $this->text['1x'] . '>' . $this->text['2x']; }
    function missing() { return $this->list['none']; }
    function nested() { return $this->list['none']['b']; }
    function scalar() { return $this->any['key']; }
    function coalesce() { return $this->text['1x'] ?? 'none'; }
    function update() { $this->any .= $this->text['1x']; return $this->any; }
    function add() { $this->count += (int) $this->text['1x'] + 5; return $this->count; }
    function branch() { if ($this->text['1x'] === 'o') return 'yes'; return 'no'; }
    function element() { $list = ['x' => $this->text['1x'], 'y' => 2]; return $list; }
}
function same($first, $second) { return $first . $second; }
$box = new Box;
$handlers = [
    'returns' => function ($level, $message) { echo "[$message] "; return true; },
    'reads the hook itself' => function ($level, $message) use ($box) { echo "[$message, ", $box->text, "] "; return true; },
    'throws' => function ($level, $message) { throw new Refused($message); },
    'leaves it to PHP' => function ($level, $message) { echo "[left] "; return false; },
];
foreach ($handlers as $name => $handler) {
    echo "== $name\n";
    set_error_handler($handler);
    foreach (get_class_methods($box) as $method) {
        try {
            $value = $box->$method();
        } catch (Refused $refused) {
            $value = 'thrown: ' . $refused->getMessage();
        }
        echo $method, ' ', json_encode($value), "\n";
    }
    restore_error_handler();
}
--EXPECTF--
== returns
[Uninitialized string offset 9] past ""
[Illegal string offset "1x"] leading "o"
[String offset cast occurred] cast "o"
[Illegal string offset "1x"] argument 1
[Illegal string offset "1x"] user "oo"
[Illegal string offset "1x"] [Illegal string offset "2x"] joined "<o>o"
[Undefined array key "none"] missing null
[Undefined array key "none"] [Trying to access array offset on null] nested null
[Trying to access array offset on int] scalar null
[Illegal string offset "1x"] coalesce "o"
[Illegal string offset "1x"] update 7
[Illegal string offset "1x"] (set) add 5
[Illegal string offset "1x"] branch "yes"
[Illegal string offset "1x"] element {"x":"o","y":2}
== reads the hook itself
[Uninitialized string offset 9, hook] past ""
[Illegal string offset "1x", hook] leading "o"
[String offset cast occurred, hook] cast "o"
[Illegal string offset "1x", hook] argument 1
[Illegal string offset "1x", hook] user "oo"
[Illegal string offset "1x", hook] [Illegal string offset "2x", hook] joined "<o>o"
[Undefined array key "none", hook] missing null
[Undefined array key "none", hook] [Trying to access array offset on null, hook] nested null
[Trying to access array offset on int, hook] scalar null
[Illegal string offset "1x", hook] coalesce "o"
[Illegal string offset "1x", hook] update 7
[Illegal string offset "1x", hook] (set) add 10
[Illegal string offset "1x", hook] branch "yes"
[Illegal string offset "1x", hook] element {"x":"o","y":2}
== throws
past "thrown: Uninitialized string offset 9"
leading "thrown: Illegal string offset \"1x\""
cast "thrown: String offset cast occurred"
argument "thrown: Illegal string offset \"1x\""
user "thrown: Illegal string offset \"1x\""
joined "thrown: Illegal string offset \"1x\""
missing "thrown: Undefined array key \"none\""
nested "thrown: Undefined array key \"none\""
scalar "thrown: Trying to access array offset on int"
coalesce "thrown: Illegal string offset \"1x\""
update "thrown: Illegal string offset \"1x\""
add "thrown: Illegal string offset \"1x\""
branch "thrown: Illegal string offset \"1x\""
element "thrown: Illegal string offset \"1x\""
== leaves it to PHP
[left] 
Warning: Uninitialized string offset 9 in %s on line 8
past ""
[left] 
Warning: Illegal string offset "1x" in %s on line 9
leading "o"
[left] 
Warning: String offset cast occurred in %s on line 10
cast "o"
[left] 
Warning: Illegal string offset "1x" in %s on line 11
argument 1
[left] 
Warning: Illegal string offset "1x" in %s on line 12
user "oo"
[left] 
Warning: Illegal string offset "1x" in %s on line 13
[left] 
Warning: Illegal string offset "2x" in %s on line 13
joined "<o>o"
[left] 
Warning: Undefined array key "none" in %s on line 14
missing null
[left] 
Warning: Undefined array key "none" in %s on line 15
[left] 
Warning: Trying to access array offset on null in %s on line 15
nested null
[left] 
Warning: Trying to access array offset on int in %s on line 16
scalar null
[left] 
Warning: Illegal string offset "1x" in %s on line 17
coalesce "o"
[left] 
Warning: Illegal string offset "1x" in %s on line 18
update 7
[left] 
Warning: Illegal string offset "1x" in %s on line 19
(set) add 15
[left] 
Warning: Illegal string offset "1x" in %s on line 20
branch "yes"
[left] 
Warning: Illegal string offset "1x" in %s on line 21
element {"x":"o","y":2}
