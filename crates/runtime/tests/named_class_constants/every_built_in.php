<?php
// Every constant of every built-in class, written in the code and read by name.
$classes = array_merge(get_declared_classes(), get_declared_interfaces());
$warnings = 0;
set_error_handler(function () use (&$warnings) { $warnings++; return true; });
$same = fn($a, $b) => $a === $b || is_float($a) && is_nan($a) && is_float($b) && is_nan($b);
$count = 0;
foreach ($classes as $class) {
    if (str_contains($class, '@')) continue;
    foreach ((new ReflectionClass($class))->getReflectionConstants() as $constant) {
        if (!$constant->isPublic()) continue;
        $name = $constant->getName();
        $warnings = 0;
        $value = constant("$class::$name");
        $expected = $warnings;
        foreach (["return \\$class::$name;", 'return \\' . strtoupper($class) . "::$name;"] as $code) {
            $warnings = 0;
            if (!$same(eval($code), $value)) echo "$class::$name differs\n";
            if ($warnings !== $expected) echo "$class::$name warns $warnings times\n";
        }
        $count++;
    }
}
echo $count > 100 ? "many\n" : "few\n";
set_error_handler(function ($no, $text) { echo "[$no $text] "; return true; });
foreach (['PDO::fetch_assoc', 'PDO::NOPE', 'pdo::FETCH_ASSOC', 'Nope::X', 'DateTime::ATOM', 'DateTimeImmutable::RFC7231', 'Pdo\Sqlite::FETCH_NUM', 'PDO::MYSQL_ATTR_INIT_COMMAND', 'RoundingMode::HalfEven', 'RoundingMode::NOPE', 'PDO::class', 'pdo::CLASS'] as $e) {
    try { var_dump(eval("return $e;")); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
}
