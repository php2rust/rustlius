<?php

/**
 * Records `[...$value]` for arrays and iterators: each case is the elements,
 * whether they come from an iterator, and the result of PHP.
 *
 *   php oracle/record_unpacked.php > crates/class/tests/data/unpacked.json
 */

$cases = [];
foreach ([[], [3 => 'a', 7 => 'b'], ['x' => 1, 'y' => [2]], [5 => 'a', 'x' => 'b', 2 => null]] as $elements) {
    $cases[] = [$elements, false, [...$elements]];
    $cases[] = [$elements, true, [...new ArrayIterator($elements)]];
}
echo json_encode($cases, \JSON_PRETTY_PRINT), "\n";
