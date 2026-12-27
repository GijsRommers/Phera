<?php
declare(strict_types=1);

// The shop with its services kept: a worker puts them together once, and each
// request starts as a copy of what is there at Phera\snapshot().

spl_autoload_register(static function (string $class): void {
    $prefix = 'Training\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
    }
});
require_once dirname(__DIR__) . '/theme/functions.php';

$kernel = new Training\Shop\Kernel(dirname(__DIR__));
$kernel->prepare();
Phera\snapshot();
$kernel->handle(Training\Http\Input::fromGlobals())->send();
