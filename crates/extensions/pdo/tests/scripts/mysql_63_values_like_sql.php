<?php
// `SELECT ?` with the value 'a; USE other' stays one statement, and the session as it was.
$connect = fn (array $options = []) => new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test', 'phera', 'phera', $options);
$try = function (callable $f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/near .*/s', 'near', $e->getMessage()), "\n"; } };
$values = ['a; SELECT 2', ';', '@x', "'; SET @x = 5; -- ", '# no', '/* no */', 'USE mysql', "\\", "\\'; SELECT 3", 'LAST_INSERT_ID()', "a\0b", 'FOR UPDATE', '?', ':name', '-- ?', ''];
foreach ([true, false] as $emulate) foreach ([true, false] as $multiple) {
    $db = $connect([PDO::ATTR_EMULATE_PREPARES => $emulate, Pdo\Mysql::ATTR_MULTI_STATEMENTS => $multiple]);
    echo "emulate ", json_encode($emulate), " multiple ", json_encode($multiple), "\n";
    foreach ($values as $value) {
        $s = $db->prepare('SELECT ? AS v, DATABASE() AS d'); $try(fn () => [$s->execute([$value]), $s->fetchAll(PDO::FETCH_ASSOC)]);
        $s = $db->prepare('SELECT :a AS v, @x AS x, :b AS w'); $try(fn () => [$s->execute(['a' => $value, 'b' => 7]), $s->fetchAll(PDO::FETCH_ASSOC)]);
    }
    foreach (['SELECT ? AS a; SELECT 2 AS b', "SELECT ? AS a, ';' AS b", 'SELECT ? AS a;', 'SELECT ? AS a # ; ?', 'SELECT ? AS a -- ; ?', 'SELECT ? AS a /* ; ? */', "SELECT ? AS `a;?`", 'SELECT ? AS a, "?;" AS b', "SELECT ? AS a, 'it''s ?' AS b", 'SELECT ?-1 AS a', 'SELECT 6/? AS a', 'SELECT ?--1 AS a', 'SELECT ??', 'SELECT 1 ?: 2'] as $sql) {
        $try(function () use ($db, $sql) { $s = $db->prepare($sql); $s->execute([3]); return $s->fetchAll(PDO::FETCH_NUM); });
    }
    // a variable, a lock, a mode and a database end with their connection
    $s = $db->prepare('SELECT @x := ?'); $s->execute(['kept']); $s->fetchAll();
    echo $db->query('SELECT @x')->fetchColumn(), "\n";
    $db->exec("SET sql_mode = 'ANSI_QUOTES'"); $try(fn () => $db->query('SELECT "a" FROM (SELECT 1 AS a) t')->fetchColumn());
    $s = $db->prepare("SELECT GET_LOCK(?, 0)"); $s->execute(['phera-values']); echo $s->fetchColumn(), "\n"; $s = null;
    $db->exec('USE information_schema'); echo $db->query('SELECT DATABASE()')->fetchColumn(), "\n";
    $db = null; $db = $connect();
    echo json_encode($db->query("SELECT @x, DATABASE(), GET_LOCK('phera-values', 5), @@sql_mode LIKE '%ANSI_QUOTES%'")->fetch(PDO::FETCH_NUM)), "\n";
    $db = null;
}
