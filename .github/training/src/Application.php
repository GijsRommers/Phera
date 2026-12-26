<?php
declare(strict_types=1);

namespace Training;

use PDO;
use Throwable;

final class Application
{
    private Container $container;
    /** @var list<array{string, string, array{class-string, string}}> */
    private array $routes = [];
    /** @var list<class-string<Middleware>> */
    private array $middleware = [TimingMiddleware::class, LocaleMiddleware::class];

    public function __construct()
    {
        $this->container = new Container();
        $this->container->singleton(PDO::class, static fn(): PDO => Database::open());
        $this->container->singleton(Events::class, static fn(): Events => new Events());
        $this->container->bind(Clock::class, SystemClock::class);
        $this->routes = [
            ['GET', '#^/articles$#', [ArticleController::class, 'index']],
            ['GET', '#^/articles/(?<id>\d+)$#', [ArticleController::class, 'show']],
            ['GET', '#^/catalog$#', [ArticleController::class, 'catalog']],
            ['GET', '#^/page/(?<slug>[a-z-]+)$#', [ArticleController::class, 'page']],
        ];
    }

    public function handle(string $method, string $path, array $query): Response
    {
        $request = new Request($method, $path, $query);
        $next = fn(Request $request): Response => $this->dispatch($request);
        foreach (array_reverse($this->middleware) as $class) {
            $layer = $this->container->get($class);
            $next = static fn(Request $request): Response => $layer->process($request, $next);
        }
        try {
            return $next($request);
        } catch (NotFound $error) {
            return Response::json(['error' => $error->getMessage()], 404);
        } catch (Throwable $error) {
            return Response::json(['error' => $error::class, 'line' => $error->getLine()], 500);
        }
    }

    private function dispatch(Request $request): Response
    {
        foreach ($this->routes as [$method, $pattern, [$class, $action]]) {
            if ($method === $request->method && preg_match($pattern, $request->path, $match)) {
                $named = array_filter($match, is_string(...), ARRAY_FILTER_USE_KEY);
                return $this->container->call([$this->container->get($class), $action], ['request' => $request] + $named);
            }
        }
        throw new NotFound("No route for {$request->path}");
    }
}
