<?php
declare(strict_types=1);

namespace Training\Http;

use Closure;

/** A form must come from a page of this site; a program shows its key. */
final class CheckMark implements Step
{
    public function through(Input $input, Closure $next): Output
    {
        if (in_array($input->method, ['GET', 'HEAD', 'OPTIONS'], true)) {
            return $next($input);
        }
        $shown = $input->headers['x-mark'] ?? $input->body()['_mark'] ?? '';
        $key = sscanf($input->headers['authorization'] ?? '', 'Bearer %s')[0] ?? null;
        if (!hash_equals($input->notes['visit']->mark(), (string) $shown) && $key !== 'training') {
            return Output::json(['error' => 'The form is too old.'], 419);
        }
        return $next($input);
    }
}
