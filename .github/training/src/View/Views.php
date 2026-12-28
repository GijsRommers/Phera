<?php
declare(strict_types=1);

namespace Training\View;

use Closure;
use Stringable;
use Throwable;
use Training\Support\Words;

/** Makes pages of templates, each compiled once. */
final class Views
{
    /** @var array<string, string> */
    private array $files = [];
    /** @var array<string, mixed> */
    private array $shared = [];
    /** @var array<string, Closure> */
    private array $filters = [];
    /** @var array<string, string> */
    private array $blocks = [];
    /** @var list<string> */
    private array $starting = [];
    private ?string $outer = null;

    public function __construct(private readonly string $directory, private readonly string $storage, private readonly Compiler $compiler)
    {
        $this->filters = [
            'upper' => mb_strtoupper(...),
            'money' => static fn(int|float $amount, string $sign = '€'): string => $sign . ' ' . number_format($amount, 2, ',', '.'),
            'short' => Words::shorten(...),
            'join' => static fn(iterable $values, string $glue = ', '): string => implode($glue, is_array($values) ? $values : iterator_to_array($values, false)),
            'day' => static fn(\DateTimeInterface $day, string $format = 'j F Y'): string => $day->format($format),
            'json' => static fn(mixed $value): string => json_encode($value, JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_AMP | JSON_HEX_QUOT),
        ];
    }

    public function share(string $name, mixed $value): void
    {
        $this->shared[$name] = $value;
    }

    public function make(string $template, array $values = []): string
    {
        $this->blocks = [];
        $this->outer = null;
        $body = $this->part($template, $values);
        while ($this->outer !== null) {
            $outer = $this->outer;
            $this->outer = null;
            $this->blocks['body'] ??= $body;
            $body = $this->part($outer, $values);
        }
        return $body;
    }

    private function file(string $template): string
    {
        if (isset($this->files[$template])) {
            return $this->files[$template];
        }
        $source = $this->directory . '/' . strtr($template, '.', '/') . '.html';
        $compiled = $this->storage . '/view-' . hash('xxh128', $source) . '.php';
        if (!is_file($compiled) || filemtime($compiled) < filemtime($source)) {
            $code = $this->compiler->compile((string) file_get_contents($source));
            $temporary = $compiled . '.' . bin2hex(random_bytes(4));
            file_put_contents($temporary, $code);
            rename($temporary, $compiled);
        }
        return $this->files[$template] = $compiled;
    }

    private function part(string $template, array $values): string
    {
        $level = ob_get_level();
        ob_start();
        try {
            (function (string $__file, array $__values): void {
                extract($__values, EXTR_SKIP);
                include $__file;
            })->call($this, $this->file($template), $values + $this->shared);
            return (string) ob_get_clean();
        } catch (Throwable $error) {
            while (ob_get_level() > $level) {
                ob_end_clean();
            }
            throw $error;
        }
    }

    private function inside(string $template): void
    {
        $this->outer = $template;
    }

    private function start(string $block): void
    {
        $this->starting[] = $block;
        ob_start();
    }

    private function stop(): void
    {
        $block = array_pop($this->starting);
        $this->blocks[$block] ??= (string) ob_get_clean();
    }

    private function block(string $name): string
    {
        return $this->blocks[$name] ?? '';
    }

    private function loop(iterable $list, ?Loop $outer): Loop
    {
        return new Loop($list, $outer);
    }

    private function filter(string $name, mixed $value, mixed ...$arguments): mixed
    {
        return ($this->filters[$name] ?? $name)($value, ...$arguments);
    }

    private function escape(string|int|float|bool|null|Stringable $value): string
    {
        return is_int($value) || is_float($value) ? (string) $value : htmlspecialchars((string) $value, ENT_QUOTES | ENT_SUBSTITUTE | ENT_HTML5, 'UTF-8');
    }
}
