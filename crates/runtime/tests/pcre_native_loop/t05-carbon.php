<?php
// The shape of Carbon::isoFormat(): a bound closure over the tokens of a
// format, many dates in a row.
class Date
{
    private array $parts;

    public function __construct(int $seed)
    {
        $this->parts = [
            'YYYY' => sprintf('%04d', 2000 + $seed % 30),
            'MM' => sprintf('%02d', 1 + $seed % 12),
            'DD' => sprintf('%02d', 1 + $seed % 28),
            'HH' => sprintf('%02d', $seed % 24),
            'mm' => sprintf('%02d', $seed % 60),
            'ss' => sprintf('%02d', ($seed * 7) % 60),
            'SSSSSS' => sprintf('%06d', ($seed * 7919) % 1000000),
        ];
    }

    public function isoFormat(string $format): string
    {
        return preg_replace_callback(
            '/\[([^\]]*)\]|(Mo|MM?M?M?|Do|DDDo|DD?D?D?|ddd?d?|do?|w[o|w]?|W[o|W]?|Qo?|YYYYYY|YYYYY|YYYY|YY?|gg(ggg?)?|GG(GGG?)?|a|A|hh?|HH?|kk?|mm?|ss?|S{1,9}|x|X|zz?|ZZ?)/',
            function (array $match): string {
                [$code] = $match;
                if (str_starts_with($code, '[')) {
                    return substr($code, 1, -1);
                }
                return $this->parts[$code] ?? $code;
            },
            $format,
        );
    }
}

$out = '';
for ($i = 0; $i < 300; $i++) {
    $out .= (new Date($i))->isoFormat('YYYY-MM-DD[T]HH:mm:ss.SSSSSS[Z]') . "\n";
}
echo md5($out), "\n", substr($out, 0, 200);
