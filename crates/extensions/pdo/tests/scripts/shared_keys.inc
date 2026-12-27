<?php
// The rows of a result have their keys in common, until PHP code changes one of them.
$show = function (string $what, $rows) { echo $what, ': '; var_dump($rows); };
$names = array_map(fn ($i) => "c$i", range(1, 12));
$select = function (array $names, int $from) use ($q) {
    $columns = [];
    foreach ($names as $i => $name) $columns[] = $from + $i . " AS $q$name$q";
    return 'SELECT ' . implode(', ', $columns);
};
$rows = fn (array $names) => $select($names, 100) . ' UNION ALL ' . $select($names, 200) . ' UNION ALL ' . $select($names, 300) . ' ORDER BY 1';

foreach ([PDO::FETCH_ASSOC, PDO::FETCH_BOTH, PDO::FETCH_NUM, PDO::FETCH_NAMED] as $mode) {
    $all = $db->query($rows($names))->fetchAll($mode);
    $first = $mode === PDO::FETCH_NUM ? 0 : 'c1'; $last = $mode === PDO::FETCH_NUM ? 11 : 'c12';
    $all[0]['new'] = 'added'; $all[0][] = 'appended'; $all[0]['c5'] = 'changed'; $all[0][$last] .= '!';
    unset($all[1][$first]); $all[1][$first] = 'back at the end'; unset($all[1]['nothing']); array_pop($all[1]);
    $show("mode $mode", $all);
    foreach ($all as $row) var_dump(isset($row[$first], $row[$last]), isset($row['c13']), array_key_last($row), array_search(302, $row));
}

$all = $db->query($rows($names))->fetchAll(PDO::FETCH_ASSOC);
$copy = $all[0]; $copy['c3'] = 'copy'; $copy['c13'] = 13; $all[0]['c4'] = 'original';
var_dump($all[0] === $all[1], $copy['c4'], $all[0]['c3'], isset($all[0]['c13']), count($copy), count($all[0]));
foreach ($all[1] as $name => &$value) { if ($name === 'c2') unset($all[1]['c3']); if ($name === 'c6') $all[1]['late'] = 1; $value = "$name=$value"; }
unset($value); echo json_encode($all[1]), "\n";
array_shift($all[2]); array_unshift($all[2], 'zero'); echo json_encode($all[2]), "\n";
ksort($all[0]); echo json_encode($all[0]), "\n"; krsort($all[0]); echo json_encode($all[0]), $all[0]['c12'], "\n";
echo json_encode(array_splice($all[0], 2, 3)), json_encode($all[0]), $all[0]['c1'], "\n";
echo json_encode(array_merge($all[1], ['c7' => 'merged'], $all[2])), "\n", json_encode($all[1] + $copy), "\n";

$objects = $db->query($rows($names))->fetchAll(PDO::FETCH_OBJ);
$objects[0]->c3 = 'changed'; unset($objects[0]->c1); $objects[0]->added = true; $objects[0]->{'7'} = 'seven';
unset($objects[1]->c12); $objects[1]->c12 = 'at the end'; $clone = clone $objects[2]; unset($clone->c2);
$show('objects', $objects); var_dump($clone == $objects[2], isset($clone->c2), isset($objects[2]->c2), $objects[2]->c12);
foreach ((array) $objects[1] as $name => $value) echo "$name=$value ";
echo "\n"; foreach ($objects[2] as $name => &$value) $value = $name; unset($value); echo json_encode($objects), "\n";

// names that are numbers, or that come twice
foreach ([['1', '0', 'a'], ['0', '1', '2'], ['5', '6', '7'], ['a', 'A', 'a'], ['01', '1', ' 1'], ['-1', '-0', '9223372036854775807'], ['x', 'y', '3', '4', '5', '6', '7', '8', '9', '10']] as $odd) {
    foreach ([PDO::FETCH_ASSOC, PDO::FETCH_BOTH, PDO::FETCH_OBJ, PDO::FETCH_NAMED] as $mode) {
        $s = $db->query($rows($odd), $mode);
        $row = $s->fetch(); $next = $s->fetch();
        if (is_array($row)) try { $row[] = 'appended'; unset($next['a']); $next[] = 'appended'; } catch (Error $e) { echo $e->getMessage(), "\n"; }
        else { $row->a = 'set'; unset($next->{'1'}); }
        $show(implode(',', $odd) . " mode $mode", [$row, $next, $s->fetch()]);
    }
}

// the modes that take the first column off, and a loop
foreach ([PDO::FETCH_GROUP | PDO::FETCH_ASSOC, PDO::FETCH_UNIQUE | PDO::FETCH_ASSOC, PDO::FETCH_GROUP | PDO::FETCH_NUM, PDO::FETCH_UNIQUE | PDO::FETCH_BOTH, PDO::FETCH_GROUP | PDO::FETCH_OBJ] as $mode)
    $show("grouped $mode", $db->query($rows($names))->fetchAll($mode));
foreach ($db->query($rows($names), PDO::FETCH_ASSOC) as $i => $row) { $row["c$i"] = 'loop'; unset($row['c9']); $kept[] = $row; }
echo json_encode($kept), "\n";
$s = $db->query($rows($names)); $s->setFetchMode(PDO::FETCH_ASSOC); $a = $s->fetch(); $s->setFetchMode(PDO::FETCH_OBJ); $b = $s->fetch(); $c = $s->fetch(PDO::FETCH_BOTH);
$a['z'] = 1; $b->z = 2; $c['z'] = 3; echo json_encode([$a, $b, $c]), "\n";

// more columns than fit in a word of bits
$wide = array_map(fn ($i) => "w$i", range(0, 149));
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_BOTH, PDO::FETCH_OBJ] as $mode) {
    $all = $db->query($rows($wide))->fetchAll($mode);
    if ($mode === PDO::FETCH_OBJ) { unset($all[0]->w70); $all[1]->more = 1; } else { unset($all[0]['w70']); $all[1]['more'] = 1; }
    echo md5(serialize($all)), ' ', json_encode($all[2]), "\n";
}
foreach ([PDO::NULL_EMPTY_STRING, PDO::NULL_TO_STRING] as $nulls) {
    $db->setAttribute(PDO::ATTR_ORACLE_NULLS, $nulls);
    echo json_encode($db->query("SELECT NULL AS a, '' AS b, 'x' AS c")->fetchAll(PDO::FETCH_ASSOC)), json_encode($db->query("SELECT NULL AS a, '' AS b, 'x' AS c")->fetchObject()), "\n";
}
$db->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);
$db->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
echo json_encode($db->query($rows($names))->fetchAll(PDO::FETCH_ASSOC)), json_encode($db->query($rows($names))->fetchAll(PDO::FETCH_OBJ)), "\n";
var_dump($db->query('SELECT 1 AS a WHERE 1 = 0')->fetchAll(PDO::FETCH_ASSOC));
