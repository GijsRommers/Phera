<?php
return [
    'cookie' => ['name' => 'training', 'minutes' => 120],
    'headers' => [
        'X-Content-Type-Options' => 'nosniff',
        'Referrer-Policy' => 'same-origin',
        'Cache-Control' => ['private', 'max-age=0'],
        'Content-Security-Policy' => implode('; ', ["default-src 'self'", "img-src 'self' data:"]),
    ],
];
