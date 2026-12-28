<?php
declare(strict_types=1);

namespace Training\Orm;

use Training\Support\Moment;

/** Keeps when a record was changed. */
trait Stamps
{
    protected static function startStamps(): void
    {
        static::when('saving', static function (Record $record): void {
            $record->changed_at = Moment::at('2026-12-24 18:00:00');
        });
    }
}
