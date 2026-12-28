<?php
return [
    'name' => 'Training & Co',
    'language' => 'en',
    'languages' => ['en', 'nl'],
    'secret' => getenv('TRAINING_SECRET') ?: 'not a secret at all',
    'menu' => ['Orders' => '/shop/orders', 'New order' => '/shop/orders/new', 'Report' => '/shop/report', 'Journal' => '/theme'],
    'listeners' => [
        'order.*' => [Training\Shop\Notices::class],
        'order.placed' => [[Training\Shop\Notices::class, 'confirm'], [Training\Shop\Stock::class, 'reserve']],
    ],
];
