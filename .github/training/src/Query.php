<?php
declare(strict_types=1);

namespace Training;

use PDO;

final class Query
{
    private array $wheres = [];
    private array $values = [];
    private string $order = '';
    private string $limit = '';

    /** @param class-string<Model> $model */
    public function __construct(private readonly PDO $pdo, private readonly string $table, private readonly string $model) {}

    public function where(string $column, string $operator, mixed $value): static
    {
        $this->wheres[] = "\"$column\" $operator ?";
        $this->values[] = $value;
        return $this;
    }

    public function whereIn(string $column, array $values): static
    {
        $this->wheres[] = sprintf('"%s" in (%s)', $column, implode(', ', array_fill(0, count($values), '?')));
        array_push($this->values, ...$values);
        return $this;
    }

    public function orderBy(string $column, string $direction = 'asc'): static
    {
        $this->order = " order by \"$column\" $direction";
        return $this;
    }

    public function page(int $page, int $size): static
    {
        $this->limit = ' limit ' . $size . ' offset ' . ($page - 1) * $size;
        return $this;
    }

    public function get(): Collection
    {
        $where = $this->wheres === [] ? '' : ' where ' . implode(' and ', $this->wheres);
        $statement = $this->pdo->prepare("select * from \"{$this->table}\"$where{$this->order}{$this->limit}");
        foreach ($this->values as $index => $value) {
            $statement->bindValue($index + 1, $value, is_int($value) ? PDO::PARAM_INT : PDO::PARAM_STR);
        }
        $statement->execute();
        return $this->model::hydrate($statement->fetchAll());
    }

    public function first(): ?Model
    {
        return $this->page(1, 1)->get()->get(0);
    }
}
