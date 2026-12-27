<?php
declare(strict_types=1);

namespace Training;

final class Response
{
    /** @param array<string, string> $headers */
    public function __construct(public string $body, public int $status = 200, public array $headers = []) {}

    public static function json(mixed $data, int $status = 200): self
    {
        $body = json_encode($data, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        return new self($body, $status, ['content-type' => 'application/json']);
    }

    public function send(): void
    {
        http_response_code($this->status);
        foreach ($this->headers as $name => $value) {
            header(ucwords($name, '-') . ': ' . $value);
        }
        echo $this->body;
    }
}
