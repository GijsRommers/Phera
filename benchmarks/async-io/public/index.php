<?php
declare(strict_types=1);

$driver = getenv('BENCH_DRIVER') ?: 'sqlite';
$count = max(1, min(100, (int) ($_GET['queries'] ?? 5)));
$delay = max(0, (int) getenv('BENCH_DELAY_MS'));
$seed = PHP_SAPI === 'cli' && getenv('BENCH_SEED') === '1';

if ($driver === 'redis') {
    $redis = new Redis();
    $redis->connect(getenv('BENCH_HOST') ?: '127.0.0.1', (int) (getenv('BENCH_PORT') ?: 6379));
    if (getenv('BENCH_PASSWORD')) {
        $redis->auth(getenv('BENCH_PASSWORD'));
    }
} else {
    $dsn = match ($driver) {
        'sqlite' => 'sqlite:' . (getenv('BENCH_SQLITE') ?: sys_get_temp_dir() . '/phera-io.sqlite'),
        'pgsql', 'mysql' => getenv('BENCH_DSN'),
        default => throw new InvalidArgumentException('Unknown driver'),
    };
    $db = new PDO($dsn, getenv('BENCH_USER') ?: null, getenv('BENCH_PASSWORD') ?: null);
    if ($seed) {
        if ($driver === 'sqlite') {
            $db->query('PRAGMA journal_mode=WAL')->fetchColumn();
        }
        $db->exec('CREATE TABLE IF NOT EXISTS bench_products (id INTEGER PRIMARY KEY, title VARCHAR(64))');
        $db->beginTransaction();
        $db->exec('DELETE FROM bench_products');
        $insert = $db->prepare('INSERT INTO bench_products VALUES (?, ?)');
    }
}

if ($seed) {
    for ($i = 1; $i <= 1000; ++$i) {
        $title = 'Product ' . $i;
        if ($driver === 'redis') {
            $redis->set('bench:product:' . $i, $title);
        } else {
            $insert->execute([$i, $title]);
        }
    }
    if ($driver !== 'redis') {
        $db->commit();
    }
} else {
    $sql = 'SELECT title';
    if ($delay && $driver === 'pgsql') {
        $sql .= ', pg_sleep(' . ($delay / 1000) . ')';
    } elseif ($delay && $driver === 'mysql') {
        $sql .= ', SLEEP(' . ($delay / 1000) . ')';
    }
    $payload = '';
    for ($i = 0; $i < $count; ++$i) {
        $id = 1 + ($i * 73) % 1000;
        if ($delay && ($driver === 'sqlite' || $driver === 'redis')) {
            usleep($delay * 1000);
        }
        $title = $driver === 'redis'
            ? $redis->get('bench:product:' . $id)
            : $db->query($sql . ' FROM bench_products WHERE id = ' . $id)->fetchColumn();
        $payload .= $title . "\n";
    }
    header('Content-Type: application/json');
    echo json_encode(['queries' => $count, 'checksum' => hash('sha256', $payload)]);
}
