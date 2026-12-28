<?php
declare(strict_types=1);

namespace Training\Shop;

use Closure;
use ErrorException;
use Throwable;
use Training\Cache\Cache;
use Training\Container;
use Training\Http\AddHeaders;
use Training\Http\CheckMark;
use Training\Http\Input;
use Training\Http\KeepVisit;
use Training\Http\Output;
use Training\Http\Refused;
use Training\Http\Routes;
use Training\Http\Signer;
use Training\Log\Journal;
use Training\Orm\Connection;
use Training\Orm\Missing;
use Training\Orm\Record;
use Training\Support\Tree;
use Training\View\Compiler;
use Training\View\Views;

/** Puts the shop together, and one request through it. */
final class Kernel
{
    private readonly Container $container;
    private readonly Tree $settings;

    public function __construct(string $root)
    {
        $this->settings = Tree::fromDirectory("$root/config");
        $this->container = new Container();
        $settings = $this->settings;
        $services = [
            Tree::class => static fn(): Tree => $settings,
            Container::class => fn(): Container => $this->container,
            Connection::class => static fn(): Connection => new Connection($settings['paths/database']),
            Cache::class => static fn(): Cache => new Cache($settings['paths/storage']),
            Signer::class => static fn(): Signer => new Signer($settings['app/secret']),
            Journal::class => static fn(): Journal => new Journal('shop')->always(static function (array $entry): array {
                $entry['with']['memory'] = memory_get_usage() > 0;
                return $entry;
            }),
            Views::class => static fn(Container $container): Views => new Views($settings['paths/templates'], $settings['paths/storage'], $container->get(Compiler::class)),
            Signals::class => static function (Container $container) use ($settings): Signals {
                $signals = new Signals($container);
                foreach ($settings['app/listeners'] as $rule => $listeners) {
                    foreach ($listeners as $weight => $listener) {
                        $signals->on($rule, $listener, -$weight);
                    }
                }
                return $signals;
            },
            Notices::class => Notices::class,
            Stock::class => Stock::class,
            Routes::class => $this->routes(...),
        ];
        foreach ($services as $name => $make) {
            $this->container->singleton($name, $make);
        }
        Record::use($this->container->get(Connection::class));
    }

    /** Makes what every request needs, before there is one. */
    public function prepare(): void
    {
        foreach ([Routes::class, Signer::class, Views::class, Signals::class, Notices::class] as $service) {
            $this->container->get($service);
        }
        foreach ([Order::class, Line::class, Customer::class, Product::class] as $model) {
            $model::select()->take(1)->all();
        }
        $this->container->get(Connection::class)->rest();
    }

    private function routes(): Routes
    {
        $routes = new Routes();
        $routes->under('/shop', [AddHeaders::class, KeepVisit::class], static function (Routes $routes): void {
            $routes->get('/orders', [Pages::class, 'index'], 'order.index');
            $routes->get('/orders/new', [Pages::class, 'blank'], 'order.blank');
            $routes->get('/orders/{id:\d+}', [Pages::class, 'show'], 'order.show');
            $routes->get('/report', [Pages::class, 'report']);
            $routes->get('/planning', [Pages::class, 'planning']);
            $routes->under('/orders', [CheckMark::class], static function (Routes $routes): void {
                $routes->post('', [Pages::class, 'store'], 'order.store');
                $routes->patch('/{id:\d+}/state/{to=paid}', [Pages::class, 'move'], 'order.move');
            });
        });
        return $routes;
    }

    public function handle(Input $input): Output
    {
        set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
            return (error_reporting() & $level) !== 0 ? throw new ErrorException($message, 0, $level, $file, $line) : false;
        });
        try {
            [$route, $values] = $this->container->get(Routes::class)->find($input->method === 'HEAD' ? 'GET' : $input->method, $input->path);
            [$class, $method] = $route->action;
            $page = fn(Input $input): Output => $this->container->call([$this->container->get($class), $method], ['input' => $input] + $values);
            return $this->around($route->steps, $page)($input);
        } catch (Throwable $error) {
            return $this->problem($input, $error);
        } finally {
            restore_error_handler();
        }
    }

    private function around(array $steps, Closure $page): Closure
    {
        return array_reduce(
            array_reverse($steps),
            fn(Closure $next, string $step): Closure => fn(Input $input): Output => $this->container->get($step)->through($input, $next),
            $page,
        );
    }

    private function problem(Input $input, Throwable $error): Output
    {
        $status = match (true) {
            $error instanceof Refused => $error->status,
            $error instanceof Missing => 404,
            $error instanceof \JsonException, $error instanceof \InvalidArgumentException => 400,
            default => 500,
        };
        $causes = [];
        for ($cause = $error; $cause !== null; $cause = $cause->getPrevious()) {
            $causes[] = $cause;
        }
        $this->container->get(Journal::class)->error('{class}: {line}', ['class' => $error::class, 'line' => $error->getMessage(), 'error' => $error]);
        if ($input->preferred('accept', ['text/html', 'application/json']) === 'application/json') {
            return Output::json(['status' => $status, 'message' => $error->getMessage(), 'details' => $error instanceof Refused ? $error->details : [], 'causes' => count($causes), 'at' => explode("\n", $error->getTraceAsString())[0] !== ''], $status);
        }
        return Output::html($this->container->get(Views::class)->make('problem', ['status' => $status, 'title' => $error->getMessage(), 'causes' => $causes]), $status);
    }
}
