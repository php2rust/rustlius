<?php
// Calls of functions of PHP. The test in crates/class/src/functions/mod.rs
// makes the same calls. A function that changes its first argument records
// its result and the changed argument.
//
//   php oracle/record_more_functions.php > crates/class/tests/data/more_functions.json

$list = ['b' => 1, 10 => 'x', 'a' => null, 9 => 'y', '1e1' => 2, '' => 3, 'B' => 4, -5 => 5];
$subjects = ['aXbXc', '', 'X', 'héllo wörld', "a'b\"c\\d\0e", '<a href="é">&amp;</a>'];
// More than 16 values: PHP sorts longer lists in another way.
$many = array_map(static fn (int $number) => str_repeat('x', $number * 7 % 5).$number, range(1, 40));
$calls = [
    ['array_replace', [1, 2, 'a' => 3], [1 => 'b', 'a' => [1]], [5 => 'c']], ['array_replace', [1]], ['array_replace', [], ['x' => null]],
    ['array_intersect_key', $list, ['a' => 1, 9 => 2, 'c' => 3]], ['array_intersect_key', $list, ['a' => 1, 9 => 2], ['a' => 0]], ['array_intersect_key', [1, 2, 3], []],
    ['hexdec', 'ff'], ['hexdec', '0x1A'], ['hexdec', ''], ['hexdec', '7fffffffffffffff'], ['hexdec', 'ffffffffffffffff'],
    ['md5', ''], ['md5', 'héllo'],
    ['is_object', 1], ['is_object', []], ['is_object', null],
    ['is_iterable', []], ['is_iterable', 'a'], ['is_iterable', null],
    ['is_numeric', '1e5'], ['is_numeric', ' 1'], ['is_numeric', '1 '], ['is_numeric', '1a'], ['is_numeric', ''], ['is_numeric', '.5'], ['is_numeric', 1.5], ['is_numeric', null], ['is_numeric', true], ['is_numeric', '0x1A'],
    ['str_repeat', 'ab', 3], ['str_repeat', 'ab', 0], ['str_repeat', 'ab', -1],
    ['strrpos', 'abcabc', 'b'], ['strrpos', 'abcabc', 'b', -3], ['strrpos', 'abcabc', 'b', 2], ['strrpos', 'abcabc', 'x'], ['strrpos', 'abcabc', 'b', 7], ['strrpos', 'abcabc', ''], ['strrpos', 'abcabc', 'bc', -2],
    ['stripos', 'ABCabc', 'b'], ['stripos', 'ABCabc', 'b', 2], ['stripos', 'ABCabc', 'x'], ['stripos', 'ABCabc', 'c', -1], ['stripos', 'ABC', 'b', 4],
    ['substr_count', 'abcabcabc', 'abc'], ['substr_count', 'aaaa', 'aa'], ['substr_count', 'abcabc', 'b', 2], ['substr_count', 'abcabc', 'b', -2], ['substr_count', 'abcabc', 'b', 0, 3], ['substr_count', 'abcabc', 'b', 1, -1], ['substr_count', 'abcabc', 'b', 0, 9], ['substr_count', 'abcabc', 'b', 3, -4], ['substr_count', 'abc', ''], ['substr_count', 'abc', 'a', 4],
    ['substr_replace', 'abcdef', 'X', 1], ['substr_replace', 'abcdef', 'X', 1, 2], ['substr_replace', 'abcdef', 'X', -2], ['substr_replace', 'abcdef', 'X', 1, -1], ['substr_replace', 'abcdef', 'X', 9], ['substr_replace', 'abcdef', 'X', 2, 0], ['substr_replace', 'abcdef', 'X', -9, 2],
    ['mb_strlen', 'héllo'], ['mb_strlen', ''], ['mb_strlen', 'héllo', 'UTF-8'],
    ['preg_replace_callback', '/[a-c]/', '@upper', 'abcabc'], ['preg_replace_callback', '/[a-c]/', '@upper', 'abcabc', 2], ['preg_replace_callback', '/(x)?(c)/', '@json', 'abc'], ['preg_replace_callback', '/é/u', '@upper', 'héé'],
    ['strcasecmp', 'abc', 'ABC'], ['strcasecmp', 'abc', 'Abz'], ['strcasecmp', 'abz', 'ABC'], ['strcasecmp', 'a', 'ABC'], ['strcasecmp', 'abc', ''], ['strcasecmp', 'é', 'É'], ['strcasecmp', 1, '1'],
    ['function_exists', 'strlen'], ['function_exists', 'StrLen'], ['function_exists', 'no_such_function'], ['function_exists', ''],
    ['date', 'Y-m-d H:i:s', 0], ['date', 'D, d M Y', 1700000000], ['date', 'U', -5], ['date', 'L N jS z', 951782400], ['date', '', 0],
    ['number_format', 1234.5], ['number_format', 1234567.891, 2], ['number_format', 1234567.891, 2, '.', ''], ['number_format', -0.4], ['number_format', -1234.567, 2, ',', ' '], ['number_format', 0.125, 2], ['number_format', 1.005, 2], ['number_format', 12], ['number_format', 999.999, 2, '.', ''],
    ['array_push', [1, 2], 3], ['array_push', [], 'a', 'b'], ['array_push', ['a' => 1, 5 => 2], null, [1]], ['array_push', [1]],
    ['ksort', $list], ['ksort', []], ['ksort', [3 => 'a', 1 => 'b', 2 => 'c']], ['ksort', ['b' => 1, 'a' => 2, 'C' => 3]],
    ['krsort', $list], ['krsort', [3 => 'a', 1 => 'b', 2 => 'c']], ['krsort', ['b' => 1, 'a' => 2, 'C' => 3]],
    ['array_splice', [1, 2, 3, 4], 1], ['array_splice', [1, 2, 3, 4], 1, 2], ['array_splice', [1, 2, 3, 4], -2, 1], ['array_splice', [1, 2, 3, 4], 1, -1], ['array_splice', [1, 2, 3, 4], 1, 0, ['a', 'b']], ['array_splice', [1, 2, 3, 4], 9, 1, 'x'], ['array_splice', ['a' => 1, 5 => 2, 'b' => 3], 1, 1, ['k' => 'n']], ['array_splice', [1, 2, 3], 0, null, [9]], ['array_splice', [1, 2, 3], -9, 1],
    ['preg_split', '/,/','a,b,,c'], ['preg_split', '/,/','a,b,,c',2], ['preg_split', '/,/','a,b,,c',-1,1], ['preg_split', '/,/',',a,,b,c',2,1], ['preg_split', '/(,)(x)?/','a,b,xc',-1,2], ['preg_split', '/(,)(x)?/','a,b,xc',-1,7], ['preg_split', '//','abc'], ['preg_split', '//','abc',-1,1], ['preg_split', '//','abc',2], ['preg_split', '/(x)?(,)/','a,bx,c',-1,2], ['preg_split', '/(x)?(,)/','a,bx,c',-1,6], ['preg_split', '/([a-z]+)|\s+/iu',"array<int, 'x'>",-1,7], ['preg_split', '/,/','',-1,0], ['preg_split', '/,/','',-1,1], ['preg_split', '/,/','a,b',0], ['preg_split', '/b/','abc',1], ['preg_split', '//',''], ['preg_split', '//','',-1,1], ['preg_split', '/x*/','axb'], ['preg_split', '/x*/','axxb',-1,7], ['preg_split', '/\\b/','ab cd',-1,1], ['preg_split', '//u','äb',-1,1],
    ['usort', [3, 1, 2], '@compare'], ['usort', [], '@compare'], ['usort', ['b' => 2, 'a' => 1], '@compare'],
    ['usort', ['bb', 'a', 'cc', 'b', 'dd', 'c'], '@length'], ['usort', ['bb', 'a', 'cc', 'b', 'dd', 'c'], '@longer'],
    ['usort', $many, '@length'], ['usort', $many, '@longer'], ['usort', $many, '@contradiction'],
];
foreach ($subjects as $subject) {
    $calls[] = ['rawurlencode', $subject];
    $calls[] = ['addslashes', $subject];
    $calls[] = ['htmlentities', $subject];
    $calls[] = ['htmlentities', $subject, 0];
}
$callbacks = [
    '@upper' => static fn (array $match) => mb_strtoupper($match[0]),
    '@json' => static fn (array $match) => json_encode($match),
    '@compare' => static fn ($a, $b) => $a <=> $b,
    '@length' => static fn ($a, $b) => strlen($a) <=> strlen($b),
    // answers `false` for "equal" and for "less"
    '@longer' => static fn ($a, $b) => strlen($a) > strlen($b),
    // says for two equal values that each comes first
    '@contradiction' => static fn ($a, $b) => strlen($a) > strlen($b) ? 1 : -1,
];

error_reporting(0);
$recorded = [];
foreach ($calls as $call) {
    $arguments = array_map(static fn ($value) => is_string($value) ? $callbacks[$value] ?? $value : $value, array_slice($call, 1));
    try {
        $changes = in_array($call[0], ['ksort', 'krsort', 'array_splice', 'array_push', 'usort'], true);
        $result = $call[0](...$arguments);
        $recorded[] = [...$call, $changes ? [$result, $arguments[0]] : $result];
    } catch (Throwable $e) {
        $recorded[] = [...$call, [$e::class, $e->getMessage()]];
    }
}
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR), "\n";
