<?php
// The answers of alcohol/iso4217 and payum/iso4217. The test in crates/payum/tests/currencies.rs asks the same.
// Run: docker run --rm -v APPLICATION:/demo:ro -v $PWD/oracle:/r:ro IMAGE php /r/record_currencies.php
require '/demo/vendor/autoload.php';

$recorded = [];
foreach ([
    'Alcohol\ISO4217' => ['getByCode' => ['EUR', 'eur', '978', 'XXZ', ''], 'getByAlpha3' => ['EUR', 'eur', 'EURO', 'XXZ', '978'], 'getByNumeric' => ['978', '97', '000', 'EUR'], 'getByCountry' => ['DE', 'US', 'XX'], 'getAll' => [null], 'count' => [null]],
    'Payum\ISO4217\ISO4217' => ['findByCode' => ['EUR', 'eur', 'XXZ'], 'findByAlpha3' => ['EUR', 'EURO', 'XXZ'], 'findByNumeric' => ['978', '97', '000']],
] as $class => $methods) {
    foreach ($methods as $method => $arguments) {
        if (!method_exists($class, $method)) {
            continue;
        }
        foreach ($arguments as $argument) {
            try {
                $result = null === $argument ? (new $class())->$method() : (new $class())->$method($argument);
                if (is_object($result)) {
                    $result = [$result::class, $result->getName(), $result->getAlpha3(), $result->getNumeric(), $result->getExp(), $result->getCountry()];
                }
            } catch (Throwable $e) {
                $result = [$e::class, $e->getMessage(), $e->getCode()];
            }
            $recorded[] = [$class, $method, $argument, 'getAll' === $method ? md5(json_encode($result)) : $result];
        }
    }
}
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
