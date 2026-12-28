<?php
// What a server gets for a value goes by the value itself once it prepared the
// statement, and by the type of bindValue() in a query that PHP writes out.
$types = ['str' => PDO::PARAM_STR, 'int' => PDO::PARAM_INT, 'bool' => PDO::PARAM_BOOL, 'null' => PDO::PARAM_NULL, 'lob' => PDO::PARAM_LOB];
$values = [0, 1, 42, -7, PHP_INT_MIN, 1.5, -0.0, 0.1, 1e15, 3.0, true, false, null, '', '0', '7', '12abc', 'text', ' 5', '1.50', '1e3'];
foreach ($modes as $mode => $options) {
    $db = $open($options + [PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION]);
    $s = $db->prepare("SELECT CAST(? AS $text) AS a");
    $run = function (string $what, callable $call) use ($mode) {
        try { $result = json_encode($call(), JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION); }
        catch (Throwable $e) { $result = get_class($e) . ' ' . $e->getCode() . ': ' . $e->getMessage() . ' @' . $e->getLine(); }
        echo "$mode $what: $result\n";
    };
    foreach ($values as $i => $value) foreach ($types as $name => $type) {
        $run("bindValue $i $name", function () use ($s, $value, $type) { $s->bindValue(1, $value, $type); $s->execute(); return $s->fetchColumn(); });
        // The variable, before and after, and when it gets another value in between.
        $run("bindParam $i $name", function () use ($s, $value, $type) { $v = $value; $s->bindParam(1, $v, $type); $bound = $v; $s->execute(); return [$bound, $s->fetchColumn(), $v]; });
        $run("changed $i $name", function () use ($s, $value, $type) { $v = 'first'; $s->bindParam(1, $v, $type); $v = $value; $s->execute(); $r = $s->fetchColumn(); $after = $v; $s->execute(); return [$r, $after, $s->fetchColumn(), $v]; });
    }
    // An array of execute() is text, whatever is in it.
    $named = $db->prepare("SELECT CAST(:a AS $text) AS a, CAST(:b AS $text) AS b");
    foreach ([...$values, [1]] as $i => $value) {
        $run("execute $i", function () use ($s, $value) { @$s->execute([$value]); return $s->fetchColumn(); });
        $run("execute names $i", function () use ($named, $value) { @$named->execute(['b' => $value, 'a' => 7]); return $named->fetch(PDO::FETCH_NUM); });
        $run("execute variable $i", function () use ($named, $value) { $v = $value; @$named->execute(['b' => &$v, 'a' => 7]); return [$named->fetch(PDO::FETCH_NUM), $v]; });
    }
    foreach (['positions' => "SELECT CAST(? AS $text), CAST(? AS $text)", 'names' => "SELECT CAST(:a AS $text), CAST(:b AS $text)", 'none' => 'SELECT 1'] as $kind => $sql) {
        foreach ([1, 2, 3, '1', '2', ':1', 'a', ':a', 'b', 'c', ':c', 'A'] as $key) foreach (['bindValue', 'bindParam'] as $method) {
            $run("$kind $method " . json_encode($key), function () use ($db, $sql, $key, $method) {
                $s = $db->prepare($sql); $v = 'v'; $error = null;
                try { $done = $s->$method($key, $v); } catch (PDOException $e) { $done = $e->getMessage(); $error = $s->errorInfo(); }
                return [$done, $error, $s->errorCode()];
            });
        }
        // After a refused parameter the others are still there.
        $run("$kind goes on", function () use ($db, $sql, $kind) {
            $s = $db->prepare($sql); $keys = $kind === 'names' ? ['a', 'b'] : [1, 2];
            foreach ([$keys[0], 'wrong', $keys[1], 9] as $i => $key) try { $s->bindValue($key, "v$i"); } catch (PDOException) {}
            $s->execute(); return $s->fetch(PDO::FETCH_NUM);
        });
        foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING] as $errors) {
            $db->setAttribute(PDO::ATTR_ERRMODE, $errors); $s = $db->prepare($sql);
            var_dump($s->bindValue(9, 'x'), $s->errorInfo(), $s->bindValue('x', 'x'), $s->errorCode());
        }
        $db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
    }
}
