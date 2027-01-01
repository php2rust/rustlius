<?php
// Builds and compiles the container of the reference shop (PHP) and
// records what each step gives:
// - OUT/extensions/NN-ALIAS.xml: the container each bundle's extension
//   made (`load()` on its own empty container), as XmlDumper writes it;
// - OUT/extensions/NN-ALIAS.json: the configuration the extension got;
// - OUT/merged.xml, OUT/compiled.xml: the container after the extensions
//   and after compile();
// - OUT/classes.json: every class PHP declared for it, the installed
//   versions, the PHP extensions and the bundles.
//
// Usage: php record_container.php SITE OUT [ENVIRONMENT [DEBUG]]

ini_set('display_errors', 'stderr');
ini_set('memory_limit', '-1');
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
[, $site, $out] = $argv;
$environment = $argv[3] ?? 'prod';
$debug = (bool) ($argv[4] ?? false);
@mkdir("$out/extensions", 0o777, true);

require "$site/vendor/autoload.php";
require __DIR__.'/declared_classes.php';
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$site/.env");

use Symfony\Component\DependencyInjection\ContainerBuilder;
use Symfony\Component\DependencyInjection\Dumper\XmlDumper;

$root = static fn (string $s): string => str_replace($site, 'ROOT', $s);
$number = 0;

// What MergeExtensionConfigurationPass calls after each load().
function record_extension(string $alias, array $config, ContainerBuilder $container): void
{
    global $out, $root, $number;
    $name = sprintf('%s/extensions/%02d-%s', $out, $number++, $alias);
    file_put_contents("$name.xml", $root((new XmlDumper($container))->dump()));
    file_put_contents("$name.json", $root(json_encode(typed_value($config), JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR)));
}

// What the pass calls when every extension is merged.
function record_merged(ContainerBuilder $container): void
{
    global $out, $root;
    file_put_contents("$out/merged.xml", $root((new XmlDumper($container))->dump()));
}

// The pass of the install, with the two calls.
$pass = file_get_contents("$site/vendor/symfony/dependency-injection/Compiler/MergeExtensionConfigurationPass.php");
$count = 0;
$pass = str_replace('$extension->load($config, $tmpContainer);', '$extension->load($config, $tmpContainer); \record_extension($name, $config, $tmpContainer);', $pass, $count);
1 === $count || exit("the pass has another load()\n");
$pass = preg_replace('/(\$container->getParameterBag\(\)->add\(\$parameters\);\n        \})/', "$1\n        \\record_merged(\$container);", $pass, 1, $count);
1 === $count || exit("the pass has another end\n");
$file = tempnam(sys_get_temp_dir(), 'pass');
file_put_contents($file, $pass);
require $file;
unlink($file);

$kernel = new App\Kernel($environment, $debug);
$container = (function () {
    $this->initializeBundles();
    $container = $this->buildContainer();
    $container->compile();

    return $container;
})->bindTo($kernel, $kernel::class)();
file_put_contents("$out/compiled.xml", $root((new XmlDumper($container))->dump()));

// The container loads these classes when it makes its services.
preg_match_all('/ class="([^"]+)"/', file_get_contents("$out/compiled.xml"), $matches);
foreach (array_unique($matches[1]) as $class) {
    try {
        class_exists($class) || interface_exists($class);
    } catch (\Throwable $e) {
        fprintf(STDERR, "%s: %s\n", $class, $e->getMessage());
    }
}

$installed = require "$site/vendor/composer/installed.php";
file_put_contents("$out/classes.json", json_encode([
    'versions' => array_map(static fn ($v) => ['version' => $v['version'] ?? null, 'dev_requirement' => $v['dev_requirement'] ?? false], $installed['versions']),
    'extensions' => get_loaded_extensions(),
    'bundles' => array_map(static fn ($b) => [
        'class' => $b::class,
        'path' => $root($b->getPath()),
        'alias' => $b->getContainerExtension()?->getAlias(),
        'extension' => ($e = $b->getContainerExtension()) ? $e::class : null,
    ], array_values($kernel->getBundles())),
    'bundles_file' => require "$site/config/bundles.php",
    'functions' => get_defined_functions()['internal'],
    'classes' => declared_classes($root),
], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
fprintf(STDERR, "%d extensions, %d definitions, %d classes\n", $number, count($container->getDefinitions()), count(get_declared_classes()));
