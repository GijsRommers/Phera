<?php
declare(strict_types=1);

namespace Training;

use PDO;

final class Database
{
    public static function open(): PDO
    {
        $pdo = new PDO('sqlite::memory:', options: [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
        ]);
        $pdo->exec('create table authors (id integer primary key, name text, options text)');
        $pdo->exec('create table articles (id integer primary key, author_id integer, title text, body text, score real, created_at text)');
        $pdo->beginTransaction();
        $author = $pdo->prepare('insert into authors values (?, ?, ?)');
        for ($id = 1; $id <= 5; $id++) {
            $author->execute([$id, "Author Nº $id", json_encode(['theme' => $id % 2 ? 'dark' : 'light', 'tags' => ['a', 'b']])]);
        }
        $article = $pdo->prepare('insert into articles values (:id, :author, :title, :body, :score, :at)');
        for ($id = 1; $id <= 30; $id++) {
            $article->execute([
                'id' => $id,
                'author' => 1 + $id % 5,
                'title' => "The {$id}th Article: Café & Cream",
                'body' => str_repeat("Some *plain* text with <b>markup</b> number $id. ", 6),
                'score' => $id * 1.5,
                'at' => sprintf('2026-%02d-%02d 08:30:00', 1 + $id % 12, 1 + $id % 28),
            ]);
        }
        $pdo->commit();
        return $pdo;
    }
}
