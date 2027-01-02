<?php
// Calls of `NumberFormatter` by the code of an application
// (crates/symfony/tests/recorded/number_formatter.json).

$calls = [
    'decimal' => [['en_US', 1], 'format', [1234567.891]],
    'german' => [['de_DE', 1], 'format', [1234567.891]],
    'whole' => [['en_US', 1], 'format', [-42]],
    'percent' => [['en_US', 3], 'format', [0.256]],
    'currency' => [['en_US', 2], 'formatCurrency', [1234.5, 'USD']],
    'currency_german' => [['de_DE', 2], 'formatCurrency', [1234.5, 'EUR']],
    'currency_yen' => [['ja_JP', 2], 'formatCurrency', [1234.5, 'JPY']],
    'pattern' => [['en_US', 2], 'getPattern', []],
];
$results = [];
foreach ($calls as $name => [$given, $method, $arguments]) {
    try {
        $gives = (new NumberFormatter(...$given))->$method(...$arguments);
    } catch (Throwable $e) {
        $gives = $e::class.': '.$e->getMessage();
    }
    $results[$name] = ['constructor' => $given, 'method' => $method, 'arguments' => $arguments, 'gives' => $gives];
}
echo json_encode($results, \JSON_PRETTY_PRINT | \JSON_UNESCAPED_UNICODE | \JSON_PRESERVE_ZERO_FRACTION | \JSON_THROW_ON_ERROR), "\n";
