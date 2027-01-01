<?php

// `round()` with each of its four modes: the number, the precision, the mode
// and the result.
//
//   php oracle/record_round.php > crates/class/tests/data/round.json

$cases = [];
foreach ([1, 2, 3, 4] as $mode) {
    foreach ([[-7.5, 0], [6.5, 0], [0.075, 2], [-7.4, 0], [3, 0]] as [$number, $precision]) {
        $cases[] = [$number, $precision, $mode, round($number, $precision, $mode)];
    }
}
echo json_encode($cases, \JSON_PRESERVE_ZERO_FRACTION | \JSON_THROW_ON_ERROR), "\n";
