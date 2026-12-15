<?php
declare(strict_types=1);

require_once dirname(__DIR__) . '/greeting.php';

function fortunes(PDO $db): void
{
    $rows = $db->query('SELECT id, message FROM Fortune')->fetchAll(PDO::FETCH_ASSOC);
    $rows[] = ['id' => 0, 'message' => 'Additional fortune added at request time.'];
    usort($rows, static fn($a, $b) => strcmp($a['message'], $b['message']));
    header('Content-Type: text/html; charset=UTF-8');
    echo '<!DOCTYPE html><html><head><title>Fortunes</title></head><body><table>',
        '<tr><th>id</th><th>message</th></tr>';
    foreach ($rows as $row) {
        echo '<tr><td>', $row['id'], '</td><td>', htmlspecialchars($row['message'], ENT_QUOTES, 'UTF-8'), '</td></tr>';
    }
    echo '</table></body></html>';
}

function worlds(string $route, string $path): array
{
    $cached = $route === '/cached-queries';
    $update = $route === '/updates';
    $count = $cached ? ($_GET['count'] ?? 1) : ($_GET['queries'] ?? 1);
    $count = $route === '/db' ? 1 : min(500, max(1, (int) $count));
    if ($cached) {
        $cache = file_get_contents($path . '.cache');
    } else {
        $db = new PDO('sqlite:' . $path);
        if ($update) {
            $db->exec('PRAGMA busy_timeout=10000');
            $db->exec('BEGIN IMMEDIATE');
            $save = $db->prepare('UPDATE World SET randomNumber = ? WHERE id = ?');
        }
        $lookup = $db->prepare('SELECT id, randomNumber FROM World WHERE id = ?');
    }

    // A repeatable stream for byte comparisons. Normal traffic uses fresh random IDs.
    $state = isset($_GET['seed']) ? (int) $_GET['seed'] & 0x7fffffff : random_int(1, 2147483647);
    $rows = [];
    for ($i = 0; $i < $count; ++$i) {
        $state = ($state * 1103515245 + 12345) & 0x7fffffff;
        $id = 1 + $state % 10000;
        if ($cached) {
            $row = ['id' => $id, 'randomNumber' => unpack('v', $cache, 2 * ($id - 1))[1]];
        } else {
            $lookup->execute([$id]);
            $row = $lookup->fetch(PDO::FETCH_ASSOC);
            $lookup->closeCursor();
        }
        if ($update) {
            $state = ($state * 1103515245 + 12345) & 0x7fffffff;
            $row['randomNumber'] = 1 + $state % 10000;
            $save->execute([$row['randomNumber'], $id]);
        }
        $rows[] = $row;
    }
    if ($update) {
        $db->exec('COMMIT');
    }
    return $route === '/db' ? $rows[0] : $rows;
}

$route = explode('?', $_SERVER['REQUEST_URI'] ?? '/plaintext')[0];
$path = getenv('BENCH_SQLITE') ?: sys_get_temp_dir() . '/phera-tfb.sqlite';
if ($route === '/plaintext') {
    header('Content-Type: text/plain');
    echo plaintextGreeting();
} elseif ($route === '/fortunes') {
    fortunes(new PDO('sqlite:' . $path));
} elseif ($route === '/json') {
    header('Content-Type: application/json');
    echo json_encode(jsonGreeting());
} elseif (in_array($route, ['/db', '/queries', '/updates', '/cached-queries'], true)) {
    header('Content-Type: application/json');
    echo json_encode(worlds($route, $path));
} else {
    http_response_code(404);
}
