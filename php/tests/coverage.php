<?php

declare(strict_types=1);

// Coverage: each C function has a call in php/tests/calls_list.php or a reason in docs/language-coverage.md.
// Then every call runs: it returns a result or throws AcousticsException; no other outcome is allowed.

require __DIR__ . '/common.php';

use RiceMath\Acoustics\AcousticsException;

$names = header_functions();
$calls = file_get_contents(__DIR__ . '/calls_list.php');
check($calls !== false, 'cannot read calls_list.php');
$table = file_get_contents(root() . '/docs/language-coverage.md');
check($table !== false, 'cannot read docs/language-coverage.md');
$reasons = [];
foreach (explode("\n", $table) as $line) {
    $cells = array_map('trim', explode('|', trim($line, " |\t")));
    if (count($cells) >= 3 && $cells[0] === 'PHP' && $cells[2] !== '') {
        $reasons[$cells[1]] = $cells[2];
    }
}
$called = 0;
$excused = 0;
foreach ($names as $name) {
    if (preg_match('~Acoustics::' . preg_quote(camel($name), '~') . '\(~', $calls) === 1) {
        $called++;
    } elseif (isset($reasons[$name])) {
        $excused++;
    } else {
        fail("$name has no PHP call and no reason in docs/language-coverage.md");
    }
}
check($called > 0, 'zero functions have a PHP call');

$list = require __DIR__ . '/calls_list.php';
$ran = 0;
$rejected = 0;
foreach ($list as $method => $call) {
    check(method_exists(RiceMath\Acoustics\Acoustics::class, $method), "missing method $method");
    try {
        $call();
    } catch (AcousticsException) {
        $rejected++;
    }
    $ran++;
}
check($ran === $called, "ran $ran calls but found $called");
echo "PHP coverage: " . count($names) . " functions, $called with a call, $excused with a reason, "
    . "$ran calls ran, $rejected rejected by the library\n";
