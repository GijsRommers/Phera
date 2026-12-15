--TEST--
CLI executable, pcntl signal masks, and wait status decoding
--FILE--
<?php
var_dump(is_file(PHP_BINARY));
pcntl_sigprocmask(SIG_SETMASK, [], $initial);
try {
    var_dump(pcntl_sigprocmask(SIG_BLOCK, [SIGUSR1, SIGUSR1], $old), $old);
    var_dump(pcntl_sigprocmask(SIG_UNBLOCK, [SIGUSR1], $blocked), $blocked === [SIGUSR1]);
    foreach ([[999, []], [SIG_BLOCK, ['bad']]] as [$mode, $signals]) {
        try { pcntl_sigprocmask($mode, $signals); }
        catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    }
} finally {
    pcntl_sigprocmask(SIG_SETMASK, $initial);
}
var_dump(pcntl_wifexited(42 << 8), pcntl_wexitstatus(42 << 8), pcntl_wifsignaled(SIGTERM), pcntl_wtermsig(SIGTERM) === SIGTERM);
$stopped = (SIGSTOP << 8) | 127;
var_dump(pcntl_wifstopped($stopped), pcntl_wstopsig($stopped) === SIGSTOP, pcntl_wifcontinued($stopped));
--EXPECT--
bool(true)
bool(true)
array(0) {
}
bool(true)
bool(true)
ValueError pcntl_sigprocmask(): Argument #1 ($mode) must be one of SIG_BLOCK, SIG_UNBLOCK, or SIG_SETMASK
TypeError pcntl_sigprocmask(): Argument #2 ($signals) signals must be of type int, string given
bool(true)
int(42)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
