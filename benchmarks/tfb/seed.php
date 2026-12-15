<?php
declare(strict_types=1);

$path = getenv('BENCH_SQLITE') ?: sys_get_temp_dir() . '/phera-tfb.sqlite';
$db = new PDO('sqlite:' . $path);
$db->query('PRAGMA journal_mode=WAL')->fetchColumn();
$db->beginTransaction();
$db->exec('DROP TABLE IF EXISTS World');
$db->exec('DROP TABLE IF EXISTS Fortune');
$db->exec('CREATE TABLE World (id INTEGER PRIMARY KEY, randomNumber INTEGER NOT NULL)');
$db->exec('CREATE TABLE Fortune (id INTEGER PRIMARY KEY, message TEXT NOT NULL)');
$insert = $db->prepare('INSERT INTO World VALUES (?, ?)');
$cache = '';
for ($id = 1; $id <= 10000; ++$id) {
    $number = 1 + ($id * 7919) % 10000;
    $insert->execute([$id, $number]);
    $cache .= pack('v', $number);
}
$insert = $db->prepare('INSERT INTO Fortune VALUES (?, ?)');
foreach ([
    'fortune: No such file or directory',
    "A computer scientist is someone who fixes things that aren't broken.",
    'After enough decimal places, nobody gives a damn.',
    'A bad random number generator is easy to predict.',
    'A computer program does what you tell it to do, not what you want it to do.',
    'Emacs is a nice operating system, but I prefer UNIX. — Tom Christaensen',
    'Any program that runs right is obsolete.',
    'A list is only as strong as its weakest link. — Donald Knuth',
    'Feature: A bug with seniority.',
    'Computers make very fast, very accurate mistakes.',
    '<script>alert("This should not be displayed in a browser alert box.");</script>',
    'フレームワークのベンチマーク',
] as $i => $message) {
    $insert->execute([$i + 1, $message]);
}
$db->commit();
file_put_contents($path . '.cache', $cache);
