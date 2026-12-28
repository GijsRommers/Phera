<?php
declare(strict_types=1);

namespace Training\Planning;

/** A job somewhere else, with the way to it. */
final class Visit extends Job
{
    protected function boot(): void
    {
        parent::boot();
        $this->mark('outside');
        $this->colour = 'green';
        $this->place = ['Aalst', 'Brugge', 'Gent', 'Liège', 'Ieper'][$this->number % 5];
    }

    public function title(): string
    {
        return parent::title() . ' @ ' . $this->place;
    }

    public function __get(string $name): mixed
    {
        return $name === 'way' ? mb_strlen($this->place) * 5 : parent::__get($name);
    }
}
