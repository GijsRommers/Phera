--TEST--
Static-style calls to DateTimeImmutable::format use a compatible current receiver
--FILE--
<?php
class FormattedDate extends DateTimeImmutable
{
    public function format(string $format): string
    {
        return 'override';
    }

    public function viaParent($format): string
    {
        return parent::format($format);
    }

    public function viaNamedClass(): string
    {
        return DateTimeImmutable::format('Y');
    }

    public function viaNamedArgument(): string
    {
        return parent::format(format: 'u');
    }
}

class ChildDate extends FormattedDate {}
class UnrelatedDateCaller
{
    public function format(): string
    {
        return DateTimeImmutable::format('Y');
    }
}

$date = new ChildDate('2026-07-14 08:09:10.123456 UTC');
echo $date->format('Y'), "\n";
echo $date->viaParent('Y-m-d H:i:s'), "\n";
echo $date->viaParent(123), "\n";
echo $date->viaNamedClass(), "\n";
echo $date->viaNamedArgument(), "\n";
try {
    (new UnrelatedDateCaller())->format();
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}
?>
--EXPECT--
override
2026-07-14 08:09:10
123
2026
123456
Non-static method DateTimeImmutable::format() cannot be called statically
