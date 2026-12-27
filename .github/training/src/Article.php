<?php
declare(strict_types=1);

namespace Training;

final class Article extends Model
{
    protected array $casts = ['id' => 'int', 'author_id' => 'int', 'score' => 'float', 'created_at' => 'date'];

    protected function getTitleAttribute(string $title): string
    {
        return mb_strtoupper(mb_substr($title, 0, 1)) . mb_substr($title, 1);
    }

    public function slug(): string
    {
        return trim(preg_replace('/[^a-z0-9]+/', '-', strtolower($this->title)), '-');
    }
}
