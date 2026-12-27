<?php
declare(strict_types=1);

namespace Training;

use DateTimeImmutable;

interface Clock
{
    public function now(): DateTimeImmutable;
}
