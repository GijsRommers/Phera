<?php
// In gbk, "\xbf\x5c" is one character. A quote that is escaped byte by byte
// then ends the text: "\xbf' OR 1=1" becomes "\xbf\' OR 1=1".
$texts = [
    "\xbf' OR 1=1 -- ", "\xbf\\' OR 1=1 -- ", "\x81' OR 1=1 -- ", "\xa1\\", "\xe0'", "\x8f\xa1'",
    "\xb0\xa1'\\\"", "\xa4\xa4\\'", "\x95\\", "\xbf", "'", '"', '\\', "\0\n\r\x1a\t%_", '',
    "\xc3\xa9'", "\xf0\x9f\x98\x80'", "\xff\xfe'", "a\x80'",
];
$charsets = ['utf8mb4', 'utf8', 'latin1', 'gbk', 'gb2312', 'big5', 'sjis', 'cp932', 'ujis', 'eucjpms', 'euckr', 'latin2', 'cp1251'];
foreach ($charsets as $charset) {
    $db = new PDO("mysql:host=127.0.0.1;port=33069;dbname=phera_test;charset=$charset", 'phera', 'phera');
    echo "== $charset\n";
    foreach ($texts as $text) {
        $quoted = $db->quote($text);
        echo bin2hex($text), ' ', bin2hex($quoted);
        try {
            // As text in SQL, and as a value of an emulated and a real statement.
            echo ' ', $db->query("SELECT HEX(CAST($quoted AS BINARY))")->fetchColumn();
            foreach ([true, false] as $emulate) {
                $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
                $statement = $db->prepare('SELECT HEX(CAST(? AS BINARY)), ?');
                $statement->execute([$text, 'after']);
                echo ' ', implode(' ', $statement->fetch(PDO::FETCH_NUM));
            }
        } catch (PDOException $e) {
            echo ' ', $e->getMessage();
        }
        $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, true);
        echo "\n";
    }
}

echo "== other modes\n";
$db = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test;charset=gbk', 'phera', 'phera');
$db->exec("SET sql_mode = CONCAT(@@sql_mode, ',NO_BACKSLASH_ESCAPES')");
foreach ($texts as $text) {
    echo bin2hex($db->quote($text)), "\n";
}
$db = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test', 'phera', 'phera');
foreach ([PDO::PARAM_STR, PDO::PARAM_LOB, PDO::PARAM_STR | PDO::PARAM_STR_NATL] as $type) {
    echo bin2hex($db->quote("\xbf'\"\0", $type)), "\n";
}

echo "== bytes\n";
$db->exec('CREATE TEMPORARY TABLE charsets (id BINARY(16) PRIMARY KEY, name BLOB)');
$ids = [str_repeat("\xff", 16), implode('', array_map(chr(...), range(120, 135))), str_repeat("\0", 15) . "'"];
foreach ([true, false] as $emulate) {
    $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
    $insert = $db->prepare('INSERT INTO charsets VALUES (:id, :name)');
    foreach ($ids as $n => $id) {
        $insert->bindValue('id', $id, $n === 1 ? PDO::PARAM_LOB : PDO::PARAM_STR);
        $insert->bindValue('name', "\x80\xfe$n");
        var_dump($insert->execute());
    }
    $select = $db->prepare('SELECT HEX(name) FROM charsets WHERE id = ?');
    foreach ($ids as $id) {
        $select->execute([$id]);
        var_dump($select->fetchColumn());
    }
    $select = $db->prepare('SELECT HEX(name) FROM charsets WHERE id IN (?, ?) ORDER BY id');
    $select->execute([$ids[0], $ids[1]]);
    echo implode(' ', $select->fetchAll(PDO::FETCH_COLUMN)), "\n";
    var_dump($db->exec('DELETE FROM charsets'));
}

echo "== SQL that is not UTF-8\n";
var_dump($db->exec("INSERT INTO charsets VALUES (_binary'" . str_repeat("\xfe", 16) . "', _binary'\xff\x80')"));
echo bin2hex(implode('|', $db->query("SELECT id, name FROM charsets WHERE name = _binary'\xff\x80'")->fetch(PDO::FETCH_NUM))), "\n";
foreach ([true, false] as $emulate) {
    $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
    $statement = $db->prepare("SELECT HEX(_binary'\xe9:no?'), :yes, HEX(name) FROM charsets WHERE name = _binary'\xff\x80' /* \xe9 */");
    $statement->execute(['yes' => 'y']);
    echo implode(' ', $statement->fetch(PDO::FETCH_NUM)), ' ', bin2hex($statement->queryString), "\n";
}

echo "== types of quoted values\n";
$db = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test;charset=utf8mb4', 'phera', 'phera');
$statement = $db->prepare('SELECT CHARSET(?), CHARSET(?)');
$statement->bindValue(1, 'text');
$statement->bindValue(2, 'lob', PDO::PARAM_LOB);
$statement->execute();
echo implode(' ', $statement->fetch(PDO::FETCH_NUM)), "\n";
