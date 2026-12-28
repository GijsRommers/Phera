<?php
declare(strict_types=1);

namespace Training\Shop;

use Training\Log\Journal;
use Training\Support\Words;

/** Tells people about their orders. */
final class Notices
{
    /** @var list<string> */
    public array $sent = [];

    public function __construct(private readonly Journal $journal) {}

    public function __invoke(string $event, Order $order): void
    {
        $this->journal->info('{event} for order {id}', ['event' => $event, 'id' => $order->id, 'state' => $order->state]);
    }

    public function confirm(string $event, Order $order): void
    {
        $customer = $order->customer;
        $words = [
            'en' => "Dear {name},\n\nThank you for your order of {total:money} on {day}.",
            'nl' => "Beste {name},\n\nBedankt voor uw bestelling van {total:money} op {day}.",
        ];
        $language = $customer->settings['language'] ?? 'en';
        $text = Words::fill($words[$language], ['name' => $customer->name, 'total' => $order->total, 'day' => $order->placed_at->say('j F', $language)]);
        $this->sent[] = implode("\r\n", ["To: {$customer->name} <{$customer->email}>", 'Subject: =?UTF-8?B?' . base64_encode("Order №{$order->id}") . '?=', '', quoted_printable_encode(wordwrap($text, 60))]);
    }
}
