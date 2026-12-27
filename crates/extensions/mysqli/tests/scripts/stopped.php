<?php
// The server sends an error instead of a column. After a query PHP still waits
// for the columns, and no command can follow; prepare() closes the statement.
// The port of the server is the argument, see `stopped.rs`.
$port = (int) $argv[1];
function connect(): mysqli
{
    return mysqli_connect('127.0.0.1', 'u', 'p', '', $GLOBALS['port']);
}
function heard(): string
{
    $db = connect();
    try {
        $db->query('heard');
        return $db->error;
    } catch (mysqli_sql_exception $e) {
        return $e->getMessage();
    }
}
$calls = [
    'query' => fn ($db) => $db->query('SELECT 1'),
    'unbuffered' => fn ($db) => $db->query('SELECT 1', MYSQLI_USE_RESULT),
    'real_query' => fn ($db) => $db->real_query('SELECT 1'),
    'multi_query' => fn ($db) => $db->multi_query('SELECT 1; SELECT 2'),
    'select_db' => fn ($db) => $db->select_db('x'),
    'begin' => fn ($db) => $db->begin_transaction(),
    'commit' => fn ($db) => $db->commit(),
    'autocommit' => fn ($db) => $db->autocommit(false),
    'stat' => fn ($db) => $db->stat(),
    'prepare' => fn ($db) => $db->prepare('SELECT 1'),
    'execute_query' => fn ($db) => $db->execute_query('SELECT 1'),
    'set_charset' => fn ($db) => $db->set_charset('latin1'),
    'escape' => fn ($db) => $db->real_escape_string("a'b"),
    'more' => fn ($db) => $db->more_results(),
    'next' => fn ($db) => $db->next_result(),
    'store' => fn ($db) => $db->store_result(),
    'use' => fn ($db) => $db->use_result(),
    'change_user' => fn ($db) => $db->change_user('v', 'q', ''),
];
$stops = [
    'query' => fn ($db, $after) => $db->query("stop $after"),
    'unbuffered' => fn ($db, $after) => $db->query("stop $after", MYSQLI_USE_RESULT),
    'execute' => function ($db, $after) use (&$statement) {
        $statement = $db->prepare("later $after");
        return $statement->execute();
    },
];
mysqli_report(MYSQLI_REPORT_OFF);
foreach ([0, 1] as $after) {
    foreach ($stops as $way => $stop) {
        foreach ($calls as $name => $call) {
            $db = connect();
            echo "== $way $after $name\n", json_encode([$stop($db, $after), $db->errno, $db->sqlstate, $db->error]), "\n";
            echo json_encode([$call($db), $db->errno, $db->error]), "\n";
            echo json_encode([$db->query('SELECT 1'), $db->errno, $db->error]), "\n";
            if ($way === 'execute') {
                echo json_encode([$statement->execute(), $statement->errno, $statement->error, $statement->close()]), "\n";
            }
            echo 'heard: ', heard(), "\n";
        }
    }
    $db = connect();
    echo "== prepare $after\n", json_encode([$db->prepare("stop $after"), $db->errno, $db->error]), "\n";
    echo json_encode([$db->query('SELECT 1'), $db->errno, $db->error]), "\n";
    echo 'heard: ', heard(), "\n";
}
mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT);
$db = connect();
foreach (['stop 1', 'SELECT 1', 'SELECT 1'] as $sql) {
    foreach (['query', 'prepare'] as $method) {
        try {
            $db->$method($sql);
            echo "fine\n";
        } catch (mysqli_sql_exception $e) {
            echo $e->getCode(), ' ', $e->getSqlState(), ' ', $e->getMessage(), "\n";
        }
    }
}
echo 'heard: ', heard(), "\n";
foreach ([true, false] as $emulate) {
    foreach (['stop 1', 'later 1'] as $sql) {
        if ($emulate && $sql === 'later 1') {
            continue;
        }
        $pdo = new PDO("mysql:host=127.0.0.1;port=$port", 'u', 'p', [PDO::ATTR_EMULATE_PREPARES => $emulate]);
        foreach ([$sql, 'SELECT 1'] as $text) {
            try {
                $pdo->prepare($text)->execute();
                echo "fine\n";
            } catch (PDOException $e) {
                echo $e->getMessage(), "\n";
            }
        }
        echo $pdo->quote("a'b"), ' ', json_encode($pdo->inTransaction()), "\n";
        // The statement that is closed goes to the server sooner or later.
        echo 'heard: ', explode(',', heard())[0], "\n";
    }
}
