<?php
// Cases of `$text[$key]` and `isset($text[$key])`:
// crates/class/tests/data/string_offsets.json, a list of
// [text, key, element, isset].

$cases = [
    ['abc', 0],
    ['abc', 2],
    ['abc', 3],
    ['abc', -1],
    ['abc', -3],
    ['abc', -4],
    ['abc', '1'],
    ['', 0],
];
echo json_encode(array_map(static fn (array $case) => [...$case, @$case[0][$case[1]], isset($case[0][$case[1]])], $cases), \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
