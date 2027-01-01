<?php
// The parents and interfaces of the exceptions of the libraries, for a
// `catch` of a class that the exception extends or implements.
//
//   php record_exceptions.php > crates/symfony/data/exceptions.json

require 'vendor/autoload.php';
error_reporting(0);

$exceptions = [];
foreach (['symfony', 'doctrine', 'twig', 'league'] as $vendor) {
    $files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator("vendor/$vendor", FilesystemIterator::SKIP_DOTS));
    foreach ($files as $file) {
        $path = $file->getPathname();
        if (!preg_match('{/(Exception|Error|[A-Z]\w*(Exception|Error))s?(/\w+)?\.php$}', $path) || preg_match('{/[Tt]ests?/}', $path)) {
            continue;
        }
        $code = file_get_contents($path);
        if (!preg_match('/^namespace ([\w\\\\]+)/m', $code, $namespace)
            || !preg_match('/^(?:final |abstract |readonly )*(class|interface) (\w+)/m', $code, $class)) {
            continue;
        }
        $name = $namespace[1].'\\'.$class[2];
        try {
            if ('class' !== $class[1] || !class_exists($name) || !is_subclass_of($name, Throwable::class)) {
                continue;
            }
        } catch (Throwable) {
            continue;
        }
        $above = [...array_values(class_parents($name)), ...array_values(class_implements($name))];
        $exceptions[$name] = array_values(array_diff($above, ['Throwable', 'Stringable']));
    }
}
ksort($exceptions);
echo json_encode($exceptions, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES), "\n";
