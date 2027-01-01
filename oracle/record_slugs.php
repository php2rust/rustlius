<?php

// The slugs of texts in many languages, as behat/transliterator makes them
// (crates/symfony/tests/recorded/slugs.json has the texts too).
//
//   php oracle/record_slugs.php VENDOR/autoload.php crates/symfony/tests/recorded/slugs.json

require $argv[1];
$texts = array_keys(json_decode(file_get_contents($argv[2]), true, flags: \JSON_THROW_ON_ERROR));
$slugs = [];
foreach ($texts as $text) {
    $slugs[$text] = Behat\Transliterator\Transliterator::transliterate((string) $text);
}
echo json_encode($slugs, \JSON_PRETTY_PRINT | \JSON_UNESCAPED_UNICODE | \JSON_UNESCAPED_SLASHES), "\n";
