<?php
// Steps with an ArrayObject, and with a class that extends it. The test in
// crates/class/src/array_object.rs does the same steps.
//
//   php oracle/record_array_object.php > crates/class/tests/data/array_object.json

class Loud extends ArrayObject
{
    public function offsetSet(mixed $key, mixed $value): void
    {
        parent::offsetSet($key, is_string($value) ? strtoupper($value) : $value);
    }
}

$steps = [
    ['get', 'a'], ['get', 'n'], ['isset', 'a'], ['isset', 'n'], ['isset', 'x'], ['exists', 'n'], ['exists', 'x'],
    ['set', 'b', 'text'], ['push', 'next'], ['append', 'last'], ['set', 7, 'seven'], ['push', 'eight'], ['set', '9', 'nine'],
    ['unset', 'a'], ['unset', 'x'], ['count'], ['empty', 'n'], ['empty', 'b'], ['copy'], ['exchange', ['z' => 1]], ['copy'], ['count'],
];
$recorded = [];
foreach ([ArrayObject::class, Loud::class] as $class) {
    $object = new $class(['a' => 1, 'n' => null]);
    foreach ($steps as $step) {
        [$name, $key, $value] = $step + [1 => null, 2 => null];
        $result = match ($name) {
            'get' => $object[$key],
            'isset' => isset($object[$key]),
            'empty' => empty($object[$key]),
            'exists' => $object->offsetExists($key),
            'set' => $object[$key] = $value,
            'push' => $object[] = $key,
            'append' => $object->append($key),
            'unset' => (function () use ($object, $key) { unset($object[$key]); })(),
            'count' => count($object),
            'copy' => $object->getArrayCopy(),
            'exchange' => $object->exchangeArray($key),
        };
        $all = [];
        foreach ($object as $k => $v) {
            $all[] = [$k, $v];
        }
        $recorded[] = ['class' => $class, 'step' => $step, 'result' => $result, 'elements' => $all];
    }
}
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
