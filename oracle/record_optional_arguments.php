<?php
// Calls with the arguments that are optional. The test in
// crates/class/src/functions/text.rs makes the same calls.
//
//   php oracle/record_optional_arguments.php > crates/class/tests/data/optional_arguments.json

$callbacks = [
    '@join' => static fn (...$arguments) => implode('-', array_map(json_encode(...), $arguments)),
    '@without_a' => static fn (...$arguments) => !str_contains(implode('-', $arguments), 'a'),
];
$words = ['a' => 'b', 'b' => 'a', 'c' => 'c', 3 => 'd', 4 => '', 5 => '0'];
$text = '<a href="x">\'&amp; &#39; &#x27; &nbsp; &unknown; &1; &; & &lt;/a>';
$calls = [
    ['dirname', '/a/b/c', 1], ['dirname', '/a/b/c', 2], ['dirname', '/a/b/c', 9], ['dirname', 'a/b//c/', 2], ['dirname', 'vendor://a/b/c', 2], ['dirname', 'a', 2], ['dirname', 'a', 0],
    ['array_filter', $words], ['array_filter', $words, null, 2], ['array_filter', $words, '@without_a'], ['array_filter', $words, '@without_a', 0], ['array_filter', $words, '@without_a', 1], ['array_filter', $words, '@without_a', 2],
    ['array_keys', $words, 'a'], ['array_keys', $words, 0], ['array_keys', $words, 0, true], ['array_keys', $words, '0', true], ['array_keys', [1, '1', 1.0, true, null], 1], ['array_keys', [1, '1', 1.0, true, null], null], ['array_keys', [1, '1', 1.0, true, null], 1, true],
    ['array_map', '@join', $words], ['array_map', '@join', $words, [1, 2]], ['array_map', '@join', [1], $words, [true]], ['array_map', null, $words], ['array_map', null, $words, [1, 2]],
    ['strpos', 'abcabc', 'a', 1], ['strpos', 'abcabc', 'c', -1], ['strpos', 'abcabc', 'a', -2], ['strpos', 'abcabc', 'a', 6], ['strpos', 'abcabc', '', 6], ['strpos', 'abcabc', 'a', 7], ['strpos', 'abcabc', 'a', -7],
    ['array_unique', ['1', 1, 'a', 'A', null, '', false, 1.0]], ['array_unique', ['1', 1, 'a', 'A', null, '', false, 1.0], 2], ['array_unique', ['01', 1, 'x', '1', 'x'], 0], ['array_unique', [[1], [1], [2]], 0],
];
foreach ([0, 2, 3, 8, 11, 48, 51, 59] as $flags) {
    $calls[] = ['htmlspecialchars', $text, $flags, 'UTF-8'];
    $calls[] = ['htmlspecialchars', $text, $flags, 'UTF-8', false];
}

error_reporting(0);
$recorded = [];
foreach ($calls as $call) {
    $arguments = array_map(static fn ($value) => is_string($value) ? $callbacks[$value] ?? $value : $value, array_slice($call, 1));
    try {
        $recorded[] = [...$call, $call[0](...$arguments)];
    } catch (Throwable $e) {
        $recorded[] = [...$call, [$e::class, $e->getMessage()]];
    }
}
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR), "\n";
