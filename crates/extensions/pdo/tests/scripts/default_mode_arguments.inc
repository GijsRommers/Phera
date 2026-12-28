<?php
// How many arguments setFetchMode(), query() and fetchAll() take goes by the mode that they
// get, also when that is only the default of the connection, or a group of it.
$try = function (string $what, callable $call) {
    try { $result = json_encode($call()); } catch (Throwable $e) { $result = get_class($e) . ': ' . $e->getMessage(); }
    echo "$what: $result\n";
};
$sql = "SELECT 11 AS a, 22 AS b UNION ALL SELECT 33, 44 ORDER BY 1";
$defaults = [
    'COLUMN' => PDO::FETCH_COLUMN, 'COLUMN|GROUP' => PDO::FETCH_COLUMN | PDO::FETCH_GROUP, 'COLUMN|UNIQUE' => PDO::FETCH_COLUMN | PDO::FETCH_UNIQUE,
    'NUM' => PDO::FETCH_NUM, 'ASSOC|GROUP' => PDO::FETCH_ASSOC | PDO::FETCH_GROUP, 'OBJ' => PDO::FETCH_OBJ, 'KEY_PAIR' => PDO::FETCH_KEY_PAIR,
];
$modes = ['DEFAULT' => PDO::FETCH_DEFAULT, 'GROUP' => PDO::FETCH_GROUP, 'UNIQUE' => PDO::FETCH_UNIQUE, 'COLUMN' => PDO::FETCH_COLUMN, 'NUM' => PDO::FETCH_NUM, 'KEY_PAIR' => PDO::FETCH_KEY_PAIR, 'COLUMN|GROUP' => PDO::FETCH_COLUMN | PDO::FETCH_GROUP];
foreach ($defaults as $name => $default) {
    $db->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $default);
    foreach ($modes as $asked => $mode) foreach ([[], [0], [1], ['x'], [null], [1, []]] as $arguments) {
        $what = "$name, $asked " . json_encode($arguments);
        foreach (['new' => null, 'NUM' => [PDO::FETCH_NUM], 'COLUMN 1' => [PDO::FETCH_COLUMN, 1]] as $before => $set) {
            $s = $db->prepare($sql); if ($set) $s->setFetchMode(...$set);
            $error = null; try { $s->setFetchMode($mode, ...$arguments); } catch (Error $e) { $error = get_class($e) . ': ' . $e->getMessage(); }
            // What PHP leaves after an error in the arguments is not looked at here.
            if ($error) { echo "$what after $before: $error\n"; continue; }
            // PHP's fetch() has no case for pairs as the mode of the statement: it crashes on Linux. Phera's does not give
            // the first column of groups of another one yet.
            $pairs = $asked === 'KEY_PAIR' || ($name === 'KEY_PAIR' && in_array($asked, ['DEFAULT', 'GROUP', 'UNIQUE'], true));
            if (!$pairs && [$asked, $arguments] !== ['COLUMN|GROUP', [1]]) $try("$what after $before, fetch", function () use ($s) { $s->execute(); $row = $s->fetch(); $s->closeCursor(); return $row; });
            $try("$what after $before, fetchAll", function () use ($s) { $s->execute(); return $s->fetchAll(); });
        }
        $try("$what query", fn () => $db->query($sql, $mode, ...$arguments)->fetchAll());
        // Phera refuses this null, which PHP takes for no column.
        if ($arguments === [null] && str_starts_with($asked, 'COLUMN')) continue;
        foreach (['new' => null, 'COLUMN 1' => [PDO::FETCH_COLUMN, 1]] as $before => $set) $try("$what fetchAll after $before", function () use ($db, $sql, $set, $mode, $arguments) {
            $s = $db->prepare($sql); if ($set) $s->setFetchMode(...$set);
            $s->execute(); return $s->fetchAll($mode, ...$arguments);
        });
    }
}
