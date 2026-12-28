<?php
declare(strict_types=1);

namespace Training\Http;

use Closure;
use Training\Support\Tree;

final class KeepVisit implements Step
{
    public function __construct(private readonly Tree $settings, private readonly Signer $signer) {}

    public function through(Input $input, Closure $next): Output
    {
        $name = $this->settings['http/cookie/name'];
        $known = isset($input->cookies[$name]) ? $this->signer->open($input->cookies[$name]) : null;
        $visit = $input->notes['visit'] = Visit::resume($known['id'] ?? null, $this->settings['paths/storage']);
        $visit->put('pages', $visit->get('pages', 0) + 1);
        try {
            $output = $next($input);
        } finally {
            $visit->keep();
        }
        return $output->cookie(new Cookie($name, $this->signer->seal(['id' => $visit->id()]), $this->settings['http/cookie/minutes'] * 60));
    }
}
