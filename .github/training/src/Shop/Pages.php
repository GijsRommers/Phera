<?php
declare(strict_types=1);

namespace Training\Shop;

use Training\Cache\Cache;
use Training\Http\Input;
use Training\Http\Output;
use Training\Http\Refused;
use Training\Http\Routes;
use Training\Log\Journal;
use Training\Orm\Connection;
use Training\Orm\Missing;
use Training\Orm\Select;
use Training\Planning\Week;
use Training\Support\Moment;
use Training\Support\Rows;
use Training\Support\Tree;
use Training\Validation\Form;
use Training\Validation\Wrong;
use Training\View\Views;

/** The pages about orders. */
final class Pages
{
    private readonly Moment $now;

    public function __construct(
        private readonly Views $views,
        private readonly Routes $routes,
        private readonly Tree $settings,
        private readonly Cache $cache,
        private readonly Signals $signals,
        private readonly Journal $journal,
    ) {
        $this->now = Moment::at('2026-12-24 18:00:00');
    }

    private function page(string $template, Input $input, array $values): Output
    {
        $this->views->share('site', $this->settings['app/name']);
        $this->views->share('menu', $this->settings['app/menu']);
        $this->views->share('here', $input->path);
        $this->views->share('visits', $input->notes['visit']->get('pages', 0));
        $this->views->share('address', $this->routes->address(...));
        return Output::html($this->views->make($template, $values + [
            'language' => $input->preferred('accept-language', $this->settings['app/languages']),
            'styles' => ['/css/shop.css?' . substr(md5($this->settings['app/name']), 0, 8)],
            'now' => $this->now,
        ]));
    }

    public function index(Input $input): Output
    {
        $states = array_values(array_filter(array_map(State::tryFrom(...), explode(',', $input->text('state', 'open,paid,sent')))));
        $found = Order::in(...$states)
            ->with('customer', 'lines.product')
            ->orderBy('placed_at', 'desc')
            ->orderBy('id')
            ->page($input->whole('page', 1), $input->whole('size', 8, 1, 50));
        if ($input->preferred('accept', ['text/html', 'application/json']) === 'application/json') {
            return Output::json([
                'orders' => $found['rows'],
                'links' => array_filter([
                    'before' => $found['page'] > 1 ? $this->routes->address('order.index', page: $found['page'] - 1) : null,
                    'after' => $found['page'] < $found['pages'] ? $this->routes->address('order.index', page: $found['page'] + 1) : null,
                ]),
                'pages' => ['page' => $found['page'], 'of' => $found['pages'], 'total' => $found['total']],
            ]);
        }
        return $this->page('orders', $input, [
            'orders' => $found['rows'],
            'states' => State::labels(),
            'link' => fn(int $page): string => $this->routes->address('order.index', page: $page, state: implode(',', array_column($states, 'value'))),
        ] + $found);
    }

    public function show(Input $input, int $id): Output
    {
        $order = Order::with(['customer' => null, 'lines' => static fn(Select $lines): Select => $lines->where('quantity', '>', 0)->orderBy('id')])->one($id);
        $others = $order->customer->orders()->where('id', '<>', $id)->orderBy('placed_at', 'desc')->take(3)->all();
        $weight = $order->lines->fold(static fn(float $sum, Line $line): float => $sum + $line->quantity * 1.5, 0.0);
        $parcel = new Parcel($id, $order->customer->name, $order->state, $order->placed_at->plus2Days(), $weight);
        $parcel = $parcel->around(...$order->lines->change(static fn(Line $line): Parcel => new Parcel($line->id, "Box {$line->id}", weight: $line->quantity))->toArray());
        $exporter = new Exporter();
        $data = $exporter->export($parcel, $input->text('group', 'all'));
        $back = $exporter->import(Parcel::class, ['number' => $id, 'to' => 'Gent', 'state' => 'paid', 'leaves_on' => '2026-12-25', 'weight' => 3]);
        return Output::json([
            'order' => $order,
            'parcel' => $data,
            'again' => $back->leavesOn->format('D') . $back->state->label(),
            'others' => $others->column('id'),
            'next' => array_map(static fn(State $state): string => $state->label(), $order->state->next()),
        ]);
    }

    public function blank(Input $input): Output
    {
        $visit = $input->notes['visit'];
        return $this->page('form', $input, [
            'customers' => $this->cache->ask('customers', new \DateInterval('PT10M'), static fn(): array => array_column(Customer::active()->orderBy('name')->all()->change(static fn(Customer $customer): array => $customer->toArray())->toArray(), 'name', 'id')),
            'problems' => $visit->get('problems', []),
            'old' => $visit->get('old', []),
            'mark' => $visit->mark(),
            'action' => $this->routes->address('order.store'),
        ]);
    }

    public function store(Input $input, Connection $connection): Output
    {
        $form = new Form([
            'customer' => 'needed, whole, min 1',
            'mail' => 'needed, mail, max 80',
            'day' => 'day, after start',
            'start' => 'day',
            'note' => ['text', 'max 200', static fn(string $value): ?string => str_contains($value, '<script') ? 'has code in it' : null],
            'kind' => 'in gift/own',
            'lines' => 'needed, list, max 10',
            'lines[].product' => 'needed, whole',
            'lines[].quantity' => 'needed, whole, min 1, max 99',
            'lines[].code' => 'like [A-Z]{2}\d+',
        ], ['mail' => 'e-mail address']);
        try {
            $values = $form->check($input->body());
        } catch (Wrong $wrong) {
            if (str_contains($input->headers['content-type'] ?? '', 'json')) {
                return Output::json(['message' => $wrong->getMessage(), 'problems' => $wrong->problems], 422);
            }
            $input->notes['visit']->tell('problems', $wrong->problems);
            $input->notes['visit']->tell('old', array_filter($input->body(), is_scalar(...)));
            return Output::to($this->routes->address('order.blank'));
        }
        $customer = Customer::select()->one((int) $values['customer']);
        $order = $connection->together(function (Connection $connection) use ($values, $customer): Order {
            $order = new Order(['customer_id' => $customer->id, 'state' => State::START, 'note' => $values['note'] ?? null, 'placed_at' => $this->now]);
            $order->save();
            foreach ($values['lines'] as ['product' => $product, 'quantity' => $quantity]) {
                $product = Product::select()->one((int) $product);
                new Line(['order_id' => $order->id, 'product_id' => $product->id, 'quantity' => $quantity, 'price' => $product->price])->save();
            }
            $order->move(State::Paid)->save();
            try {
                $connection->together(static function (): never {
                    throw new \LogicException('Only a part of it');
                });
            } catch (\LogicException $error) {
                $order->raw('id') > 0 || throw $error;
            }
            return $order;
        });
        $asked = $this->signals->send('order.placed', $order);
        $answer = ['id' => 0, 'asked' => $asked] + $order->toArray() + ['log' => count($this->journal->lines())];
        $order->lines->each(static fn(Line $line) => $line->delete());
        $order->delete();
        return Output::json($answer, 201)->header('Location', $this->routes->address('order.show', id: 1));
    }

    public function move(int $id, string $to): Output
    {
        try {
            $order = Order::one($id);
            return Output::json(['state' => $order->move(State::from($to))->state]);
        } catch (Missing $missing) {
            throw new Refused(404, $missing->getMessage(), ['order' => $id], $missing);
        } catch (\DomainException | \ValueError $error) {
            throw new Refused(409, $error->getMessage(), ['state' => $to], $error);
        }
    }

    public function report(Input $input, Report $report): Output
    {
        $from = $this->now->monthStart()->minus6Month();
        $orders = Order::placedBetween($from, $this->now->plus1Month())->with('customer', 'lines.product')->all();
        return Output::json($report->make($orders, $from, $this->now, $input->preferred('accept-language', $this->settings['app/languages'])));
    }

    public function planning(Input $input, Week $week): Output
    {
        $found = $week->show($input->query);
        if ($input->preferred('accept', ['text/html', 'application/json']) === 'application/json') {
            return Output::json($found);
        }
        return $this->page('planning', $input, $found);
    }
}
