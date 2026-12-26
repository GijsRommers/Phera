<?php
declare(strict_types=1);

namespace Training;

use PDO;

final class ArticleController
{
    private array $seen = [];

    public function __construct(private readonly PDO $pdo, private readonly Events $events)
    {
        $events->listen('article.shown', function (Article $article): void {
            $this->seen[$article->id] = ($this->seen[$article->id] ?? 0) + 1;
        });
    }

    public function index(Request $request): Response
    {
        $page = max(1, $request->integer('page', 1));
        $articles = (new Query($this->pdo, 'articles', Article::class))
            ->where('score', '>', 2)
            ->orderBy('created_at', 'desc')
            ->page($page, 10)
            ->get();
        $authors = (new Query($this->pdo, 'authors', Author::class))
            ->whereIn('id', $articles->pluck('author_id'))
            ->get()
            ->keyBy('id');
        $data = $articles
            ->map(function (Article $article) use ($authors): array {
                $article->setRelation('author', $authors->get($article->author_id));
                $this->events->dispatch('article.shown', $article);
                return ['slug' => $article->slug()] + $article->jsonSerialize();
            })
            ->sortBy(static fn(array $row): string => $row['slug'])
            ->values();
        return Response::json(['locale' => $request->attributes['locale'], 'data' => $data, 'meta' => ['page' => $page, 'count' => count($data)]]);
    }

    public function show(Request $request, int $id): Response
    {
        return Response::json(['data' => $this->find('id', $id)]);
    }

    public function page(Request $request, string $slug): Response
    {
        $article = $this->find('id', strlen($slug));
        $html = (new View())->render('Article', [
            'title' => $article->title,
            'paragraphs' => array_filter(explode('. ', $article->body)),
            'article' => $article,
        ]);
        return new Response($html, 200, ['content-type' => 'text/html; charset=utf-8']);
    }

    public function catalog(Clock $clock): Response
    {
        return Response::json(Catalog::build($clock->now()));
    }

    private function find(string $column, int $value): Article
    {
        $article = (new Query($this->pdo, 'articles', Article::class))->where($column, '=', $value)->first()
            ?? throw new NotFound("No article with $column $value");
        $this->events->dispatch('article.shown', $article);
        return $article->setRelation('author', (new Query($this->pdo, 'authors', Author::class))->where('id', '=', $article->author_id)->first());
    }
}
