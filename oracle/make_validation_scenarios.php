<?php

// Makes one scenario for each bundle that checks the objects of its validation
// files: without values, and with texts and numbers that are too small, too
// large or wrong.
//
// make_validation_scenarios.php CORE OUT

declare(strict_types=1);

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";

const TEXTS = ['small' => 'a', 'large' => 'x', 'wrong' => '<not valid>'];
const INTEGERS = ['small' => 0, 'large' => 3000000000, 'wrong' => -5];
const FLOATS = ['small' => 0.0, 'large' => 3000000000.5, 'wrong' => -0.5];

/** A value of one kind for a parameter, or null without one. */
function value_of(ReflectionParameter $parameter, string $kind): ?array
{
    $type = $parameter->getType();
    $name = $type instanceof ReflectionNamedType ? $type->getName() : '';

    return match (true) {
        'string' === $name => ['large' === $kind ? str_repeat(TEXTS[$kind], 300) : TEXTS[$kind]],
        'int' === $name => [INTEGERS[$kind]],
        'float' === $name => [FLOATS[$kind]],
        'array' === $name => [[]],
        'bool' === $name => ['small' === $kind],
        $type?->allowsNull() => [null],
        default => null,
    };
}

/** The steps that make an object with values of one kind and check it. */
function steps_for(ReflectionClass $class, string $kind, string $object, array $groups): array
{
    $constructor = $class->getConstructor();
    $arguments = [];
    foreach ($constructor?->getParameters() ?? [] as $parameter) {
        $value = value_of($parameter, 'empty' === $kind ? 'small' : $kind);
        if (null === $value && $parameter->isOptional()) {
            break;
        }
        if (null === $value) {
            return [];
        }
        $arguments[] = $value[0];
    }
    $steps = [['new', $object, $class->name, ...$arguments]];
    foreach (['setCurrentLocale', 'setFallbackLocale'] as $method) {
        if ($class->hasMethod($method)) {
            $steps[] = ['call', $object, $method, 'en_US'];
        }
    }
    foreach ('empty' === $kind ? [] : $class->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        if (!preg_match('/^set[A-Z]/', $method->name) || 1 !== $method->getNumberOfParameters() || str_ends_with($method->name, 'Locale')) {
            continue;
        }
        $value = value_of($method->getParameters()[0], $kind);
        if (null !== $value && null !== $value[0]) {
            $steps[] = ['try', $object, $method->name, $value[0]];
        }
    }
    $steps[] = ['violations', $object, $groups];

    return $steps;
}

$groups = [];
$bundles = [];
foreach (glob("$core/src/Sylius/Bundle/*/Resources/config/validation/*.xml") as $file) {
    $mapping = simplexml_load_file($file);
    $name = (string) $mapping->class['name'];
    preg_match_all('/>\s*(sylius\w*)\s*</', file_get_contents($file), $found);
    $groups[$name] = array_values(array_unique([...$groups[$name] ?? [], ...$found[1]]));
    $bundles[basename(dirname($file, 4))][$name] = true;
}
// A model of the shop has the rules of its parents too.
foreach (['Address', 'AdminUser', 'Channel', 'Customer', 'Order', 'OrderItem', 'Payment', 'PaymentMethod', 'Product', 'ProductVariant', 'Promotion', 'PromotionCoupon', 'ShippingMethod', 'ShopUser', 'TaxRate', 'Taxon'] as $name) {
    $bundles['CoreBundle']["Sylius\\Component\\Core\\Model\\$name"] = true;
}
foreach ($bundles as $bundle => $names) {
    $steps = [['include', 'parts/shop.json']];
    foreach (array_keys($names) as $name) {
        $class = new ReflectionClass($name);
        if (!$class->isInstantiable()) {
            continue;
        }
        $used = [];
        for ($one = $class; $one; $one = $one->getParentClass()) {
            $used = [...$used, ...$groups[$one->name] ?? []];
        }
        foreach (['empty', 'small', 'large', 'wrong'] as $kind) {
            $object = '$' . lcfirst($class->getShortName()) . "_$kind";
            array_push($steps, ...steps_for($class, $kind, $object, array_values(array_unique($used)) ?: ['sylius']));
        }
    }
    $lines = array_map(static fn (array $step) => '  ' . json_encode($step, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION | JSON_THROW_ON_ERROR), $steps);
    $file = strtolower(str_replace('Bundle', '', $bundle));
    file_put_contents("$out/check_$file.json", "[\n" . implode(",\n", $lines) . "\n]\n");
}
