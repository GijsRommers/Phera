<?php

// Each way to say something to a SQLite connection before the snapshot, and
// what the connection of each request then does.

$directory = __DIR__;
$name = "sqlite:$directory/keys.db";
$setup = new PDO($name);
$setup->exec('CREATE TABLE IF NOT EXISTS parent (id INTEGER PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS child (parent INTEGER REFERENCES parent (id));
    CREATE TABLE IF NOT EXISTS runs (way TEXT)');
unset($setup);

$ways = [
    'exec' => fn ($pdo) => $pdo->exec('PRAGMA foreign_keys = 1'),
    'exec, called' => fn ($pdo) => $pdo->exec('PRAGMA foreign_keys(1)'),
    'exec, several' => fn ($pdo) => $pdo->exec(
        "SELECT 1; INSERT INTO runs VALUES ('exec'); PRAGMA foreign_keys = ON; SELECT 2"
    ),
    'exec, pragma first' => fn ($pdo) => $pdo->exec(
        "PRAGMA foreign_keys = ON; INSERT INTO runs VALUES ('pragma first')"
    ),
    'exec, comment' => fn ($pdo) => $pdo->exec("/* keys */ -- on\npragma main.foreign_keys=yes;"),
    'query' => fn ($pdo) => $pdo->query('PRAGMA foreign_keys = 1'),
    'query, called' => fn ($pdo) => $pdo->query('PRAGMA foreign_keys(true)')->fetchAll(),
    'prepare' => fn ($pdo) => $pdo->prepare('PRAGMA foreign_keys = 1')->execute(),
    'prepare, called' => fn ($pdo) => $pdo->prepare('pragma foreign_keys(on)')->execute(),
    'prepare, run twice' => function ($pdo) {
        $statement = $pdo->prepare('PRAGMA foreign_keys = 1');
        $statement->execute();
        $statement->execute();
    },
    // SQLite changes this setting while it prepares the statement.
    'prepare, not run' => function ($pdo) {
        $pdo->prepare('PRAGMA foreign_keys = 1');
    },
    'prepared later' => function ($pdo) {
        $on = $pdo->prepare('PRAGMA foreign_keys = 1');
        $pdo->exec('PRAGMA foreign_keys = 0');
        $on->execute();
    },
    'set again' => function ($pdo) {
        $pdo->query('PRAGMA foreign_keys = 1');
        $pdo->exec('PRAGMA foreign_keys = 0');
        $pdo->prepare('PRAGMA foreign_keys = 1')->execute();
    },
    'turned off again' => function ($pdo) {
        $pdo->exec('PRAGMA foreign_keys = 1');
        $pdo->query('PRAGMA foreign_keys = 0');
    },
    'in a transaction, ignored' => function ($pdo) {
        $pdo->beginTransaction();
        $pdo->exec('PRAGMA foreign_keys = 1');
        $pdo->commit();
    },
    'only read' => fn ($pdo) => $pdo->query('PRAGMA foreign_keys')->fetchAll(),
    'nothing' => fn ($pdo) => null,
];
$connections = [];
foreach ($ways as $way => $set) {
    $set($connections[$way] = new PDO($name));
}
$set = $connections['Pdo\Sqlite'] = PDO::connect($name);
$set->query('PRAGMA foreign_keys = 1');

// The other settings, attached files and the attributes of the object.
chdir($directory);
$settings = new PDO($name, null, null, [PDO::ATTR_TIMEOUT => 3]);
$settings->setAttribute(PDO::ATTR_TIMEOUT, 7);
$settings->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
$settings->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, PDO::FETCH_NUM);
$settings->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
$settings->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
$settings->prepare('ATTACH ? AS other')->execute(['other.db']);
$settings->exec("ATTACH 'gone.db' AS gone; DETACH gone");
foreach ([
    'cache_size = 321', 'other.cache_size = 99', 'synchronous = off', 'temp_store = memory',
    'journal_mode = truncate', 'recursive_triggers = 1', 'case_sensitive_like = 1',
    'reverse_unordered_selects = 1', 'journal_size_limit = 5000', 'user_version = 12',
] as $pragma) {
    $settings->query("PRAGMA $pragma");
}
unset($set, $setup);

if (function_exists('Phera\snapshot')) {
    Phera\snapshot();
}

foreach ($connections as $way => $pdo) {
    echo $way, ': ', $pdo->query('PRAGMA foreign_keys')->fetchColumn(), ' ';
    $pdo->beginTransaction();
    try {
        $pdo->exec('INSERT INTO child VALUES (99)');
        echo "accepted\n";
    } catch (PDOException $error) {
        echo $error->getMessage(), "\n";
    }
    $pdo->rollBack();
}

foreach ([
    'busy_timeout', 'cache_size', 'other.cache_size', 'synchronous', 'other.synchronous',
    'temp_store', 'journal_mode', 'other.journal_mode', 'recursive_triggers',
    'reverse_unordered_selects', 'journal_size_limit', 'user_version', 'foreign_keys',
] as $pragma) {
    echo $pragma, ' = ', $settings->query("PRAGMA $pragma")->fetchColumn(), "\n";
}
echo json_encode($settings->query("SELECT 1 AS a, 'a' LIKE 'A' AS b")->fetch()), "\n";
echo json_encode($settings->query('SELECT 1 AS a')->fetch(PDO::FETCH_ASSOC)), "\n";
foreach ($settings->query('PRAGMA database_list') as [$number, $database, $file]) {
    echo $number, ' ', $database, ' ', basename($file), "\n";
}
var_dump($settings->exec('nonsense'));
echo $settings->errorCode(), "\n";
