<?php
declare(strict_types=1);

namespace Training\Planning;

use ArrayIterator;
use IteratorAggregate;
use Training\Support\Moment;

/** Who works when: jobs of different lengths over the people of a week. */
final class Planner implements IteratorAggregate
{
    private static ?self $shared = null;

    /** @var array<string, list<Job>> */
    private array $days = [];
    private array $left = [];

    public function __construct(private readonly Options $options, private readonly Moment $monday)
    {
        $people = $options['people'];
        foreach ($people as $person => $minutes) {
            $this->left[$person] = min($minutes, $people[$person]);
        }
    }

    public static function shared(): static
    {
        return static::$shared;
    }

    public static function share(?self $planner): ?self
    {
        return self::$shared = $planner;
    }

    /** @param iterable<Job> $jobs */
    public function plan(iterable $jobs): static
    {
        foreach ($jobs as $job) {
            $person = $this->freest($job->minutes, $job->only);
            if ($person === null) {
                $job->mark('late');
                continue;
            }
            $this->left[$person] -= $job->minutes;
            $this->put($job->given($person), $this->days);
        }
        ksort($this->days);
        return $this;
    }

    private function freest(int $minutes, array $only = []): ?string
    {
        $best = null;
        foreach ($this->left as $person => $left) {
            if ($left < $minutes || ($only !== [] && !in_array($person, $only, true))) {
                continue;
            }
            if ($best === null || $left > $this->left[$best]) {
                $best = $person;
            }
        }
        return $best;
    }

    private function put(Job $job, array &$days): void
    {
        $day = $this->monday->modify('+' . $job->number % $this->options['days'] . ' days');
        $start = $this->options['from'] * 60;
        $list = &$days[$day->format('Y-m-d')];
        foreach ($list ?? [] as $other) {
            if ($other->person === $job->person && $other->end > $start) {
                $start = $other->end;
            }
        }
        $job->start = $start;
        $job->end = $start + $job->minutes;
        $list[] = $job;
    }

    /** @return array<string, int> */
    public function busy(): array
    {
        $busy = [];
        array_walk_recursive($this->days, static function (Job $job) use (&$busy): void {
            $busy[$job->person] = ($busy[$job->person] ?? 0) + $job->minutes;
        });
        arsort($busy);
        return $busy + array_fill_keys(array_keys($this->left), 0);
    }

    public function clashes(): int
    {
        $clashes = 0;
        foreach ($this->days as $jobs) {
            for ($i = 0, $count = count($jobs); $i < $count; $i++) {
                for ($j = $i + 1; $j < $count; $j++) {
                    $clashes += (int) $jobs[$i]->meets($jobs[$j]);
                }
            }
        }
        return $clashes;
    }

    public function getIterator(): ArrayIterator
    {
        return new ArrayIterator($this->days);
    }
}
