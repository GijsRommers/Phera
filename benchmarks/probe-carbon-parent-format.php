<?php
// Carbon's rawFormat() selects the native parent implementation.
class ProbeCarbonDate extends DateTimeImmutable
{
    public function rawFormat(string $format): string
    {
        return parent::format($format);
    }
}

function runParentFormatProbe(): int
{
    $date = new ProbeCarbonDate('2026-07-14 08:09:10.123456 America/New_York');
    $formats = ['Y', 'm', 'd', 'H', 'i', 's', 'u', 'Y-m-d\TH:i:s.uP'];
    $length = 0;
    for ($i = 0; $i < 32500; $i++) {
        foreach ($formats as $format) {
            $length += strlen($date->rawFormat($format));
        }
    }
    return $length;
}

echo runParentFormatProbe(), "\n";
