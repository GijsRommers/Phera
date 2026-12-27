<?php
// Some statements have no prepared form (error 1295). PHP then sends them as
// text, as with emulated prepares.

$db = new PDO('mysql:host=127.0.0.1;port=33069;dbname=phera_test;charset=utf8mb4', 'phera', 'phera', [
    PDO::ATTR_EMULATE_PREPARES => false,
]);
$db->exec('CREATE TEMPORARY TABLE unprepared (n INT, t VARCHAR(20))');
$statements = [
    ["PREPARE plain FROM 'SELECT 7 AS seven, 1.5e0 AS half'"],
    ['EXECUTE plain'],
    ["PREPARE given FROM 'SELECT ? AS given'"],
    ['SET @value = 5'],
    ['EXECUTE given USING @value'],
    ['DEALLOCATE PREPARE plain'],
    ['EXECUTE plain'],
    ['START TRANSACTION'],
    ['INSERT INTO unprepared VALUES (?, ?)', [1, "it's"]],
    ['SAVEPOINT here'],
    ['INSERT INTO unprepared VALUES (?, ?)', [2, 'gone']],
    ['ROLLBACK TO SAVEPOINT here'],
    ['RELEASE SAVEPOINT here'],
    ['COMMIT'],
    ['BEGIN'],
    ['ROLLBACK'],
    ['SELECT * FROM unprepared'],
    ['USE phera_test'],
    ['USE ?', ['phera_test']],
    ['HANDLER unprepared OPEN AS h'],
    ['HANDLER h READ FIRST WHERE n = ?', [1]],
    ['HANDLER h READ FIRST WHERE t = :t', ['t' => "it's"]],
    ['HANDLER h CLOSE'],
    ['LOCK TABLES unprepared READ'],
    ['UNLOCK TABLES'],
    ['CREATE TRIGGER nowhere BEFORE INSERT ON missing FOR EACH ROW SET @a = 1'],
    ['LOAD DATA INFILE ? INTO TABLE unprepared', ['/none']],
];
foreach ([PDO::ERRMODE_EXCEPTION, PDO::ERRMODE_SILENT] as $mode) {
    $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
    foreach ($statements as $case) {
        [$sql, $values] = $case + [1 => []];
        echo "== $sql\n";
        try {
            $statement = $db->prepare($sql);
            echo json_encode($db->errorInfo()), "\n";
            for ($i = 0; $statement && $i < 2; $i++) {
                var_dump($statement->execute($values));
                echo json_encode([$statement->columnCount(), $statement->rowCount(), $statement->errorInfo()]), "\n";
                if ($statement->columnCount() > 0) {
                    var_dump($statement->fetchAll(PDO::FETCH_ASSOC));
                }
            }
        } catch (PDOException $e) {
            echo $e->getMessage(), ' ', json_encode($e->errorInfo), "\n";
        }
        echo json_encode([$db->errorInfo(), $db->inTransaction(), $db->getAttribute(PDO::ATTR_EMULATE_PREPARES)]), "\n";
        $statement = null;
    }
}
