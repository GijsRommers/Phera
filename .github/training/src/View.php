<?php
declare(strict_types=1);

namespace Training;

final class View
{
    public function render(string $title, array $data): string
    {
        extract($data, EXTR_SKIP);
        ob_start();
        try {
            require dirname(__DIR__) . '/article.phtml';
            return trim((string) ob_get_contents());
        } finally {
            ob_end_clean();
        }
    }

    public function escape(string|float|int $text): string
    {
        return htmlspecialchars((string) $text, ENT_QUOTES | ENT_SUBSTITUTE);
    }
}
