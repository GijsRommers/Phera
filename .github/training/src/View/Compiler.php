<?php
declare(strict_types=1);

namespace Training\View;

/**
 * Templates in PHP files: `{{ $x }}` escaped, `{! $x !}` as it is, and tags such
 * as `{% each $rows as $row %}` … `{% end %}`.
 */
final class Compiler
{
    /** @var list<string> */
    private array $open = [];

    public function compile(string $source): string
    {
        $this->open = [];
        $kept = [];
        $source = preg_replace_callback('/\{#.*?#\}/s', static fn(): string => '', $source);
        $source = preg_replace_callback('/@(\{\{.*?\}\})/s', static function (array $match) use (&$kept): string {
            $kept[] = $match[1];
            return "\x01" . (count($kept) - 1) . "\x01";
        }, $source);
        $result = '';
        foreach (preg_split('/(\{\{.+?\}\}|\{!.+?!\}|\{%.+?%\}\n?)/s', $source, -1, PREG_SPLIT_DELIM_CAPTURE) as $piece) {
            $result .= match (substr($piece, 0, 2)) {
                '{{' => '<?= $this->escape(' . $this->piped(trim(substr($piece, 2, -2))) . ') ?>' . (str_ends_with($piece, "\n") ? "\n" : ''),
                '{!' => '<?= ' . $this->piped(trim(substr($piece, 2, -2))) . ' ?>',
                '{%' => $this->tag(trim(substr(rtrim($piece), 2, -2))),
                default => $piece,
            };
        }
        if ($this->open !== []) {
            throw new \ParseError(sprintf('%s is never ended', end($this->open)));
        }
        return preg_replace_callback('/\x01(\d+)\x01/', static fn(array $match): string => $kept[(int) $match[1]], $result);
    }

    /** `$price | money | trim` */
    private function piped(string $expression): string
    {
        $parts = preg_split('/\s*(?<!\|)\|(?!\|)\s*(?=[a-z]\w*(?:\([^|]*\))?(?:\s*\||$))/', $expression);
        $result = array_shift($parts);
        foreach ($parts as $part) {
            [$name, $arguments] = sscanf($part, '%[a-z_A-Z](%[^)])') + [1 => null];
            $result = "\$this->filter('$name', $result" . ($arguments === null ? '' : ", $arguments") . ')';
        }
        return $result;
    }

    private function tag(string $tag): string
    {
        [$name, $rest] = explode(' ', $tag, 2) + [1 => ''];
        switch ($name) {
            case 'if':
                $this->open[] = 'if';
                return "<?php if ($rest): ?>";
            case 'elseif':
                return "<?php elseif ($rest): ?>";
            case 'else':
                return end($this->open) === 'each' ? '<?php endforeach; if (!$loop->count): ?>' : '<?php else: ?>';
            case 'each':
                $this->open[] = 'each';
                [$list, $variables] = explode(' as ', $rest, 2);
                return "<?php \$loop = \$this->loop($list, \$loop ?? null); foreach (\$loop as $variables): ?>";
            case 'block':
                $this->open[] = 'block';
                return "<?php \$this->start('$rest'); ?>";
            case 'inside':
                return "<?php \$this->inside('$rest'); ?>";
            case 'show':
                return "<?= \$this->block('$rest') ?>";
            case 'part':
                [$part, $values] = explode(' ', $rest, 2) + [1 => '[]'];
                return "<?= \$this->part('$part', $values + get_defined_vars()) ?>";
            case 'set':
                return "<?php $rest; ?>";
            case 'end':
                return match (array_pop($this->open)) {
                    'if' => '<?php endif; ?>',
                    'each' => '<?php endforeach; $loop = $loop->outer; ?>',
                    'block' => '<?php $this->stop(); ?>',
                    null => throw new \ParseError('Nothing to end'),
                };
        }
        throw new \ParseError("No such tag: $name");
    }
}
