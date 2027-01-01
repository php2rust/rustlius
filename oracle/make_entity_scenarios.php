<?php

// Makes two scenarios for each entity, from the mapping: one inserts it with a
// value for each field and each association, and changes every second field;
// the other one removes it.
//
// make_entity_scenarios.php CORE OUT

declare(strict_types=1);

use Doctrine\ORM\Mapping\ClassMetadata;
use Doctrine\ORM\Mapping\ManyToManyOwningSideMapping;
use Doctrine\ORM\Mapping\ToOneOwningSideMapping;

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$core/.env", 'prod');
$kernel = new App\Kernel('prod', false);
$kernel->boot();

final class Maker
{
    /** @var list<array<mixed>> */
    public array $steps = [];
    private int $count = 0;

    public function __construct(private Doctrine\ORM\EntityManagerInterface $manager)
    {
    }

    /** The name of a new entity with its fields and what it needs. */
    public function make(ClassMetadata $class, bool $withOptional): string
    {
        $number = ++$this->count;
        $name = "e$number";
        $given = [];
        $arguments = [];
        foreach ($class->getReflectionClass()->getConstructor()?->getParameters() ?? [] as $parameter) {
            if (!$parameter->isOptional()) {
                $given[] = $parameter->getName();
                $arguments[] = $this->argument($parameter);
            }
        }
        $this->steps[] = ['new', $name, $class->getName(), ...$arguments];
        foreach (['setCurrentLocale', 'setFallbackLocale'] as $method) {
            if ($class->getReflectionClass()->hasMethod($method)) {
                $this->steps[] = ['call', $name, $method, 'en_US'];
            }
        }
        if ($class->getReflectionClass()->hasMethod('setTranslatable') && $class->getReflectionClass()->hasMethod('setLocale')) {
            // Its entity keeps the translation by its locale.
            $this->steps[] = ['call', $name, 'setLocale', 'en_US'];
            $given[] = 'locale';
        }
        $parts = [];
        foreach ($class->associationMappings as $field => $association) {
            if (in_array($field, $given, true)) {
                continue;
            }
            if ($association instanceof ToOneOwningSideMapping) {
                // A shop user keeps its email in the customer.
                $needed = 'customer' === $field || [] !== array_filter($association->joinColumns, static fn ($column) => false === $column->nullable);
                if (($needed || $withOptional) && is_a($class->getName(), $association->targetEntity, true) === false) {
                    $target = $this->make($this->concrete($association->targetEntity), false);
                    $parts[] = $this->give($class, $name, $field, "@$target");
                }
            } elseif ($association instanceof ManyToManyOwningSideMapping && $withOptional) {
                $target = $this->make($this->concrete($association->targetEntity), false);
                foreach ((new Symfony\Component\String\Inflector\EnglishInflector())->singularize($field) as $one) {
                    if ($class->getReflectionClass()->hasMethod('add' . ucfirst($one))) {
                        $parts[] = ['call', $name, 'add' . ucfirst($one), "@$target"];
                        break;
                    }
                }
            }
        }
        array_push($this->steps, ...$parts);
        $this->fields($class, $name, array_diff($class->getFieldNames(), $given), $number);
        $this->steps[] = ['persist', $name];

        return $name;
    }

    /** @param list<string> $fields */
    public function fields(ClassMetadata $class, string $name, array $fields, int $number): void
    {
        foreach ($fields as $field) {
            if (!$class->isIdentifier($field) && $field !== $class->versionField) {
                $this->steps[] = $this->give($class, $name, $field, self::value($class->getFieldMapping($field), $number));
            }
        }
    }

    private function argument(ReflectionParameter $parameter): mixed
    {
        $type = $parameter->getType()->getName();

        return match (true) {
            'int' === $type => $this->count,
            is_a($type, DateTimeInterface::class, true) => 'date:2022-03-04 05:06:07',
            default => '@' . $this->make($this->concrete($type), false),
        };
    }

    private function concrete(string $name): ClassMetadata
    {
        return $this->manager->getClassMetadata($name);
    }

    /** With the setter, when there is one for this value. */
    private function give(ClassMetadata $class, string $name, string $field, mixed $value): array
    {
        $setter = 'set' . ucfirst($field);
        $reflection = $class->getReflectionClass();
        $hasSetter = $reflection->hasMethod($setter)
            && $reflection->getMethod($setter)->isPublic()
            && 1 === $reflection->getMethod($setter)->getNumberOfParameters();

        if ($hasSetter && 'float' === $reflection->getMethod($setter)->getParameters()[0]->getType()?->getName()) {
            $value = (float) $value;
        }

        return $hasSetter ? ['call', $name, $setter, $value] : ['set', $name, $field, $value];
    }

    private static function value(Doctrine\ORM\Mapping\FieldMapping $field, int $number): mixed
    {
        // The entity refuses other values.
        if ('variantSelectionMethod' === $field->fieldName) {
            return 0 === $number % 2 ? 'choice' : 'match';
        }
        $short = null !== $field->length && $field->length < 20;

        return match ($field->type) {
            'integer', 'smallint', 'bigint' => 10 + $number,
            'float' => $number + 0.25,
            'decimal' => "$number.5",
            'boolean' => 1 === $number % 2,
            'json', 'object' => ['number' => $number, 'list' => [1, 'two', null, 2.5], 'text' => 'é/"'],
            'datetime' => sprintf('date:2022-03-04 05:06:%02d', $number),
            'datetime_immutable' => sprintf('immutable:2022-03-04 05:06:%02d', $number),
            'date' => sprintf('date:2022-03-%02d', $number),
            'string', 'text' => $short ? substr("$number$field->fieldName", 0, $field->length) : "$field->fieldName $number",
            default => throw new LogicException("No value for $field->type of $field->fieldName."),
        };
    }
}

$manager = $kernel->getContainer()->get('doctrine.orm.entity_manager');
foreach ($manager->getMetadataFactory()->getAllMetadata() as $class) {
    if ($class->isMappedSuperclass || $class->getReflectionClass()->isAbstract()) {
        continue;
    }
    $maker = new Maker($manager);
    $name = $maker->make($class, true);
    $start = [...$maker->steps, ['flush'], ['clear'], ['find', 'found', $class->getName(), new stdClass()]];
    $maker->steps = [];
    $fields = array_filter(array_values($class->getFieldNames()), static fn (int $index) => 1 === $index % 2, ARRAY_FILTER_USE_KEY);
    $maker->fields($class, 'found', array_values($fields), 42);
    $file = strtolower(preg_replace('/(?<=[a-z])(?=[A-Z])/', '_', $class->getReflectionClass()->getShortName()));
    $write = static function (string $file, array $steps) use ($out): void {
        $lines = array_map(static fn (array $step) => '  ' . json_encode($step, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR), $steps);
        file_put_contents("$out/entity_$file.json", "[\n" . implode(",\n", $lines) . "\n]\n");
    };
    $write($file, [...$start, ...$maker->steps, ['flush'], ['clear'], ['find', 'found', $class->getName(), new stdClass()]]);
    $write("{$file}_removed", [...$start, ['remove', 'found'], ['flush']]);
}
