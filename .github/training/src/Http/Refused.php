<?php
declare(strict_types=1);

namespace Training\Http;

final class Refused extends \RuntimeException
{
    public function __construct(public readonly int $status, string $message, public readonly array $details = [], ?\Throwable $cause = null)
    {
        parent::__construct($message, $status, $cause);
    }
}
