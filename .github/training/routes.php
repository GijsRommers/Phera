<?php

use Phera\Http\Request;
use Phera\Http\Response;
use Phera\Http\Router;

$router = new Router();
$router->get('/plaintext', static fn(): Response => Response::text('Hello, World!'));
$router->get('/json', static fn(): Response => Response::json(['message' => 'Hello, World!']));
$router->get('/users/{id}', static function (Request $request): Response {
    return Response::json(['id' => (int) $request->param('id')]);
});

return $router;
