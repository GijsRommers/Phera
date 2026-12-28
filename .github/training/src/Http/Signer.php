<?php
declare(strict_types=1);

namespace Training\Http;

/** Values that go to the browser and must come back unchanged. */
final class Signer
{
    private readonly string $key;

    public function __construct(#[\SensitiveParameter] string $secret)
    {
        $this->key = hash_hmac('sha256', 'cookies', $secret, true);
    }

    public function seal(array $values): string
    {
        $text = rtrim(strtr(base64_encode(serialize($values)), '+/', '-_'), '=');
        return $text . '.' . hash_hmac('sha256', $text, $this->key);
    }

    public function open(string $sealed): ?array
    {
        $parts = explode('.', $sealed);
        if (count($parts) !== 2 || !hash_equals(hash_hmac('sha256', $parts[0], $this->key), $parts[1])) {
            return null;
        }
        $values = unserialize((string) base64_decode(strtr($parts[0], '-_', '+/')), ['allowed_classes' => false]);
        return is_array($values) ? $values : null;
    }
}
