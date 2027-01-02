<?php
// The responses of `AbstractController::file()` and `stream()`
// (crates/symfony/tests/controller.rs).
//
//   php record_controller_responses.php

require '/demo/vendor/autoload.php';

use Symfony\Bundle\FrameworkBundle\Controller\AbstractController;
use Symfony\Component\DependencyInjection\Container;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpFoundation\StreamedResponse;
use Twig\Environment;
use Twig\Loader\ArrayLoader;

final class Controller extends AbstractController
{
    public function __call(string $name, array $arguments): mixed
    {
        return $this->$name(...$arguments);
    }

    public function sends(string $method, mixed ...$arguments): array
    {
        $response = $this->$method(...$arguments);
        ob_start();
        $response->sendContent();

        return [$response::class, $response->getStatusCode(), $response->headers->get('Content-Disposition'), ob_get_clean()];
    }
}

file_put_contents($path = sys_get_temp_dir().'/répond.txt', 'the content');
$container = new Container();
$container->set('twig', new Environment(new ArrayLoader(['page' => 'Hello {{ name }}'])));
$controller = new Controller();
$controller->setContainer($container);

echo json_encode([
    'file' => $controller->sends('file', $path),
    'file_with_a_name' => $controller->sends('file', $path, 'other.txt', 'inline'),
    'stream' => $controller->sends('stream', 'page', ['name' => 'Ann']),
    'stream_of_a_response' => $controller->sends('stream', 'page', ['name' => 'Bob'], new StreamedResponse(null, 202)),
], JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
