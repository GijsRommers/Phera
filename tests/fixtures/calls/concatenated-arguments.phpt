--TEST--
Arguments that are built from several texts
--FILE--
<?php
// Texts built from several parts right where a call takes them.
class Rule { const NAME = 'rule'; public $own = 'own'; }
class Text { function __construct(public $text) {} function __toString(): string { echo "<$this->text>"; if ($this->text === 'bad') throw new Exception('bad text'); return $this->text; } function __destruct() { echo "~$this->text "; } }
function two($a, $b = '-') { return "$a|$b"; }
function change($a) { $a .= '!'; return $a; }
function plain($x, $n) { return two('a' . $x . 'b' . $n . 'c', $x . $x . '/'); }
function nested($x) { return two('(' . two('[' . $x . ']', $x . '1' . '2') . ')' . $x, '{' . change('<' . $x . '>') . '}'); }
function branches($x) { return two('a' . ($x ? 'yes' : 'no') . 'b' . ($x ?: 'none') . 'c' . ($x ?? 'null'), 'm' . match (true) { $x > 1 => 'many', default => 'few' } . '.'); }
function same($x) { $y = $x . '-' . $x; $z = change($y . $y . $y); return $y . ' ' . $z . ' ' . two($y . $x . $y, $y); }
function objects($name) { return two('a' . new Text($name) . 'b' . new Text("$name-2") . 'c', new Text('first') . new Text('second') . 'd'); }
function tried($x) { $n = 0; try { for ($i = 0; $i < 3; $i++) { if (preg_match('/^' . Rule::NAME . '-(' . $x . ')$/', 'rule-' . $x . '', $found)) $n += strlen(two('n' . $found[1] . $i . 'm')); } } finally { $n++; } return $n; }
function caught($x) { try { return two('a' . $x . 'b' . new Text('bad') . 'c' . print('not here'), $x); } catch (Exception $e) { return $e->getMessage() . '/' . $x; } finally { echo two('f' . $x . 'g' . $x), ' '; } }
function undefined() { return two('a' . $none . 'b' . $none . 'c'); }
function numbers($f) { return two('a' . 1.5 . 'b' . $f . 'c' . true . null . 'd' . -7, 1 . 2 . 3); }
function arrays($a) { return two('a' . $a['k'] . 'b' . $a[1][0] . 'c', "{$a['k']}{$a[1][0]}" . (new Rule)->own . Rule::NAME . 'z'); }
function gives() { echo two('k' . (yield 'one') . 'l' . (yield 'two') . 'm'), "\n"; }
for ($i = 0; $i < 3; $i++) {
    $long = str_repeat('long', $i * 20);
    echo plain($long, $i), "\n", nested("n$i"), "\n", branches($i), "\n", same("s$i"), "\n", objects("o$i"), "\n", tried("t$i"), "\n", caught("c$i"), "\n", undefined(), "\n", numbers($i / 4), "\n", arrays(['k' => $long, 1 => [$i]]), "\n";
    $g = gives(); $g->current(); $g->send('x'); $g->send($long);
}
--EXPECTF--
ab0c|/
([n0]|n012)n0|{<n0>!}
anobnonec0|mfew.
s0-s0 s0-s0s0-s0s0-s0! s0-s0s0s0-s0|s0-s0
<o0>~o0 <o0-2>~o0-2 <first><second>~first ~second ao0bo0-2c|firstsecondd
22
<bad>~bad fc0gc0|- bad text/c0

Warning: Undefined variable $none in %s on line 14

Warning: Undefined variable $none in %s on line 14
abc|-
a1.5b0c1d-7|123
ab0c|0ownrulez
kxlm|-
alonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongb1c|longlonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglong/
([n1]|n112)n1|{<n1>!}
ayesb1c1|mfew.
s1-s1 s1-s1s1-s1s1-s1! s1-s1s1s1-s1|s1-s1
<o1>~o1 <o1-2>~o1-2 <first><second>~first ~second ao1bo1-2c|firstsecondd
22
<bad>~bad fc1gc1|- bad text/c1

Warning: Undefined variable $none in %s on line 14

Warning: Undefined variable $none in %s on line 14
abc|-
a1.5b0.25c1d-7|123
alonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongb1c|longlonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglong1ownrulez
kxllonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongm|-
alonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongb2c|longlonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglong/
([n2]|n212)n2|{<n2>!}
ayesb2c2|mmany.
s2-s2 s2-s2s2-s2s2-s2! s2-s2s2s2-s2|s2-s2
<o2>~o2 <o2-2>~o2-2 <first><second>~first ~second ao2bo2-2c|firstsecondd
22
<bad>~bad fc2gc2|- bad text/c2

Warning: Undefined variable $none in %s on line 14

Warning: Undefined variable $none in %s on line 14
abc|-
a1.5b0.5c1d-7|123
alonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongb2c|longlonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglong2ownrulez
kxllonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglonglongm|-
