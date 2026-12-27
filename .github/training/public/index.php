<?php
declare(strict_types=1);

// Front controller of the training project: a small web application written
// for this purpose, with the parts most PHP applications have.

spl_autoload_register(static function (string $class): void {
    $prefix = 'Training\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
    }
});

$path = parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH);
if ($path === '/small') {
    require dirname(__DIR__) . '/small.php';
} elseif ($path === '/general') {
    require dirname(__DIR__) . '/general.php';
} else {
    (new Training\Application())->handle($_SERVER['REQUEST_METHOD'], $path, $_GET)->send();
}
