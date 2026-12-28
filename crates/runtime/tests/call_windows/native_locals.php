<?php
// The called class still selects the result, even when the native method
// and its arguments come from an inherited method.
class Clock extends DateTimeImmutable {
    public static function parse($pattern, $text) {
        $date = parent::createFromFormat($pattern, $text);
        $errors = parent::getLastErrors();
        echo $date ? get_class($date) : 'false', ' ', $errors['error_count'] ?? 0, "\n";
        return $date;
    }
    public function format(string $format): string { return 'overridden'; }
    public function render($format) {
        $text = parent::format($format);
        return [$text, parent::getOffset(), $this->format($format)];
    }
    public function named($format) { return parent::format(format: $format); }
    public function reversed($text, $format) {
        return parent::createFromFormat($format, $text);
    }
    public function aliased(&$format) { return parent::format($format); }
}
class Watch extends Clock {}
class Pattern {
    public function __toString() {
        echo "converted\n";
        return 'Y-m-d';
    }
    public function __destruct() { echo "released\n"; }
}
date_default_timezone_set('Europe/Brussels');
foreach ([Clock::class, Watch::class, Clock::class] as $class) {
    $class::parse('!Y-m-d', 'bad');
    $date = $class::parse('!Y-m-d H:i:s', '2026-03-29 03:15:00');
    echo implode(' ', $date->render('c')), "\n";
    echo implode(' ', $date->render(new Pattern)), "\n";
    $format = 'H:i';
    echo $date->aliased($format), ' ', $date->named('T'), "\n";
    echo $date->reversed('1999-02-01', '!Y-m-d')->named('c'), "\n";
    try { $date->render([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    try { $class::parse('Y', "1\0"); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
}
