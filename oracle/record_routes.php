<?php
// Records the routes of the shop: for each route, in their order, its
// path, its methods, its settings and its condition.
//
//   php record_routes.php SITE > routes.json

[, $site] = $argv;
require "$site/vendor/autoload.php";
ini_set('memory_limit', '-1');
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$site/.env");

$kernel = new App\Kernel('prod', false);
$kernel->boot();
$routes = [];
foreach ($kernel->getContainer()->get('router')->getRouteCollection()->all() as $name => $route) {
    $routes[] = [
        'name' => $name,
        'path' => $route->getPath(),
        'host' => $route->getHost(),
        'methods' => $route->getMethods(),
        'schemes' => $route->getSchemes(),
        'defaults' => $route->getDefaults(),
        'requirements' => $route->getRequirements(),
        'options' => $route->getOptions(),
        'condition' => $route->getCondition(),
    ];
}
echo json_encode($routes, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
