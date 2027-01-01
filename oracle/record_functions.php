<?php
// The names of the functions of PHP, its extensions and the libraries of the
// shop, for `is_callable()`: crates/class/data/functions.json.
//
//   php record_functions.php > functions.json

require '/tmp/sylius/core/vendor/autoload.php';

$functions = get_defined_functions();
$names = array_map(strtolower(...), [...$functions['internal'], ...$functions['user']]);
sort($names);
echo json_encode($names, \JSON_PRETTY_PRINT | \JSON_UNESCAPED_SLASHES | \JSON_THROW_ON_ERROR), "\n";
