<?php
// Names and regions of the intl classes.
//
//   php oracle/record_intl.php > crates/class/tests/data/intl.json

require '/demo/vendor/autoload.php';

use Symfony\Component\Intl\Currencies;

Locale::setDefault('en');
$locales = ['en_US', 'en', '', 'zh_Hant_TW', 'zh_Hant', 'es_419', 'de-DE', 'de_de', 'sr_Latn_RS_x', 'en_USA', 'en_US_POSIX', 'de_DE@currency=EUR', 'de_DE.UTF-8', 'pt__BR', 'x_1'];
$symbols = [['USD'], ['EUR'], ['PLN'], ['PLN', 'pl'], ['JPY', 'ja'], ['CHF'], ['CAD', 'fr_CA'], ['CAD', 'fr']];
$recorded = [
    'getRegion' => array_map(static fn (string $locale) => [[$locale], Locale::getRegion($locale)], $locales),
    'getSymbol' => array_map(static fn (array $call) => [$call, Currencies::getSymbol(...$call)], $symbols),
];
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
