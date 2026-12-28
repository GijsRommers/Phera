<?php
declare(strict_types=1);

namespace Training\Orm;

use PDO;
use PDOException;
use PDOStatement;
use Throwable;

/** The database file of the application, made when it is not there yet. */
final class Connection
{
    private ?PDO $pdo = null;
    /** @var array<string, PDOStatement> */
    private array $prepared = [];
    /** @var list<array{string, int, float}> */
    private array $log = [];
    private int $depth = 0;

    public function __construct(private readonly string $file) {}

    private function pdo(): PDO
    {
        if ($this->pdo === null) {
            $new = !is_file($this->file);
            $this->pdo = new PDO('sqlite:' . $this->file, null, null, [
                PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
                PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
                PDO::ATTR_EMULATE_PREPARES => false,
            ]);
            $this->pdo->exec('pragma foreign_keys = on; pragma synchronous = off');
            if ($new) {
                Seed::fill($this);
            }
        }
        return $this->pdo;
    }

    /** @param list<mixed> $values */
    public function run(string $sql, array $values = []): PDOStatement
    {
        $start = microtime(true);
        try {
            $statement = $this->prepared[$sql] ??= $this->pdo()->prepare($sql);
            foreach (array_values($values) as $index => $value) {
                $type = match (true) {
                    is_int($value) => PDO::PARAM_INT,
                    is_bool($value) => PDO::PARAM_BOOL,
                    $value === null => PDO::PARAM_NULL,
                    default => PDO::PARAM_STR,
                };
                $statement->bindValue($index + 1, $value, $type);
            }
            $statement->execute();
        } catch (PDOException $error) {
            throw new QueryFailed($sql, $values, $error);
        }
        $this->log[] = [$sql, count($values), microtime(true) - $start];
        return $statement;
    }

    /** Lets go of what belongs to the statements run until now. */
    public function rest(): void
    {
        $this->prepared = $this->log = [];
    }

    /** @return list<array<string, mixed>> */
    public function rows(string $sql, array $values = []): array
    {
        $statement = $this->run($sql, $values);
        $rows = $statement->fetchAll();
        $statement->closeCursor();
        return $rows;
    }

    public function script(string $sql): void
    {
        $this->pdo()->exec($sql);
    }

    public function lastId(): int
    {
        return (int) $this->pdo()->lastInsertId();
    }

    /**
     * Runs `$work` in a transaction, and one inside another as a part of it.
     *
     * @template T
     * @param callable(self): T $work
     * @return T
     */
    public function together(callable $work): mixed
    {
        $level = $this->depth++;
        $level === 0 ? $this->pdo()->beginTransaction() : $this->pdo()->exec("savepoint level$level");
        try {
            $result = $work($this);
            $level === 0 ? $this->pdo()->commit() : $this->pdo()->exec("release level$level");
            return $result;
        } catch (Throwable $error) {
            $level === 0 ? $this->pdo()->rollBack() : $this->pdo()->exec("rollback to level$level");
            throw $error;
        } finally {
            $this->depth = $level;
        }
    }

    /** @return array{count: int, slowest: ?string} */
    public function report(): array
    {
        $log = $this->log;
        usort($log, static fn(array $a, array $b): int => $b[2] <=> $a[2]);
        return ['count' => count($log), 'slowest' => $log[0][0] ?? null];
    }
}
