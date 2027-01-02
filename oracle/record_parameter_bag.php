<?php
// What an application's own bag, a class that extends `ParameterBag`, gives
// (crates/symfony/tests/recorded/parameter_bag.json).
// Run it in the directory of the PHP shop.

require 'vendor/autoload.php';

use Symfony\Component\HttpFoundation\ParameterBag;

final class ShopBag extends ParameterBag
{
    public function get(string $key, mixed $default = null): mixed
    {
        return parent::get($key) ?? $default;
    }
}

$calls = [
    'get' => ['page'],
    'get_null' => ['none', 'x'],
    'get_missing' => ['missing', 'y'],
    'has' => ['none'],
    'has_missing' => ['missing'],
    'all' => [],
    'all_key' => ['list'],
    'all_text' => ['page'],
    'keys' => [],
    'getInt' => ['page'],
    'getInt_wrong' => ['word'],
    'getString' => ['page'],
    'getBoolean' => ['yes'],
    'getAlpha' => ['word'],
    'getDigits' => ['word'],
    'count' => [],
];
$results = [];
foreach ($calls as $name => $arguments) {
    $bag = new ShopBag(['page' => '12', 'none' => null, 'list' => [1, 2], 'yes' => 'on']);
    $bag->add(['word' => 'ab-1']);
    $bag->set('last', 3);
    $bag->remove('last');
    try {
        $gives = $bag->{explode('_', $name)[0]}(...$arguments);
    } catch (Throwable $e) {
        $gives = $e::class.': '.$e->getMessage();
    }
    $results[$name] = ['arguments' => $arguments, 'gives' => $gives];
}
echo json_encode($results, \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
