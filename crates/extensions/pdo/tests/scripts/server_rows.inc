<?php
// Rows that the server has sent already: every way to read them, with column
// names that are numbers, come twice or are `NULL` in value.
function show($what, $read) {
    echo "== $what\n";
    try { var_dump($read()); } catch (Throwable $e) { echo get_class($e), '|', $e->getCode(), '|', $e->getMessage(), "\n"; }
}
function rows($options) {
    global $dsn, $quote;
    $db = new PDO($dsn, 'phera', 'phera', $options);
    $names = 'SELECT 1 AS a, ' . strtr("'x' AS [0], NULL AS b, '' AS [7], 'two' AS a, 2.5 AS [-3], 'e' AS [01]", '[]', $quote . $quote);
    $db->exec('CREATE TEMPORARY TABLE server_rows (id INT, name VARCHAR(20), note VARCHAR(20))');
    $db->exec("INSERT INTO server_rows VALUES (1, 'one', 'n'), (2, 'two', NULL), (3, 'three', 'n')");
    $all = 'SELECT id, name, note FROM server_rows ORDER BY id';
    $one = 'SELECT id FROM server_rows ORDER BY id';
    foreach (['ASSOC', 'NUM', 'BOTH', 'OBJ', 'NAMED', 'COLUMN'] as $mode) {
        $number = constant("PDO::FETCH_$mode");
        show("fetch $mode", function () use ($db, $names, $number) {
            $s = $db->query($names);
            return array_map('json_encode', [$s->fetch($number), $s->fetch($number), $s->fetch($number)]);
        });
        show("fetchAll $mode", fn() => json_encode($db->query("$names UNION ALL $names")->fetchAll($number)));
    }
    show('named', fn() => $db->query($names)->fetch(PDO::FETCH_NAMED));
    show('mixed', function () use ($db, $all) {
        $s = $db->query($all);
        return [$s->fetchColumn(), $s->fetchColumn(2), $s->columnCount(), $s->fetch(PDO::FETCH_BOTH), $s->fetchAll(), $s->fetchColumn(), $s->fetch()];
    });
    show('wrong column', fn() => $db->query($one)->fetchColumn(4));
    show('negative column', function () use ($db, $one) {
        $s = $db->query($one);
        try { $s->fetchColumn(-1); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
        return $s->fetchColumn();
    });
    show('wrong column of all', function () use ($db, $one) {
        $s = $db->query($one);
        try { $s->fetchAll(PDO::FETCH_COLUMN, 3); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
        return $s->fetchAll(PDO::FETCH_COLUMN);
    });
    show('closed', function () use ($db, $one) {
        $s = $db->query($one); $s->fetch();
        return [$s->closeCursor(), $s->fetch(), $s->fetchAll(), $s->closeCursor()];
    });
    show('pairs', fn() => $db->query('SELECT id, name FROM server_rows ORDER BY id')->fetchAll(PDO::FETCH_KEY_PAIR));
    show('no pairs', fn() => $db->query($all)->fetchAll(PDO::FETCH_KEY_PAIR));
    show('groups', fn() => $db->query('SELECT note, id, name FROM server_rows ORDER BY id')->fetchAll(PDO::FETCH_GROUP | PDO::FETCH_ASSOC));
    show('two at once', function () use ($db, $one) {
        [$a, $b, $rows] = [$db->query($one), $db->query('SELECT id + 10 FROM server_rows ORDER BY id'), []];
        while (($x = $a->fetchColumn()) !== false) $rows[] = [$x, $b->fetchColumn()];
        return $rows;
    });
    show('class', function () use ($db, $all) {
        $s = $db->query($all); $s->setFetchMode(PDO::FETCH_CLASS, 'ArrayObject');
        return [get_class($s->fetch()), $s->fetch(PDO::FETCH_NUM), get_class($s->fetch()), $s->fetch()];
    });
    show('never ran', function () use ($db) {
        $s = $db->prepare('SELECT 1');
        return [$s->errorCode(), $s->fetch(), $s->errorCode(), $s->fetchAll(), $s->fetchColumn(), $s->closeCursor()];
    });
    show('no rows', function () use ($db) {
        $s = $db->query('SELECT id FROM server_rows WHERE id < 0');
        return [$s->fetch(), $s->fetchAll(), $s->fetchColumn(), $s->fetchObject()];
    });
    show('forgotten error', function () use ($db) {
        $s = $db->prepare('SELECT id FROM server_rows WHERE id = ?'); $s->execute([1]);
        try { $s->execute([]); } catch (PDOException) { }
        return [$s->fetch(), $s->errorCode()];
    });
    show('many columns', function () use ($db) {
        $row = $db->query('SELECT ' . implode(',', array_map(fn($i) => "$i AS c$i", range(0, 69))))->fetch();
        return [count($row), $row['c69'], $row[69]];
    });
}
foreach ([[], [PDO::ATTR_STRINGIFY_FETCHES => true], [PDO::ATTR_CASE => PDO::CASE_UPPER], [PDO::ATTR_EMULATE_PREPARES => true]] as $options) rows($options);
