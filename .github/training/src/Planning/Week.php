<?php
declare(strict_types=1);

namespace Training\Planning;

use Training\Support\Moment;

/** The page with a planned week, as text, HTML or data. */
final class Week
{
    private const array TASKS = ['repair the door', 'paint a wall', 'check the ladders', 'meet the customer', 'clean the van', 'count the stock', 'write an offer', 'fix “the” façade'];

    private array $log = [];

    public function show(array $query): array
    {
        $options = $this->options($query);
        $watch = Watch::over(new Planner($options, Moment::at($options['monday'])));
        $note = fn(string $what, int $count = 0): int => array_push($this->log, "$what:$count");
        // Runs to the end of the page: the notes are complete whatever happens.
        $page = Held::until(function (string $what, array $more = []): void {
            $this->log = [...$this->log, $what, ...$more];
        }, 'page ends', more: ['bye']);
        $jobs = $this->jobs($options);
        $watch->plan($jobs);
        $lines = [];
        foreach ($watch->getIterator() as $day => $list) {
            $lock = Held::until($note, "day $day")->with('count', count($list));
            $lines[$day] = $this->day($day, $list);
            unset($lock);
        }
        Planner::share($watch->target());
        Plans::before('busy', static function (string $name) use ($note): void {
            $note("asked $name");
        });
        try {
            $busy = Plans::busy();
            $result = [
                'week' => $options->only('monday', 'days'),
                'days' => $lines,
                'busy' => $busy,
                'clashes' => Plans::clashes(),
                'late' => array_map(static fn(Job $job): string => $job->title(), array_values(array_filter($jobs, static fn(Job $job): bool => $job->is('late')))),
                'people' => $this->people($watch, $busy),
                'team' => $this->team($lines),
                'calls' => $watch->calls(),
                'headers' => $this->headers($query),
                'texts' => $this->texts($jobs),
            ];
        } finally {
            Plans::reset();
            Planner::share(null);
            $page->end();
        }
        return $result + ['log' => $this->log];
    }

    private function options(array $query): Options
    {
        $numbers = array_map(intval(...), array_filter($query, is_numeric(...)));
        return new Options($numbers + array_diff_key($query, $numbers), [
            'monday' => '2026-03-02',
            'days' => 5,
            'from' => 8,
            'jobs' => static fn(Options $options): int => $options['days'] * 7,
            'people' => static fn(): Team => Team::everybody(),
        ]);
    }

    /** @return list<Job> */
    private function jobs(Options $options): array
    {
        $jobs = [];
        for ($number = 1; $number <= $options['jobs']; $number++) {
            $class = $number % 3 === 0 ? Visit::class : Job::class;
            $only = match ($number % 4) {
                0 => ['Ann', 'Dirk'],
                1 => ['Cé'],
                default => [],
            };
            $job = new $class($number, self::TASKS[$number % 8], 30 + $number * 25 % 200, only: $only);
            $number % 5 === 0 && $job->mark('early', 'outside');
            $jobs[] = $job;
        }
        return $jobs;
    }

    private function day(string $day, array $jobs): array
    {
        $rows = [];
        foreach ($jobs as $at => $job) {
            $row = [];
            foreach (['person', 'clock', 'length', 'colour', 'place', 'way'] as $field) {
                if (isset($job->$field)) {
                    $row[$field] = $job->$field;
                }
            }
            $rows[$at] = $row + ['title' => $job->title(), 'marks' => implode(',', $job->marks())];
        }
        usort($rows, static fn(array $a, array $b): int => strcmp($a['clock'], $b['clock']) ?: strcmp($a['person'], $b['person']));
        foreach ($rows as $at => &$row) {
            $row['line'] = (string) Phrase::of($row['title'])->first()->when($row['marks'] !== '', static fn(Phrase $line): Phrase => $line->plus(' (', $row['marks'], ')'))->wide(44, '.')->plus($row['clock']);
            unset($row['marks'], $row['title']);
        }
        unset($row);
        return $rows;
    }

    private function people(Watch $watch, array $busy): array
    {
        $found = [];
        foreach (Reach::into($watch->getIterator(), '*.*.person') as $person) {
            Reach::write($found, "$person.jobs", Reach::into($found, "$person.jobs", 0) + 1);
        }
        foreach ($busy as $person => $minutes) {
            Reach::write($found, "$person.time.minutes", $minutes);
            Reach::write($found, "$person.time.hours", round($minutes / 60, 1));
        }
        $found = Reach::lay($found, ['Ann' => ['time' => ['free' => true], 'team' => ['a', 'b']], 'Eve' => ['jobs' => 0]]);
        return array_diff_key(Reach::flat($found), array_flip(['Eve.jobs']));
    }

    /** What each of the people has in the week, in their own colour. */
    private function team(array $days): array
    {
        $team = [];
        foreach ($days as $jobs) {
            foreach ($jobs as ['person' => $person, 'length' => $length]) {
                $team[$person]['colour'] = Team::everybody()->colour($person);
                $team[$person]['share'] = Team::plain(static fn(): float => Team::everybody()->share($person));
                $team[$person]['jobs'][] = Team::plain($length);
            }
        }
        foreach ($team as &$row) {
            sort($row['jobs'], SORT_NATURAL);
            $row['jobs'] = implode(' ', array_unique($row['jobs']));
        }
        return $team;
    }

    private function headers(array $query): array
    {
        $headers = new Headers();
        $headers['Content-Type'] = 'text/html';
        $headers['Vary'] = ['Accept', 'Cookie'];
        $headers['X-Days'] = (string) ($query['days'] ?? 5);
        $lines = [];
        foreach ($headers as $name => $values) {
            $lines[] = ucwords($name, '-') . ': ' . $headers->line($name);
        }
        return $lines + [5 => $headers->line('x-none'), 6 => isset($headers['VARY'])];
    }

    /** @param list<Job> $jobs */
    private function texts(array $jobs): array
    {
        $texts = [];
        foreach (array_slice($jobs, 0, 12) as $job) {
            $text = Phrase::of($job->title());
            $texts[] = (string) match (true) {
                $text->has('@') => $text->after('@ ')->upper()->plus(': ', $text->before(' @')),
                $text->has('“', 'ç') => $text->swap(['“' => '"', '”' => '"', 'ç' => 'c'])->lower(),
                count($text->words()) > 3 => $text->part(-8),
                default => $text->first()->plus('!'),
            };
        }
        return array_unique($texts);
    }
}
