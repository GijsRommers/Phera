<?php
$p = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test', 'phera', 'phera', [PDO::ATTR_EMULATE_PREPARES => false]);
function bind($s, $values) {
    foreach ($values as $i => $value) {
        $s->bindValue($i + 1, $value, match (true) {
            is_int($value) => PDO::PARAM_INT,
            is_bool($value) => PDO::PARAM_BOOL,
            $value === null => PDO::PARAM_NULL,
            default => PDO::PARAM_STR,
        });
    }
    $s->execute();
    return $s;
}

echo "The types of an earlier statement do not show in a new one\n";
foreach ([5, '5', 5, 1.5, 5, null, 5, true, 'x', 7] as $value) {
    var_dump(bind($p->prepare('SELECT ? AS v'), [$value])->fetchColumn());
}
echo "Nor does what a text for a number held\n";
foreach (['7', '2.5', '7', '1e1', '7', 7, '2.5', '-3', 0.5, '7'] as $value) {
    var_dump(bind($p->prepare('SELECT ? + 1 AS v'), [$value])->fetchColumn());
}
echo "They do in the same one\n";
$s = $p->prepare('SELECT ? AS v, ? + 1 AS w');
foreach ([[5, 5], ['5', '5'], [5, 5], ['7', 2], [null, null], [2, 2]] as $values) {
    var_dump(bind($s, $values)->fetch(PDO::FETCH_NUM));
}
echo "Two at once\n";
$a = $p->prepare('SELECT ? AS v');
$b = $p->prepare('SELECT ? AS v');
var_dump(bind($b, ['5'])->fetchColumn(), bind($a, [5])->fetchColumn(), bind($b, ['5'])->fetchColumn());

echo "Many at once\n";
$held = [];
for ($i = 0; $i < 80; $i++) {
    $held[] = $p->prepare("SELECT $i + ?");
}
$sum = 0;
foreach ([...$held, ...array_reverse($held)] as $s) {
    $sum += bind($s, [1])->fetchColumn();
}
var_dump($sum);
$held = $s = null;
var_dump(bind($p->prepare('SELECT 79 + ?'), [1])->fetchColumn());

echo "Values of a table, with NULL\n";
$p->exec('CREATE TEMPORARY TABLE owned (id INT AUTO_INCREMENT PRIMARY KEY, i INT, d DOUBLE, s VARCHAR(20))');
foreach ([[1, 1.5, 'a'], [null, null, null], ['2', '2.5', 3], [3, null, 4.25], [null, 5, null], [6, 7.5, 'b']] as $row) {
    bind($p->prepare('INSERT INTO owned (i, d, s) VALUES (? + 1, ?, ?)'), $row);
}
var_dump($p->query('SELECT * FROM owned')->fetchAll(PDO::FETCH_NUM));

echo "A NULL leaves no trace\n";
$p->exec('CREATE TEMPORARY TABLE untraced (s VARCHAR(60))');
foreach ([['2.5'], [null, '7'], ['7'], [null, 2.5, '7'], [null, null, '-3'], [null, '7']] as $values) {
    $s = $p->prepare('INSERT INTO untraced VALUES (CONCAT(? + 1, "!"))');
    foreach ($values as $value) {
        bind($s, [$value]);
    }
}
echo implode(' ', array_map(json_encode(...), $p->query('SELECT s FROM untraced')->fetchAll(PDO::FETCH_COLUMN))), "\n";

echo "Prepared before the session changes, run after it\n";
$waiting = [];
foreach ([5, 'x', '12abc'] as $value) {
    bind($p->prepare('SELECT ? AS w'), [7])->fetchAll();
    $waiting = [$p->prepare('SELECT ? AS w'), $p->prepare('SELECT ? AS w')];
    $p->exec("SET time_zone = '+00:00'");
    var_dump(bind($waiting[0], [$value])->fetchColumn(), bind($waiting[1], [2.5])->fetchColumn());
}
$waiting = null;

echo "The session reads the same SQL in another way\n";
$database = fn() => bind($p->prepare('SELECT DATABASE()'), [])->fetchColumn();
$early = $p->prepare('SELECT DATABASE()');
echo $database(), "\n";
$p->exec('USE information_schema');
echo $database(), "\n";
$early->execute();
echo $early->fetchColumn(), "\n";
$early = null;
echo $database(), "\n";
$p->exec('USE phera_test');
echo $database(), "\n";
$pipes = fn() => bind($p->prepare('SELECT "a" || "b"'), [])->fetchColumn();
var_dump($pipes());
$p->exec("SET sql_mode = 'PIPES_AS_CONCAT'");
var_dump($pipes());
$p->prepare("SET sql_mode = ''")->execute();
var_dump($pipes());
$charset = fn() => bind($p->prepare("SELECT CHARSET('x')"), [])->fetchColumn();
echo $charset(), "\n";
$p->exec('SET NAMES latin1');
echo $charset(), "\n";
