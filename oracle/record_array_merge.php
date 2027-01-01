<?php
// Cases of `array_merge_recursive()`: crates/class/tests/data/array_merge.json,
// a list of [first, second, result].

$cases = [
    [['a' => 1], ['a' => 2]],
    [['a' => 1], ['a' => null]],
    [['a' => null], ['a' => 1]],
    [['a' => null], ['a' => null]],
    [['a' => null], ['a' => [1]]],
    [['a' => [1]], ['a' => null]],
    [['a' => [1, 2]], ['a' => [3]]],
    [['a' => ['b' => 1]], ['a' => ['b' => 2, 'c' => 3]]],
    [['a' => ['b' => 1]], ['a' => 'x']],
    [['a' => 'x'], ['a' => ['b' => 1]]],
    [[5 => 'x', 'k' => 'y'], [5 => 'z']],
    [[], ['a' => 1]],
    [['a' => 1], []],
];
echo json_encode(array_map(static fn (array $case) => [...$case, array_merge_recursive(...$case)], $cases), \JSON_PRETTY_PRINT | \JSON_THROW_ON_ERROR), "\n";
