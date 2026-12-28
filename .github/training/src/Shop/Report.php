<?php
declare(strict_types=1);

namespace Training\Shop;

use ArrayObject;
use CallbackFilterIterator;
use LimitIterator;
use SplFixedArray;
use SplPriorityQueue;
use Training\Support\Flow;
use Training\Support\Moment;
use Training\Support\Rows;
use Training\Support\Words;

/** Sums, tables and texts about many orders. */
final class Report
{
    /** @param Rows<Order> $orders */
    public function make(Rows $orders, Moment $from, Moment $to, string $language): array
    {
        Rows::add('median', function (string $field): int|float {
            $values = $this->column($field);
            sort($values, SORT_NUMERIC);
            $middle = intdiv(count($values), 2);
            return count($values) === 0 ? 0 : (count($values) % 2 === 1 ? $values[$middle] : ($values[$middle - 1] + $values[$middle]) / 2);
        });
        Rows::add('zeros', static fn(int $count): static => new static(array_fill(1, $count, 0)));
        $months = [];
        foreach ($from->until($to, 'P1M') as $month) {
            $months[$month->format('Y-m')] = ['name' => $month->say('F', $language), 'orders' => 0, 'amount' => 0.0];
        }
        $cities = [];
        foreach ($orders as $order) {
            $key = $order->placed_at->format('Y-m');
            if (isset($months[$key])) {
                $months[$key]['orders']++;
                $months[$key]['amount'] += $order->total;
            }
            $cities[$order->customer->city][$order->state->value] ??= 0;
            $cities[$order->customer->city][$order->state->value] += $order->total;
        }
        ksort($cities, SORT_LOCALE_STRING);
        array_walk($cities, static function (array &$states, string $city): void {
            arsort($states);
            $states = [mb_strtoupper(mb_substr($city, 0, 3)) => array_map(static fn(float $sum): string => number_format($sum, 2), $states)];
        });
        $best = new SplPriorityQueue();
        $best->setExtractFlags(SplPriorityQueue::EXTR_BOTH);
        foreach ($orders->by(static fn(Order $order): int => $order->customer_id) as $customer => $theirs) {
            $best->insert($customer, $theirs->total('total'));
        }
        $top = [];
        while (count($top) < 3 && !$best->isEmpty()) {
            ['data' => $customer, 'priority' => $sum] = $best->extract();
            $top[] = sprintf('%02d: %8.2f', $customer, $sum);
        }
        $lines = Flow::from($orders)->map(static fn(Order $order): array => [$order->id, $order->customer->name, $order->placed_at->format('d/m/y'), $order->total, $order->placed_at->isWorkday()]);
        $workdays = new CallbackFilterIterator(new \IteratorIterator($lines), static fn(array $line): bool => $line[4]);
        $table = '';
        foreach (new LimitIterator($workdays, 0, 12) as $line) {
            $table .= vsprintf("%-4d %-24.24s %s %9.2f\n", $line);
        }
        return [
            'months' => $months,
            'cities' => $cities,
            'top' => $top,
            'table' => explode("\n", rtrim($table)),
            'csv' => $this->csv($lines->take(10)),
            'median' => $orders->median('total'),
            'zeros' => count(Rows::zeros(4)),
            'words' => $this->words($orders),
            'products' => $orders->fold(static fn(Rows $all, Order $order): Rows => $all->plus($order->lines), new Rows())->change(static fn(Line $line): array => ['name' => $line->product->name, 'sold' => $line->quantity])->ordered('-sold', 'name')->toArray()[0] ?? null,
            'numbers' => $this->numbers(),
        ];
    }

    private function csv(iterable $lines): string
    {
        $file = fopen('php://temp', 'r+');
        fputcsv($file, ['id', 'name', 'day', 'total', 'workday'], ',', '"', '');
        foreach ($lines as $line) {
            fputcsv($file, array_map(static fn(mixed $cell): string => is_bool($cell) ? ($cell ? 'yes' : 'no') : (string) $cell, $line), ',', '"', '');
        }
        rewind($file);
        $header = fgetcsv($file, null, ',', '"', '');
        $sum = 0;
        while (($line = fgetcsv($file, null, ',', '"', '')) !== false) {
            $sum += (float) array_combine($header, $line)['total'];
        }
        rewind($file);
        return md5(stream_get_contents($file)) . round($sum);
    }

    /** @return array<string, int> */
    private function words(Rows $orders): array
    {
        $text = implode(' ', array_filter($orders->column('note')));
        $counts = array_count_values(array_map(strtolower(...), str_word_count(strip_tags($text), 1)));
        uksort($counts, static fn(string $a, string $b): int => $counts[$b] <=> $counts[$a] ?: strcmp($a, $b));
        return array_slice($counts, 0, 5);
    }

    private function numbers(): array
    {
        $squares = new SplFixedArray(12);
        for ($i = 0; $i < 12; $i++) {
            $squares[$i] = $i ** 2;
        }
        $object = new ArrayObject(['b' => 1, 'a' => 2]);
        $object->ksort();
        $hash = 5381;
        foreach (str_split('checksum of the report') as $char) {
            $hash = (($hash << 5) + $hash + ord($char)) & 0xFFFFFFFF;
        }
        $odd = [];
        foreach (Flow::numbers(1, 2)->filter(static fn(int $number): bool => $number % 3 !== 0)->take(5) as $number) {
            $odd[] = $number;
        }
        return ['squares' => array_sum($squares->toArray()), 'object' => $object->getArrayCopy(), 'hash' => dechex($hash), 'odd' => $odd, 'chunks' => iterator_count(Flow::from(range(1, 10))->chunks(3)->getIterator()), 'title' => Words::title('report_of-theYear')];
    }
}
