<?php
declare(strict_types=1);

namespace Training\Http;

/** What a request brings, read from the globals of PHP once. */
final class Input
{
    /** @var array<string, string> */
    public readonly array $headers;
    /** @var array<string, mixed> What the steps before the page found out. */
    public array $notes = [];
    private ?array $body = null;

    public function __construct(
        public readonly string $method,
        public readonly string $path,
        public readonly array $query,
        private readonly array $post,
        public readonly array $cookies,
        private readonly array $server,
        private readonly string $content = '',
    ) {
        $headers = [];
        foreach ($server as $name => $value) {
            if (strncmp($name, 'HTTP_', 5) === 0) {
                $headers[strtolower(strtr(substr($name, 5), '_', '-'))] = (string) $value;
            } elseif ($name === 'CONTENT_TYPE' || $name === 'CONTENT_LENGTH') {
                $headers[strtolower(strtr($name, '_', '-'))] = (string) $value;
            }
        }
        ksort($headers);
        $this->headers = $headers;
    }

    public static function fromGlobals(): self
    {
        $path = rawurldecode((string) parse_url($_SERVER['REQUEST_URI'] ?? '/', PHP_URL_PATH));
        $method = strtoupper($_SERVER['REQUEST_METHOD'] ?? 'GET');
        $content = in_array($method, ['POST', 'PUT', 'PATCH'], true) ? (string) file_get_contents('php://input') : '';
        return new self($method, '/' . trim($path, '/'), $_GET, $_POST, $_COOKIE, $_SERVER, $content);
    }

    /** @return array<string, mixed> */
    public function body(): array
    {
        if ($this->body === null) {
            $type = trim(strtok($this->headers['content-type'] ?? '', ';') ?: '');
            $this->body = match (true) {
                $this->content === '' => $this->post,
                str_ends_with($type, 'json') => json_decode($this->content, true, 32, JSON_THROW_ON_ERROR | JSON_BIGINT_AS_STRING),
                $this->post !== [] => $this->post,
                default => (static function (string $content): array {
                    parse_str($content, $fields);
                    return $fields;
                })($this->content),
            };
        }
        return $this->body;
    }

    public function whole(string $name, int $otherwise, int $least = 1, int $most = PHP_INT_MAX): int
    {
        $number = filter_var($this->query[$name] ?? null, FILTER_VALIDATE_INT, ['options' => ['min_range' => $least, 'max_range' => $most]]);
        return $number === false ? $otherwise : $number;
    }

    public function text(string $name, string $otherwise = ''): string
    {
        $value = $this->query[$name] ?? $otherwise;
        return is_scalar($value) ? trim((string) $value) : $otherwise;
    }

    /** The one of `$offered` that an `Accept…` header likes most. */
    public function preferred(string $header, array $offered): string
    {
        $wanted = [];
        foreach (explode(',', $this->headers[$header] ?? '') as $order => $part) {
            [$name, $quality] = array_map(trim(...), explode(';', $part . ';')) + ['', ''];
            if ($name !== '') {
                $wanted[$name] = [preg_match('/^q=([01](?:\.\d+)?)$/', $quality, $match) ? (float) $match[1] : 1.0, -$order];
            }
        }
        arsort($wanted);
        foreach (array_keys($wanted) as $name) {
            foreach ($offered as $offer) {
                if ($name === $offer || str_starts_with($name, "$offer-") || $name === '*/*' || (str_ends_with($name, '/*') && str_starts_with($offer, substr($name, 0, -1)))) {
                    return $offer;
                }
            }
        }
        return $offered[0];
    }

    public function address(): string
    {
        $forwarded = explode(',', $this->headers['x-forwarded-for'] ?? '');
        $last = trim(end($forwarded));
        return filter_var($last, FILTER_VALIDATE_IP) !== false ? $last : ($this->server['REMOTE_ADDR'] ?? '127.0.0.1');
    }
}
