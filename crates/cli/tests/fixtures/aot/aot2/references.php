<?php
// Variables that are PHP references: parameters by reference, aliases, and
// destructors that run when what they held is replaced.

final class Loud {
    public function __construct(public string $name) {}
    public function __destruct() { echo '~', $this->name, ' '; }
}

class Cursor {
    public int $moves = 0;
    public function step(string $text, int &$at): string {
        $from = $at;
        $at += strlen($text);
        $this->moves++;
        return $from . '-' . $at;
    }
    public static function back(int &$at, int $by = 1): int { return $at -= $by; }
}

final class Jumps extends Cursor {
    public function step(string $text, int &$at): string { $at *= 2; return parent::step($text, $at); }
}

function advance(int &$at, int $limit): bool {
    if ($at >= $limit) { return false; }
    $at++;
    return true;
}
function collect(array &$list, string $item): int {
    $list[] = $item;
    $list['last'] = ['is' => $item];
    unset($list['first']);
    return count($list);
}
function append(string &$text, string $more): void {
    $text .= $more;
    $text = $text . '.';
}
function replace(?Loud &$loud, string $name): void {
    echo 'in ';
    $loud = $name === '' ? null : new Loud($name);
    echo 'out ';
}
function walk(int $limit): int {
    $at = 0;
    $steps = 0;
    while (advance($at, $limit)) { $steps += $at; }
    return $steps * 100 + $at;
}
function lists(): string {
    $list = ['first' => 'f'];
    $copy = $list;
    $counts = collect($list, 'a') . collect($list, 'b');
    $text = 'start';
    foreach ($list as $item) { if (is_string($item)) { append($text, $item); } }
    return $text . $counts . count($copy) . $list['last']['is'];
}
function louds(): string {
    $one = new Loud('one');
    replace($one, 'two');
    $kept = $one;
    replace($one, 'three');
    echo $kept->name, ' ';
    $kept = null;
    replace($one, '');
    return $one === null ? 'gone' : 'there';
}
function aliases(int $n): int {
    $a = $n;
    $b = &$a;
    $b += 5;
    $c = $a;
    $a = $b * 2;
    $loud = new Loud('alias');
    $other = &$loud;
    $loud = null;
    unset($b);
    $b = 1;
    return $a * 100 + $c * 10 + $b + ($other === null ? 1000 : 0);
}
function cursors(Cursor $cursor, string $text): string {
    $at = 3;
    $out = $cursor->step($text, $at) . ',' . $cursor->step('zz', $at);
    return $out . ',' . Cursor::back($at) . ',' . Cursor::back($at, 4) . ',' . $at . ',' . $cursor->moves;
}
function deeper(int &$depth, int $limit): int {
    if ($depth === $limit) { throw new RuntimeException('at ' . $depth); }
    $depth++;
    $mine = new Loud('d' . $depth);
    return deeper($depth, $limit) + 1;
}
function caught(int $limit): string {
    $depth = 0;
    try {
        return 'no ' . deeper($depth, $limit);
    } catch (RuntimeException $e) {
        return $e->getMessage() . ' ' . $depth . ' ' . $e->getLine();
    }
}
function found(string $text, ?array &$matches): bool {
    return preg_match('/([a-z])([0-9])/', $text, $matches) === 1;
}
function finds(): string {
    $matches = ['old'];
    $out = found('--b7', $matches) ? $matches[2] . $matches[1] : 'none';
    return $out . (found('-', $matches) ? 'some' : count($matches));
}

echo walk(5), "\n";
echo lists(), "\n";
echo louds(), "\n";
echo aliases(3), "\n";
echo cursors(new Cursor(), 'abc'), ' ', cursors(new Jumps(), 'abcd'), "\n";
echo caught(2), "\n";
echo finds(), "\n";
