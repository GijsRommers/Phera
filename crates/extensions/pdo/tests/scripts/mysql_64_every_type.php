<?php
// Each type of column, as text and from a prepared statement, with what getColumnMeta() says of it.
$db = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test;charset=utf8mb4', 'phera', 'phera');
$types = [
    'TINYINT' => [-128, 127, 0], 'TINYINT UNSIGNED' => [255], 'BOOLEAN' => [true, false], 'SMALLINT' => [-32768], 'SMALLINT UNSIGNED' => [65535],
    'MEDIUMINT' => [-8388608, 5], 'MEDIUMINT UNSIGNED' => [16777215], 'INT' => [-2147483648, 7], 'INT UNSIGNED' => [4294967295], 'INT(6) ZEROFILL' => [42], 'TINYINT(2) ZEROFILL' => [255, 0], 'BIGINT(12) ZEROFILL' => [7], 'FLOAT(8,2) ZEROFILL' => [1.5], 'DOUBLE ZEROFILL' => [2], 'DECIMAL(8,2) ZEROFILL' => [3],
    'BIGINT' => ['-9223372036854775808', 1], 'BIGINT UNSIGNED' => ['18446744073709551615', '9223372036854775807', 3],
    'FLOAT' => [0.1, 1.5, 123456789, 1e20, -0.0], 'FLOAT(8,3)' => [3.14159, 100], 'DOUBLE' => [0.1, 1e300, 5e-324, 3], 'DOUBLE(10,2)' => [2.005],
    'DECIMAL(20,6)' => ['1234.5', '-0.000001'], 'DECIMAL(5,0)' => [12], 'BIT(1)' => [1, 0], 'BIT(12)' => [2730], 'BIT(64)' => ['18446744073709551615'],
    'DATE' => ['2024-02-29', '0000-00-00', '9999-12-31'], 'DATETIME' => ['2024-02-29 00:00:00', '2024-02-29 12:30:09', '0000-00-00 00:00:00'], 'DATETIME(3)' => ['2024-02-29 00:00:00.5', '2024-01-01'],
    'DATETIME(6)' => ['2024-02-29 23:59:59.000001'], 'TIMESTAMP' => ['2024-02-29 12:30:09'], 'TIMESTAMP(2)' => ['2024-02-29 12:30:09.25'],
    'TIME' => ['00:00:00', '-838:59:59', '838:59:59', '-00:00:01', '100:00:00'], 'TIME(4)' => ['12:00:00.1', '00:00:00'], 'YEAR' => [2024, 0, 1999],
    'CHAR(5)' => ['ab  ', ''], 'VARCHAR(300)' => ['é😀', str_repeat('x', 299)], 'BINARY(4)' => ["a\0"], 'VARBINARY(300)' => ["\xff\0\x01"], 'TINYTEXT' => ['t'], 'TEXT' => [str_repeat('y', 60000)],
    'MEDIUMTEXT' => [str_repeat('z', 70000)], 'LONGTEXT' => ['long'], 'BLOB' => ["\0\1\2"], 'LONGBLOB' => [''], "ENUM('a','b')" => ['b'], "SET('x','y')" => ['x,y', ''], 'JSON' => ['{"a": [1, 2.5, null]}'],
];
$db->exec("SET sql_mode = ''");
$show = fn ($v) => is_string($v) && strlen($v) > 60 ? strlen($v) . ':' . md5($v) : var_export($v, true);
$n = 0;
foreach ($types as $type => $values) {
    $table = 'every_type_' . $n++;
    $db->exec("CREATE TEMPORARY TABLE $table (id INT AUTO_INCREMENT PRIMARY KEY, v $type NULL, w $type NOT NULL)");
    $s = $db->prepare("INSERT INTO $table (v, w) VALUES (?, ?)");
    foreach ($values as $v) $s->execute(is_bool($v) ? [(int) $v, (int) $v] : [$v, $v]);
    $s->execute([null, is_bool($values[0]) ? 1 : $values[0]]);
    foreach ([true, false] as $emulate) foreach ([true, false] as $buffered) {
        $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
        $db->setAttribute(Pdo\Mysql::ATTR_USE_BUFFERED_QUERY, $buffered);
        $s = $db->prepare("SELECT v, w FROM $table ORDER BY id");
        $s->execute();
        $rows = [];
        while ($row = $s->fetch(PDO::FETCH_NUM)) $rows[] = implode(' ', array_map($show, $row));
        echo $type, $emulate ? ' text' : ' binary', $buffered ? ': ' : ' unbuffered: ', implode(' | ', $rows), "\n";
        if ($buffered) foreach ([0, 1] as $i) echo json_encode($s->getColumnMeta($i)), "\n";
        $s = null;
        $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
        echo 'as strings: ', implode(' | ', array_map(fn ($row) => implode(' ', array_map($show, $row)), $db->query("SELECT v, w FROM $table ORDER BY id")->fetchAll(PDO::FETCH_NUM))), "\n";
        $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
    }
    $db->setAttribute(Pdo\Mysql::ATTR_USE_BUFFERED_QUERY, true);
}
// The bits for NULL, over several bytes of them
foreach ([1, 5, 6, 7, 13, 14, 15, 64] as $count) {
    $s = $db->prepare('SELECT ' . implode(', ', array_map(fn ($i) => "? AS c$i", range(1, $count))));
    foreach ([2, 3, 100] as $every) {
        $s->execute(array_map(fn ($i) => $i % $every ? $i : null, range(1, $count)));
        echo $count, ' ', json_encode($s->fetchAll(PDO::FETCH_ASSOC)), "\n";
    }
}
// Texts around the lengths where their notation changes, and more rows than one read takes
foreach ([250, 251, 252, 65535, 65536, 200000] as $length) {
    $s = $db->prepare('SELECT ? AS a, REPEAT("b", ?) AS b, 5 AS c');
    $s->execute([str_repeat('a', $length), $length]);
    $row = $s->fetch(PDO::FETCH_ASSOC);
    echo $length, ' ', strlen($row['a']), md5($row['a']), ' ', strlen($row['b']), md5($row['b']), ' ', $row['c'], "\n";
}
$db->exec('SET cte_max_recursion_depth = 100000');
foreach ([true, false] as $buffered) {
    $db->setAttribute(Pdo\Mysql::ATTR_USE_BUFFERED_QUERY, $buffered);
    $s = $db->prepare('WITH RECURSIVE n AS (SELECT 1 AS i UNION ALL SELECT i + 1 FROM n WHERE i < ?) SELECT i, CONCAT("row ", i), IF(i % 3, i, NULL) FROM n');
    $s->execute([50000]);
    $sum = $count = $nulls = 0; $hash = '';
    foreach ($s as [$i, $text, $null]) { $sum += $i; $count++; $nulls += $null === null; if ($i % 5000 === 0) $hash = md5($hash . $text); }
    echo "$count $sum $nulls $hash\n";
}
