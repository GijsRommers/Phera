<?php
// A setting is what SQLite says it is, whichever text changed it.
$names = ['foreign_keys' => [1, 0], 'recursive_triggers' => [1, 0], 'cache_size' => [55, 66], 'synchronous' => [1, 2], 'temp_store' => [2, 1]];
foreach ($names as $name => [$one, $two]) {
    foreach (["PRAGMA $name = $two; SELECT 1", "PRAGMA main.$name = $two", "SELECT 1; PRAGMA $name = $two", "/**/ PRAGMA $name($two)", "PRAGMA \"$name\" = $two", "PRAGMA $name = '$two'", "PRAGMA $name = $two"] as $change) {
        foreach (['exec', 'query', 'prepare'] as $how) {
            $p = new PDO('sqlite::memory:');
            $read = fn() => $p->query("PRAGMA $name")->fetchColumn();
            $set = "PRAGMA $name = $one";
            $p->exec($set);
            $a = $read();
            match ($how) { 'exec' => $p->exec($change), 'query' => $p->query($change)?->fetchAll(), 'prepare' => $p->prepare($change)->execute() };
            $b = $read();
            match ($how) { 'exec' => $p->exec($set), 'query' => $p->query($set)?->fetchAll(), 'prepare' => $p->prepare($set)->execute() };
            echo $name, ' ', $how, ' ', $change, ': ', $a, ' ', $b, ' ', $read(), "\n";
        }
    }
}
// Words, in a file, and the keys are really checked.
$file = tempnam(getcwd(), 'phera');
foreach ([1, 2] as $round) {
    $p = new PDO("sqlite:$file");
    foreach (['on', 'OFF', 'yes', 'no', 'true', 'false', '2', '256', '-1', 'nonsense', '1'] as $value) {
        $p->exec("PRAGMA foreign_keys = $value");
        echo $value, '=', $p->query('PRAGMA foreign_keys')->fetchColumn(), ' ';
    }
    $p->exec('CREATE TABLE IF NOT EXISTS u(id INTEGER PRIMARY KEY); CREATE TABLE IF NOT EXISTS c(u REFERENCES u(id)); PRAGMA foreign_keys = 0');
    $p->exec('PRAGMA foreign_keys = 1');
    try { $p->exec('INSERT INTO c VALUES (99)'); echo "not checked\n"; } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
    foreach (['normal', 'full', 'extra', 'off', 'on', '3', '7'] as $value) { $p->exec("PRAGMA synchronous = $value"); echo $value, '=', $p->query('PRAGMA synchronous')->fetchColumn(), ' '; }
    foreach (['memory', 'file', 'default', '2', '3', 'other'] as $value) { $p->exec("PRAGMA temp_store = $value"); echo $value, '=', $p->query('PRAGMA temp_store')->fetchColumn(), ' '; }
    foreach (['-2000', '0', '1000', '0x10', '99999999999', 'many'] as $value) { $p->exec("PRAGMA cache_size = $value"); echo $value, '=', $p->query('PRAGMA cache_size')->fetchColumn(), ' '; }
    echo "\n";
    $p = null;
}
unlink($file);
