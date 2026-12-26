<?php

declare(strict_types=1);

// Page: the example of php/README.md equals php/examples/example.php, its output equals the page,
// every function has a table line, and the page says nothing false about packages.

require __DIR__ . '/common.php';

$page = file_get_contents(root() . '/php/README.md');
check($page !== false, 'cannot read php/README.md');
preg_match('~```php\n(.*?)```\n+Output:\n+```text\n(.*?)```~s', $page, $m);
check(count($m) === 3, 'the page needs a php block, then "Output:" and a text block');
$program = file_get_contents(root() . '/php/examples/example.php');
check($program === $m[1], 'the program on the page is not php/examples/example.php');
$run = shell_exec(escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg(root() . '/php/examples/example.php') . ' 2>&1');
check(is_string($run) && $run === $m[2], "the output of the example differs from the page:\n$run");

foreach (['## Release notes', 'ffi.enable', 'preload', 'composer.json', 'tree/main/php'] as $needle) {
    check(str_contains($page, $needle), "the page lacks: $needle");
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'under construction', 'package index'] as $banned) {
    check(!str_contains(strtolower(preg_replace('~\*\*Languages:\*\*[^\n]*~', '', $page)), strtolower($banned)), "the page says: $banned");
}
$functions = file_get_contents(root() . '/docs/pages/functions.md');
check($functions !== false, 'cannot read functions.md');
preg_match_all('~^### `?(\w+)`?\s*$(.*?)(?=^#{2,3} |\z)~ms', $functions, $sections, PREG_SET_ORDER);
$found = [[]];
foreach ($sections as $section) {
    // A function that is only in Rust for now (as gen_php.py does) has no PHP table line yet.
    if (str_contains($section[2], '**Available in:** Rust now')) {
        continue;
    }
    $found[1][] = $section[1];
}
check(count($found[1]) > 0, 'no function in functions.md');
$table = file_get_contents(root() . '/docs/language-coverage.md');
check($table !== false, 'cannot read docs/language-coverage.md');
$excused = [];
foreach (explode("\n", $table) as $line) {
    $cells = array_map('trim', explode('|', trim($line, " |\t")));
    if (count($cells) >= 3 && $cells[0] === 'PHP' && $cells[2] !== '') {
        $excused[$cells[1]] = true;
    }
}
foreach ($found[1] as $name) {
    if (isset($excused['rm_acoustics_' . $name])) {
        continue; // the page of this language gives the reason in docs/language-coverage.md
    }
    check(str_contains($page, '`Acoustics::' . camel($name) . '`'), "no table line for $name");
}
echo 'PHP page: example and output equal the page, ' . count($found[1]) . " table lines\n";
