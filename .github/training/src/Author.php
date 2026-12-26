<?php
declare(strict_types=1);

namespace Training;

final class Author extends Model
{
    protected array $casts = ['id' => 'int', 'options' => 'array'];
}
