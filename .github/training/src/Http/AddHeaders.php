<?php
declare(strict_types=1);

namespace Training\Http;

use Closure;
use Training\Support\Tree;

final class AddHeaders implements Step
{
    private array $headers;

    public function __construct(Tree $settings, string ...$more)
    {
        $this->headers = $settings['http/headers'] + array_fill_keys($more, 'on');
    }

    public function through(Input $input, Closure $next): Output
    {
        $output = $next($input);
        foreach ($this->headers as $name => $value) {
            $output = $output->header($name, ...(array) $value);
        }
        $vary = array_unique(['Accept', ...(isset($input->headers['accept-language']) ? ['Accept-Language'] : [])]);
        return $output->header('Vary', implode(', ', $vary))->unlessKnown($input);
    }
}
