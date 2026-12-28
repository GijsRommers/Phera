<?php
declare(strict_types=1);

namespace Training\Shop;

use Training\Orm\Kind;
use Training\Orm\Record;
use Training\Orm\Relation;
use Training\Orm\Select;

#[Kind('id', 'int'), Kind('active', 'bool'), Kind('settings', 'json'), Kind('born', 'moment')]
final class Customer extends Record
{
    protected array $private = ['settings', 'born'];
    protected array $extra = ['initials'];

    public function orders(): Relation
    {
        return $this->many(Order::class);
    }

    public static function filterActive(Select $select, bool $active = true): void
    {
        $select->where('active', '=', $active ? 1 : 0);
    }

    protected function showEmail(?string $email): ?string
    {
        return $email === null ? null : strtolower(trim($email));
    }

    protected function showInitials(): string
    {
        return implode('', array_map(static fn(string $part): string => mb_substr($part, 0, 1), preg_split('/\s+/', (string) $this->name)));
    }
}
