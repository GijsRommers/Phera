<?php
declare(strict_types=1);

namespace Training\Orm;

use BadMethodCallException;
use Closure;
use Training\Support\Rows;

/**
 * A question for one table.
 *
 * @template T of Record
 */
final class Select
{
    private const array OPERATORS = ['=', '<', '>', '<=', '>=', '<>', 'like', 'in', 'null'];

    /** @var list<array{string, string, string, mixed}> */
    private array $tests = [];
    /** @var array<string, string> */
    private array $order = [];
    private ?int $limit = null;
    private int $skip = 0;
    /** @var array<string, ?Closure> */
    private array $along = [];

    /** @param class-string<T> $record */
    public function __construct(private readonly Connection $connection, private readonly string $record) {}

    /** `where('price', '>', 5)`, `where('state', 'open')`, `where(['city' => 'Gent'])` or a group in a closure. */
    public function where(string|array|Closure $field, mixed $operator = null, mixed $value = null, string $joint = 'and'): static
    {
        if ($field instanceof Closure) {
            $group = new self($this->connection, $this->record);
            $field($group);
            $this->tests[] = [$joint, 'group', '', $group];
            return $this;
        }
        if (is_array($field)) {
            foreach ($field as $name => $wanted) {
                $this->where($name, '=', $wanted, $joint);
            }
            return $this;
        }
        if (func_num_args() === 2) {
            [$operator, $value] = [is_array($operator) ? 'in' : ($operator === null ? 'null' : '='), $operator];
        }
        if (!in_array($operator, self::OPERATORS, true)) {
            throw new \InvalidArgumentException("No such operator: $operator");
        }
        $this->tests[] = [$joint, $operator, $field, $value];
        return $this;
    }

    public function orWhere(string|Closure $field, mixed $operator = null, mixed $value = null): static
    {
        return $this->where($field, $operator, $value, 'or');
    }

    public function orderBy(string $field, string $direction = 'asc'): static
    {
        $this->order[$field] = strtolower($direction) === 'desc' ? 'desc' : 'asc';
        return $this;
    }

    public function take(int $limit, int $skip = 0): static
    {
        $this->limit = $limit;
        $this->skip = $skip;
        return $this;
    }

    /** Relations to read together with the rows: `with('customer', 'lines.product')`. */
    public function with(string|array ...$relations): static
    {
        foreach ($relations as $relation) {
            foreach (is_array($relation) ? $relation : [$relation => null] as $name => $narrow) {
                $this->along[$name] = $narrow;
            }
        }
        return $this;
    }

    private static function quoted(string $name): string
    {
        return implode('.', array_map(static fn(string $part): string => $part === '*' ? $part : '"' . str_replace('"', '""', $part) . '"', explode('.', $name)));
    }

    /** @param list<mixed> $values */
    private function conditions(array &$values): string
    {
        $sql = '';
        foreach ($this->tests as $index => [$joint, $operator, $field, $value]) {
            $sql .= $index === 0 ? '' : " $joint ";
            switch ($operator) {
                case 'group':
                    $sql .= '(' . $value->conditions($values) . ')';
                    break;
                case 'in':
                    $sql .= self::quoted($field) . ' in (' . implode(', ', array_fill(0, count($value), '?')) . ')';
                    array_push($values, ...array_values($value));
                    break;
                case 'null':
                    $sql .= self::quoted($field) . ($value === false ? ' is not null' : ' is null');
                    break;
                default:
                    $sql .= self::quoted($field) . " $operator ?";
                    $values[] = $value instanceof \DateTimeInterface ? $value->format('Y-m-d H:i:s') : ($value instanceof \BackedEnum ? $value->value : $value);
            }
        }
        return $sql;
    }

    /** @return array{string, list<mixed>} */
    public function sql(string $what = '*'): array
    {
        $values = [];
        $parts = ['select ' . $what, 'from ' . self::quoted($this->record::table())];
        if ($this->tests !== []) {
            $parts[] = 'where ' . $this->conditions($values);
        }
        if ($this->order !== [] && $what === '*') {
            $fields = [];
            foreach ($this->order as $field => $direction) {
                $fields[] = self::quoted($field) . ' ' . $direction;
            }
            $parts[] = 'order by ' . implode(', ', $fields);
        }
        if ($this->limit !== null && $what === '*') {
            $parts[] = "limit {$this->limit} offset {$this->skip}";
        }
        return [implode(' ', $parts), $values];
    }

    /** @return Rows<T> */
    public function all(): Rows
    {
        [$sql, $values] = $this->sql();
        $records = [];
        foreach ($this->connection->rows($sql, $values) as $row) {
            $records[] = $this->record::stored($row);
        }
        foreach ($this->along as $relation => $narrow) {
            [$relation, $deeper] = explode('.', $relation, 2) + [1 => null];
            if ($records !== []) {
                $records[0]->$relation()->attach($relation, $records, $narrow, $deeper);
            }
        }
        return new Rows($records);
    }

    /** @return ?T */
    public function first(): ?Record
    {
        return $this->take(1, $this->skip)->all()->first();
    }

    /** @return T */
    public function one(int $id): Record
    {
        return $this->where('id', '=', $id)->first() ?? throw new Missing($this->record, $id);
    }

    public function count(): int
    {
        return (int) current($this->connection->rows(...$this->sql('count(*)'))[0]);
    }

    /** @return array{rows: Rows<T>, page: int, pages: int, total: int} */
    public function page(int $page, int $size = 15): array
    {
        $total = $this->count();
        $pages = max(1, (int) ceil($total / $size));
        $page = min(max(1, $page), $pages);
        return ['rows' => $this->take($size, ($page - 1) * $size)->all(), 'page' => $page, 'pages' => $pages, 'total' => $total];
    }

    /** A filter of the record: `open()` is its `filterOpen()`. */
    public function __call(string $name, array $arguments): static
    {
        $filter = 'filter' . ucfirst($name);
        if (!method_exists($this->record, $filter)) {
            throw new BadMethodCallException(sprintf('%s has no filter %s', $this->record, $name));
        }
        call_user_func_array([$this->record, $filter], [$this, ...$arguments]);
        return $this;
    }
}
