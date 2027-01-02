<?php
// Serialized objects. The tests in crates/class/src/unserialize.rs declare
// the same classes.
//
//   php oracle/record_serialized.php > crates/class/tests/data/serialized.json

namespace Serialized;

class Parcel
{
    public $name = 'none';
    protected array $parts = [];
    private ?Parcel $inner = null;

    public function __construct(string $name, array $parts, ?Parcel $inner)
    {
        $this->name = $name;
        $this->parts = $parts;
        $this->inner = $inner;
    }
}

class Waking
{
    private $state = 'asleep';

    public function __wakeup(): void
    {
        $this->state .= ', awake';
    }
}

class Own
{
    private $value = 1;

    public function __serialize(): array
    {
        return ['v' => $this->value];
    }

    public function __unserialize(array $data): void
    {
        $this->value = $data['v'] + 1;
    }
}

$parcel = new Parcel('outer', ['a' => 1, 2 => true], new Parcel('inner', [null], null));
// Its part and the part of that part know the parcel.
$parts = new \ReflectionProperty(Parcel::class, 'parts');
$ring = new Parcel('ring', [], new Parcel('part', [], null));
$parts->setValue($ring, [$ring, new Parcel('other part', ['parent' => $ring], null)]);
$recorded = [];
foreach (['contains_itself' => $ring, 'properties' => $parcel, 'same_object_twice' => [$parcel, $parcel], 'wakeup' => new Waking(), 'own_methods' => new Own()] as $name => $value) {
    $data = serialize($value);
    $recorded[$name] = [base64_encode($data), base64_encode(serialize(unserialize($data)))];
}
$data = serialize([new Waking(), new Own()]);
$recorded['one_class_allowed'] = [base64_encode($data), base64_encode(serialize(unserialize($data, ['allowed_classes' => [Waking::class]])))];
echo json_encode($recorded, JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
