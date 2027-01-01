<?php
declare(strict_types=1);

// Calls the methods of each model with made values and records what PHP gives.
// record_models.php CORE OUT: OUT/<crate>/<Class>.json

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";
Locale::setDefault('en');
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);

final class CannotMake extends Exception {}

final class Recorder
{
    private array $known = [];

    public function __construct(private readonly string $class) {}

    /** The id of an object, in the order in which the objects are seen. */
    private function id(object $object): int
    {
        $id = array_search($object, $this->known, true);
        if ($id === false) {
            $this->known[] = $object;
            $id = array_key_last($this->known);
        }

        return $id;
    }

    public function write(mixed $value): mixed
    {
        if ($value instanceof DateTimeInterface) {
            $isNow = abs($value->getTimestamp() - time()) < 86400;

            return ['date' => $isNow ? 'now' : $value->format('Y-m-d H:i:s'), 'class' => $value::class];
        }
        if ($value instanceof Doctrine\Common\Collections\Collection) {
            return ['collection' => $this->pairs($value->toArray())];
        }
        if (is_object($value)) {
            return ['class' => $value::class, 'id' => $this->id($value)];
        }
        if (is_float($value)) {
            return ['float' => var_export($value, true)];
        }

        return is_array($value) ? ['array' => $this->pairs($value)] : $value;
    }

    private function pairs(array $array): array
    {
        $pairs = [];
        foreach ($array as $key => $value) {
            $pairs[] = [$key, $this->write($value)];
        }

        return $pairs;
    }

    /** Makes a value of a type: the value, and how Rust makes it. */
    private function make(?ReflectionType $type, string $method): array
    {
        if ($type === null) {
            return [$text = self::pick(['text', 'other']), $text];
        }
        if ($type->allowsNull() && random(0, 4) === 0) {
            return [null, null];
        }
        if ($type instanceof ReflectionUnionType) {
            $types = $type->getTypes();
            $type = $types[random(0, count($types) - 1)];
        }
        if ($type instanceof ReflectionIntersectionType) {
            throw new CannotMake();
        }
        $name = $type->getName();
        switch ($name) {
            case 'null':
                return [null, null];
            case 'mixed':
            case 'string':
                $text = self::pick(['text', 'en_US', 'US', 'USD', '', '12', 'tax', 'ROLE_X', 'é-Ü']);

                return [$text, $text];
            case 'int':
                $number = random(-3, 250);

                return [$number, $number];
            case 'float':
                $number = self::pick([0.0, 0.23, 1.5]);

                return [$number, ['float' => var_export($number, true)]];
            case 'bool':
            case 'false':
                $flag = $name === 'bool' && random(0, 1) === 1;

                return [$flag, $flag];
            case 'array':
                $array = self::pick([[], ['a', 'b'], ['key' => 'value', 'number' => 3]]);

                return [$array, $this->write($array)];
            case 'DateTimeInterface':
            case 'DateTime':
            case 'DateTimeImmutable':
                $class = $name === 'DateTimeImmutable' ? $name : 'DateTime';
                $text = self::pick(['2020-02-29 10:11:12', '2035-01-02 03:04:05']);

                return [new $class($text), ['date' => $text, 'class' => $class]];
            case 'DateInterval':
                return [new DateInterval('PT2H'), ['interval' => 'PT2H']];
        }
        if ($name === 'Doctrine\Common\Collections\Collection') {
            return [new Doctrine\Common\Collections\ArrayCollection(), ['collection' => []]];
        }
        if (preg_match('/^(remove|has|get|is)/', $method) === 1) {
            $fitting = array_filter($this->known, static fn (object $object) => $object instanceof $name);
            if ($fitting !== [] && random(0, 3) !== 0) {
                $object = self::pick(array_values($fitting));

                return [$object, ['object' => $this->id($object)]];
            }
        }
        foreach ([str_replace('\Component\\' . (explode("\\", $name)[2] ?? "") . '\\', '\Component\Core\\', $name), $name] as $class) {
            $class = preg_replace('/Interface$/', '', $class);
            if (class_exists($class) && (new ReflectionClass($class))->isInstantiable() && is_a($class, $name, true)) {
                return $this->object($class);
            }
        }

        throw new CannotMake();
    }

    public function object(string $class): array
    {
        $constructor = (new ReflectionClass($class))->getConstructor();
        [$values, $texts] = $this->arguments($constructor, '__construct');
        $object = new $class(...$values);

        return [$object, ['new' => $class, 'args' => $texts, 'id' => $this->id($object)]];
    }

    private function arguments(?ReflectionMethod $method, string $name): array
    {
        $values = $texts = [];
        foreach ($method?->getParameters() ?? [] as $parameter) {
            if ($parameter->isOptional() && random(0, 2) === 0) {
                break;
            }
            [$values[], $texts[]] = $this->make($parameter->getType(), $name);
        }

        return [$values, $texts];
    }

    private static function pick(array $values): mixed
    {
        return $values[random(0, count($values) - 1)];
    }

    private function step(object $object, ReflectionMethod $method): ?array
    {
        try {
            [$values, $texts] = $this->arguments($method, $method->name);
        } catch (CannotMake) {
            return null;
        }
        $step = ['call' => $method->name, 'args' => $texts];
        try {
            $result = $method->invoke($object, ...$values);
            // A random text has only the same length.
            $step['gives'] = $method->name === 'getHash' ? null : $this->write($result);
            if ($method->name === 'getHash') {
                $step['length'] = strlen((string) $result);
            }
        } catch (Throwable $error) {
            if (str_contains($error->getMessage(), '{closure')) {
                // The types of the closures in the methods are not in the Rust code.
                return $step + ['closure' => true];
            }
            $message = preg_replace(['/, called in .*$/s', '~ in "\S*/Resources/data/~'], ['', ' in "'], $error->getMessage());
            $step['throws'] = [$error::class, $message];
        }

        return $step;
    }

    public function record(): array
    {
        [$object, $start] = $this->object($this->class);
        $methods = array_values(array_filter(
            (new ReflectionClass($this->class))->getMethods(ReflectionMethod::IS_PUBLIC),
            static fn (ReflectionMethod $method) => !$method->isConstructor(),
        ));
        $getters = array_filter($methods, static fn (ReflectionMethod $method) => $method->getNumberOfParameters() === 0 && preg_match('/^(get|is|has|can|_)/', $method->name) === 1);
        $steps = [];
        for ($round = 0; $round < 3; ++$round) {
            $order = $methods;
            for ($i = count($order) - 1; $i > 0; --$i) {
                $j = random(0, $i);
                [$order[$i], $order[$j]] = [$order[$j], $order[$i]];
            }
            foreach ([...$order, ...$getters] as $method) {
                $steps[] = $this->step($object, $method);
            }
        }

        return ['start' => $start, 'steps' => array_values(array_filter($steps))];
    }
}

/** The same numbers at each run. */
function random(int $min, int $max): int
{
    return mt_rand($min, $max);
}

$flags = JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE;
$places = [["$core/vendor/sylius/resource-bundle/src/Component/src/Model", 'resource', 'Sylius\Resource\Model'], ["$core/src/Sylius/Bundle/PayumBundle/Model", 'shop-payum-bundle', 'Sylius\Bundle\PayumBundle\Model']];
foreach (glob("$core/src/Sylius/Component/*/Model") as $folder) {
    $component = basename(dirname($folder));
    $places[] = [$folder, strtolower($component), "Sylius\\Component\\$component\\Model"];
}
foreach ($places as [$folder, $crate, $namespace]) {
    foreach (glob("$folder/*.php") as $file) {
        $class = $namespace . '\\' . basename($file, '.php');
        if (!class_exists($class) || !(new ReflectionClass($class))->isInstantiable()) {
            continue;
        }
        mt_srand(crc32($class));
        @mkdir("$out/$crate", 0o777, true);
        $lines = (new Recorder($class))->record();
        $text = '{"start":' . json_encode($lines['start'], $flags) . ",\"steps\":[\n" . implode(",\n", array_map(static fn (array $step) => json_encode($step, $flags), $lines['steps'])) . "\n]}\n";
        file_put_contents("$out/$crate/" . basename($file, '.php') . '.json', $text);
        echo $class, ' ', count($lines['steps']), ' ', count(array_filter($lines['steps'], static fn (array $step) => isset($step['throws']))), "\n";
    }
}
