<?php

declare(strict_types=1);

// Loads the classes of this package without Composer. With Composer, use vendor/autoload.php instead.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Acoustics\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
