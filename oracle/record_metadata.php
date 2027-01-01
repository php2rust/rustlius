<?php
declare(strict_types=1);

// Writes what the entity manager of the shop knows of each entity.
// record_metadata.php CORE OUT

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$core/.env", 'prod');
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
$kernel = new App\Kernel('prod', false);
$kernel->boot();
$manager = $kernel->getContainer()->get('doctrine.orm.entity_manager');

function plain(mixed $value): mixed
{
    if ($value instanceof UnitEnum) {
        return $value::class . '::' . $value->name;
    }
    if (is_object($value)) {
        return $value::class;
    }

    return is_array($value) ? array_map(plain(...), $value) : $value;
}

function without_empty(array $mapping): array
{
    return array_filter($mapping, static fn (mixed $value) => $value !== null && $value !== [] && $value !== false);
}

$all = [];
foreach ($manager->getMetadataFactory()->getAllMetadata() as $class) {
    $fields = array_map(static fn ($field) => without_empty(plain((array) $field)), $class->fieldMappings);
    $associations = array_map(static function ($association) {
        $mapping = without_empty(plain($association->toArray()));
        foreach ($mapping['joinColumns'] ?? [] as $i => $column) {
            $mapping['joinColumns'][$i] = without_empty(plain((array) $association->joinColumns[$i]));
        }

        return ['class' => $association::class] + $mapping;
    }, $class->associationMappings);
    $all[$class->name] = [
        'root' => $class->rootEntityName,
        'repository' => $class->customRepositoryClassName,
        'mappedSuperclass' => $class->isMappedSuperclass,
        'embedded' => $class->isEmbeddedClass,
        'readOnly' => $class->isReadOnly,
        'parents' => $class->parentClasses,
        'subclasses' => $class->subClasses,
        'identifier' => $class->identifier,
        'inheritance' => $class->inheritanceType,
        'generator' => $class->generatorType,
        'idGenerator' => $class->idGenerator::class,
        'sequence' => $class->sequenceGeneratorDefinition,
        'table' => $class->table,
        'discriminator' => $class->discriminatorColumn === null ? null : without_empty(plain((array) $class->discriminatorColumn)),
        'discriminatorMap' => $class->discriminatorMap,
        'discriminatorValue' => $class->discriminatorValue,
        'callbacks' => $class->lifecycleCallbacks,
        'listeners' => $class->entityListeners,
        'tracking' => $class->changeTrackingPolicy,
        'versioned' => $class->isVersioned,
        'versionField' => $class->versionField,
        'columns' => $class->columnNames,
        'fieldNames' => $class->fieldNames,
        'fields' => $fields,
        'associations' => $associations,
    ];
}
ksort($all);
file_put_contents($out, json_encode($all, JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES) . "\n");
echo count($all), " entities\n";
