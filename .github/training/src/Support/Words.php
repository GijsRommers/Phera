<?php
declare(strict_types=1);

namespace Training\Support;

/** Names and sentences: the string work that every application has somewhere. */
final class Words
{
    private const array ACCENTS = ['é' => 'e', 'è' => 'e', 'ê' => 'e', 'ö' => 'o', 'ü' => 'u', 'ß' => 'ss', 'ç' => 'c', 'ñ' => 'n'];
    private const array IRREGULAR = ['person' => 'people', 'child' => 'children', 'stock' => 'stock'];

    /** @var array<string, list<string>> */
    private static array $split = [];

    /**
     * The words of a name in any of the usual spellings.
     *
     * @return list<string>
     */
    public static function of(string $name): array
    {
        return self::$split[$name] ??= array_map(
            mb_strtolower(...),
            preg_split('/[\s_.\-]+|(?<=[\p{Ll}\d])(?=\p{Lu})/u', $name, flags: PREG_SPLIT_NO_EMPTY) ?: [],
        );
    }

    public static function pascal(string $name): string
    {
        $result = '';
        foreach (self::of($name) as $word) {
            $result .= ucfirst($word);
        }
        return $result;
    }

    public static function camel(string $name): string
    {
        return lcfirst(self::pascal($name));
    }

    public static function under(string $name, string $glue = '_'): string
    {
        return implode($glue, self::of($name));
    }

    public static function title(string $name): string
    {
        return mb_convert_case(implode(' ', self::of($name)), MB_CASE_TITLE, 'UTF-8');
    }

    /** The part of an address that stands for `$title`. */
    public static function address(string $title): string
    {
        $plain = strtr(mb_strtolower($title), self::ACCENTS);
        preg_match_all('/[a-z0-9]+/', str_replace('&', ' and ', $plain), $found);
        return implode('-', array_slice($found[0], 0, 10));
    }

    /** Whether a dotted name is the one of the rule, or one that its `*` stands for. */
    public static function covers(string $rule, string $name): bool
    {
        static $patterns = [];
        if (!str_contains($rule, '*')) {
            return $rule === $name;
        }
        $patterns[$rule] ??= '~^' . strtr(preg_quote($rule, '~'), ['\*' => '[^.]+']) . '$~D';
        return (bool) preg_match($patterns[$rule], $name);
    }

    public static function many(string $word, int $count): string
    {
        if ($count === 1) {
            return $word;
        }
        $last = substr($word, -1);
        return self::IRREGULAR[$word] ?? match (true) {
            $last === 'y' && strpbrk(substr($word, -2, 1), 'aeou') === false => substr_replace($word, 'ies', -1),
            in_array($last, ['s', 'x'], true), str_ends_with($word, 'ch') => "{$word}es",
            default => "{$word}s",
        };
    }

    /** At most `$width` columns of the text, cut between two words. */
    public static function shorten(string $text, int $width): string
    {
        $text = trim(preg_replace('/\s+/u', ' ', $text));
        if (mb_strwidth($text) <= $width) {
            return $text;
        }
        $cut = mb_strimwidth($text, 0, $width);
        $space = mb_strrpos($cut, ' ');
        return ($space === false ? $cut : mb_substr($cut, 0, $space)) . ' …';
    }

    /** `Hello {name}, you have {count}` with values, each by its own rule. */
    public static function fill(string $line, array $values): string
    {
        return preg_replace_callback(
            '/\{(?<name>\w+)(?::(?<rule>[a-z]+))?\}/',
            static function (array $match) use ($values): string {
                $value = $values[$match['name']] ?? $match[0];
                return match ($match['rule'] ?? null) {
                    'upper' => mb_strtoupper((string) $value),
                    'number' => number_format((float) $value, 0, ',', '.'),
                    'money' => sprintf('€ %.2F', $value),
                    default => (string) $value,
                };
            },
            $line,
        );
    }

    public static function token(int $bytes = 16): string
    {
        return rtrim(strtr(base64_encode(random_bytes($bytes)), '+/', '-_'), '=');
    }
}
