<?php
// The CLI oracle gets exactly the fields sent over HTTP to a frozen worker.
final class Service {
    public static self $instance;
    public static array $events = ['start'];
    public array $nested = [['boot']];

    public function __destruct() {
        echo 'destroy ', json_encode($this->nested), "\n";
    }
}

Service::$instance = new Service;
$items = &Service::$instance->nested[0];
$alias = &$items;
$stream = fopen(__FILE__, 'rb');
fseek($stream, 2);
ini_set('precision', '10');
set_error_handler(function ($level, $message) {
    echo "boot error $message\n";
    return true;
});
set_exception_handler(function ($error) {
    echo "boot exception ", $error->getMessage(), "\n";
});
register_shutdown_function(function () {
    echo "shutdown ", json_encode(Service::$events), "\n";
});

if (function_exists('Phera\snapshot')) {
    file_put_contents(__DIR__ . "/boots", "x", FILE_APPEND);
    Phera\snapshot();
} elseif ($argv[1] !== 'clean') {
    $id = $argv[1];
    $_GET['q'] = "query-$id";
    $_SERVER['HTTP_X_CASE'] = $id;
    $_POST['body'] = "post-$id";
    $_COOKIE['test'] = "cookie-$id";
}

function inputs() {
    return [$_SERVER['HTTP_X_CASE'] ?? null, $_GET['q'] ?? null,
        $_POST['body'] ?? null, $_COOKIE['test'] ?? null];
}

$id = $_SERVER['HTTP_X_CASE'] ?? 'clean';
if ($id !== 'clean') {
    header("X-Changed: $id");
    ob_start();
}
echo json_encode([inputs(), Service::$events, $alias, ini_get('precision'), ftell($stream)]), "\n";
if ($id !== 'clean') {
    Service::$events[] = $id;
    $GLOBALS['alias'][] = $id;
    Service::$instance->nested[0][] = "instance-$id";
    $_SERVER['HTTP_X_CASE'] = $_GET['q'] = $_POST['body'] = $_COOKIE['test'] = "changed-$id";
    ini_set('precision', $id === 'red' ? '4' : '5');
    fseek($stream, $id === 'red' ? 1 : 3);
    set_error_handler(function ($level, $message) use ($id) {
        echo "$id error $message\n";
        return true;
    });
    set_exception_handler(function ($error) use ($id) {
        echo "$id exception ", $error->getMessage(), "\n";
    });
}
usleep(10000); // Other requests run after our writes and before the observations.
echo json_encode([inputs(), $items, $alias, ini_get('precision'), ftell($stream), fread($stream, 2)]), "\n";
if ($id !== 'clean') {
    fclose($stream);
}
trigger_error('probe');
throw new Exception('probe');
