<?php
final class Small
{
    private array $items = ['key' => 1];
    private int $number = 7;

    public function getter() {
        return $this->number;
    }
    public function literal() {
        return 'text';
    }
    public function given($value) {
        return $value;
    }
    public function has($key) {
        return isset($this->items[$key]);
    }
    public static function zero() {
        return 0;
    }
    public static function twice(int $value) {
        return $value * 2;
    }
}
function increment(int $value) {
    return $value + 1;
}
$small = new Small;
$add = function ($value) {
    return $value + 3;
};
for ($round = 0; $round < 2; $round++) {
    $results = [
        $small->getter(), $small->literal(), $small->given(5), $small->has('key'),
        Small::zero(), Small::twice($round), increment($round), $add($round),
    ];
}
echo json_encode($results), "\n";
