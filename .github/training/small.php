<?php
declare(strict_types=1);

final class RequestGuard { public function __destruct() {} }
$guard = new RequestGuard();
$items = [];
for ($i = 0; $i < 10; $i++) {
    $items[] = [
        'id' => $i,
        'label' => sprintf('item-%02d', $i),
        'ok' => preg_match('/^item-\d+$/', sprintf('item-%02d', $i)) === 1,
    ];
}
header('Content-Type: application/json');
echo json_encode(['status' => 'ok', 'count' => count($items), 'items' => $items]);
