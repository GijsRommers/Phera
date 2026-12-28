<?php
declare(strict_types=1);

namespace Training\Orm;

/** What is in the shop: the same rows every time. */
final class Seed
{
    private const array CITIES = ['Gent', 'Brugge', 'Liège', 'Köln', 'Málaga'];
    private const array GOODS = ['Coffee mug', 'Desk lamp', 'Notebook', 'Garden chair', 'Wool scarf', 'Bicycle bell', 'Tea towel', 'Wall clock'];

    public static function fill(Connection $connection): void
    {
        $connection->script(<<<'SQL'
            create table customers (id integer primary key, name text not null, email text unique, city text, active integer, settings text, born text);
            create table products (id integer primary key, name text not null, price integer not null, stock integer, labels text, added_at text);
            create table orders (id integer primary key, customer_id integer references customers(id), state text, note text, placed_at text, changed_at text);
            create table lines (id integer primary key, order_id integer references orders(id), product_id integer references products(id), quantity integer, price integer);
            create index orders_state on orders (state, placed_at);
            create index lines_order on lines (order_id);
            SQL);
        $connection->together(static function (Connection $connection): void {
            for ($id = 1; $id <= 24; $id++) {
                $connection->run('insert into customers values (?, ?, ?, ?, ?, ?, ?)', [
                    $id, "Customer $id " . ($id % 4 === 0 ? 'Müller' : 'Peeters'), "customer$id@example.org", self::CITIES[$id % 5],
                    $id % 6 !== 0, json_encode(['language' => $id % 2 === 0 ? 'nl' : 'en', 'mail' => ['news' => $id % 3 === 0, 'offers' => true]]),
                    sprintf('19%02d-%02d-%02d', 60 + $id, 1 + $id % 12, 1 + $id),
                ]);
            }
            for ($id = 1; $id <= 40; $id++) {
                $connection->run('insert into products values (?, ?, ?, ?, ?, ?)', [
                    $id, self::GOODS[$id % 8] . " No. $id", 250 + $id * 135, $id * 7 % 50, implode(',', array_slice(['new', 'sale', 'eco', 'gift'], $id % 4)),
                    sprintf('2026-%02d-%02d 09:%02d:00', 1 + $id % 12, 1 + $id % 27, $id),
                ]);
            }
            $line = 0;
            for ($id = 1; $id <= 60; $id++) {
                $placed = sprintf('2026-%02d-%02d %02d:15:00', 1 + $id % 12, 1 + $id % 28, $id % 24);
                $connection->run('insert into orders values (?, ?, ?, ?, ?, ?)', [$id, 1 + $id * 7 % 24, ['open', 'paid', 'sent', 'closed'][$id % 4], $id % 5 === 0 ? "Please *ring* <twice> at no. $id & wait" : null, $placed, $placed]);
                for ($number = 0; $number <= $id % 4; $number++) {
                    $product = 1 + ($id * 3 + $number * 11) % 40;
                    $connection->run('insert into lines values (?, ?, ?, ?, ?)', [++$line, $id, $product, 1 + $number, 250 + $product * 135]);
                }
            }
        });
    }
}
