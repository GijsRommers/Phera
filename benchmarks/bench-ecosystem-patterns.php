<?php
declare(strict_types=1);

final class Container
{
    private array $instances = [];

    public function has(string $id): bool
    {
        return class_exists($id);
    }

    public function get(string $id): object
    {
        if (!isset($this->instances[$id])) {
            $class = new ReflectionClass($id);
            $args = [];
            foreach ($class->getConstructor()?->getParameters() ?? [] as $param) {
                $args[] = $this->get($param->getType()->getName());
            }
            $this->instances[$id] = $class->newInstanceArgs($args);
        }
        return $this->instances[$id];
    }
}

final class Article
{
    public function __construct(private array $attributes) {}

    public function __get(string $key): mixed
    {
        return $key === 'published'
            ? new DateTimeImmutable($this->attributes[$key])
            : $this->attributes[$key];
    }
}

final class View
{
    public function compile(string $source): array
    {
        return preg_split('/{{ (\w+) }}/', $source, -1, PREG_SPLIT_DELIM_CAPTURE);
    }

    public function render(array $tokens, array $data): string
    {
        $html = '';
        foreach ($tokens as $i => $token) {
            $html .= $i % 2 ? htmlspecialchars($data[$token], ENT_QUOTES, 'UTF-8') : $token;
        }
        return $html;
    }
}

final class Archive
{
    public function __construct(private View $view) {}

    public function show(string $path): string
    {
        if (!preg_match('~^/archive/(\d+)$~', $path, $match)) {
            throw new InvalidArgumentException($path);
        }
        $template = $this->view->compile('<a href="/{{ slug }}">{{ title }}</a><time>{{ date }}</time>');
        $html = '';
        for ($i = 0; $i < 20; ++$i) {
            $id = (int) $match[1] * 20 + $i;
            $article = new Article(['title' => "Café & <News> '$id'", 'published' => '@' . (1700000000 + $id * 3600)]);
            $html .= $this->view->render($template, [
                'title' => $article->title,
                'slug' => trim(preg_replace('/[^a-z0-9]+/', '-', strtolower(mb_substr($article->title, 0, 40, 'UTF-8'))), '-'),
                'date' => $article->published->format('D, d M Y H:i'),
            ]);
        }
        return $html;
    }
}

$digest = hash_init('sha256');
for ($page = 1; $page <= 500; ++$page) {
    $container = new Container();
    $container->get(View::class);
    hash_update($digest, $container->get(Archive::class)->show('/archive/' . $page));
}
echo hash_final($digest), "\n";
