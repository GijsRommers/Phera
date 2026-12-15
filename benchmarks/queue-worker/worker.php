<?php
declare(strict_types=1);

final class ReceiptHandler
{
    private PDOStatement $lookup;
    private PDOStatement $save;

    public function __construct(PDO $db)
    {
        $this->lookup = $db->prepare('SELECT name FROM customers WHERE id = ?');
        $this->save = $db->prepare('INSERT INTO receipts VALUES (?, ?)');
    }

    public function handle(array $job): string
    {
        $this->lookup->execute([$job['customer']]);
        $name = preg_replace('/\s+/', ' ', trim($this->lookup->fetchColumn()));
        $this->lookup->closeCursor();
        $message = sprintf('%s | %s | %d cents', strtoupper($name),
            gmdate('Y-m-d H:i:s', $job['created']), $job['amount']);
        $digest = hash('sha256', $job['id'] . ':' . $message);
        $this->save->execute([$job['id'], $digest]);
        return $digest;
    }
}

$path = tempnam(sys_get_temp_dir(), 'queue-');
$db = new PDO('sqlite:' . $path);
$db->query('PRAGMA journal_mode=WAL')->fetchColumn();
$db->exec('PRAGMA synchronous=NORMAL');
$db->exec('CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT)');
$db->exec('CREATE TABLE receipts (id INTEGER PRIMARY KEY, digest TEXT)');
for ($i = 1; $i <= 100; ++$i) {
    $db->exec("INSERT INTO customers VALUES ($i, '  Customer   $i ')");
}
$handlers = ['receipt' => new ReceiptHandler($db)];
$checksum = hash_init('sha256');
for ($i = 1; $i <= 10000; ++$i) {
    $body = json_encode(['type' => 'receipt', 'id' => $i, 'customer' => 1 + $i % 100,
        'created' => 1700000000 + $i, 'amount' => 100 + ($i * 37) % 50000]);
    $job = json_decode($body, true, 512, JSON_THROW_ON_ERROR);
    hash_update($checksum, $handlers[$job['type']]->handle($job));
    if (in_array($i, [100, 1000, 5000, 10000], true) && getenv('BENCH_SAMPLE')) {
        fwrite(STDERR, $i . ' ' . memory_get_usage(true) . "\n");
        fgets(STDIN); // Let the parent sample this process before it advances or exits.
    }
}
echo hash_final($checksum), "\n";
unset($handlers, $db);
unlink($path);
