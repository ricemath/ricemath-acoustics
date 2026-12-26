<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. Each program exits with code 1 on a failure.

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Acoustics\\';
    if (str_starts_with($class, $prefix)) {
        $file = dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});

function root(): string
{
    return dirname(__DIR__, 2);
}

function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** The function names of both C headers, read from the files. Fails when none is found. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_acoustics.h', 'ricemath_acoustics_uncertain.h'] as $file) {
        $text = file_get_contents(root() . '/capi/include/' . $file);
        check($text !== false, "cannot read $file");
        $text = preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('~^[\w ]+?[\s*]+(rm_acoustics_\w+)\(~m', $text, $found);
        array_push($names, ...$found[1]);
    }
    $names = array_values(array_unique($names));
    check(count($names) > 0, 'no function found in the C headers');
    return $names;
}

function camel(string $name): string
{
    $parts = explode('_', preg_replace('~^rm_acoustics_~', '', $name));
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}
