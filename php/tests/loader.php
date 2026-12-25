<?php

declare(strict_types=1);

// Loader: RICEMATH_ACOUSTICS_LIB first; a failure names what was tried.

require __DIR__ . '/common.php';

/** Run a PHP snippet in a new process with an environment; return its output and exit code. */
function run(string $code, array $env): array
{
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + ['PATH' => (string) getenv('PATH')]);
    check(is_resource($process), 'cannot start php');
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [$out, proc_close($process)];
}

$boot = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';';
$call = $boot . 'echo RiceMath\Acoustics\Acoustics::version();';

$bogus = '/nonexistent/libricemath_acoustics_capi.so';
[$out, $code] = run($call, ['RICEMATH_ACOUSTICS_LIB' => $bogus]);
check($code !== 0, 'a missing library must fail');
check(str_contains($out, $bogus), 'the message names RICEMATH_ACOUSTICS_LIB path');
check(str_contains($out, dirname(__DIR__) . '/lib/'), 'the message names php/lib');
check(str_contains($out, 'libricemath_acoustics_capi.so'), 'the message names the system search');

$real = getenv('RICEMATH_ACOUSTICS_LIB');
check(is_string($real) && $real !== '', 'RICEMATH_ACOUSTICS_LIB must be set for this test');
[$out, $code] = run($call, ['RICEMATH_ACOUSTICS_LIB' => $real]);
check($code === 0 && $out !== '', "the library must load: $out");
echo "PHP loader: order and error message are right\n";
