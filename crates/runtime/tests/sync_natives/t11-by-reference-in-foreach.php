<?php
// By-reference sends from a function that is inside `foreach`: the local
// becomes a reference in the loop while the `foreach` keeps walking what it
// walked. The sent variable is sometimes the array being walked, by value
// and by reference; a frame with variables made by name keeps the general
// send.

namespace App {
    function show($label, $value) { echo $label, ': ', json_encode($value), "\n"; }

    function grab(&$into, $value) { $into[] = $value; }

    function matches(array $lines): array
    {
        $found = [];
        foreach ($lines as $i => $line) {
            if (preg_match('/(\d+)/', $line, $m)) {
                $found[$i] = $m[1];
            }
            $count = 0;
            str_replace('a', 'b', $line, $count);
            $found["c$i"] = $count;
        }
        return $found;
    }

    function subjectByValue(): array
    {
        $list = [3, 1, 2];
        $seen = [];
        foreach ($list as $v) {
            $seen[] = $v;
            sort($list);
            grab($list, $v * 10);
        }
        return [$seen, $list];
    }

    function subjectByReference(): array
    {
        $list = [3, 1, 2];
        $seen = [];
        foreach ($list as &$v) {
            $seen[] = $v;
            if (count($seen) === 1) {
                array_push($list, 9);
            }
            $v *= 2;
        }
        unset($v);
        return [$seen, $list];
    }

    function nested(array $rows): array
    {
        $out = [];
        foreach ($rows as $row) {
            foreach ($row as $cell) {
                preg_match_all('/[a-z]/', $cell, $letters);
                grab($out, implode('', $letters[0]));
            }
        }
        return $out;
    }

    function byName(array $names): array
    {
        $out = [];
        foreach ($names as $name) {
            $$name = 'x1y2';
            preg_match('/\d/', $$name, $hit);
            $out[] = [$name, $hit];
        }
        return $out;
    }

    function extracted(array $rows): array
    {
        $out = [];
        foreach ($rows as $row) {
            extract($row);
            preg_match('/\d+/', $text, $digits);
            $out[] = $digits;
        }
        return $out;
    }

    function popEach(array $stacks): array
    {
        $out = [];
        foreach ($stacks as $stack) {
            while ($stack) {
                $out[] = array_pop($stack);
            }
        }
        return $out;
    }

    foreach ([1, 30] as $rounds) {
        for ($i = 0; $i < $rounds; $i++) {
            $r = [
                matches(['a1', 'b22', 'aaa', '']),
                subjectByValue(),
                subjectByReference(),
                nested([['ab1', 'c'], ['dd']]),
                byName(['p', 'q']),
                extracted([['text' => 'n12'], ['text' => 'm345']]),
                popEach([[1, 2], [3]]),
            ];
        }
        show("rounds $rounds", $r);
    }
}
