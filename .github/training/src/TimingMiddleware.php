<?php
declare(strict_types=1);

namespace Training;

use Closure;

final class TimingMiddleware implements Middleware
{
    public function __construct(private readonly Clock $clock) {}

    public function process(Request $request, Closure $next): Response
    {
        $start = hrtime(true);
        $response = $next($request);
        $response->headers['x-date'] = $this->clock->now()->format('D, d M Y H:i:s \G\M\T');
        $response->headers['x-time'] = number_format((hrtime(true) - $start) / 1e6, 1);
        return $response;
    }
}
