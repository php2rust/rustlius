<?php
// Writes the PHP service files of a bundle or an application as YAML,
// which the ported Kernel loads without a Rust port of each file.
//
// Each file runs in Symfony's own PhpFileLoader. Its import() lines stay
// imports; the services, aliases and parameters that it declares become
// YAML. Then Symfony's own YamlFileLoader loads the result, and both
// containers must have the same XML dump, or the program stops with an
// error for that file.
//
// What YAML cannot say, or what depended on this install (a condition on
// a class), is listed on the standard error output.
//
// Usage: php php_services_to_yaml.php SITE DIRECTORY OUT [ENVIRONMENT [PARAMETERS]]
//
// PARAMETERS is a JSON object: parameters that a file reads while it
// runs, with the values of this install.

ini_set('display_errors', 'stderr');
ini_set('memory_limit', '-1');
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
[, $site, $directory, $out] = $argv;
$environment = $argv[4] ?? 'prod';
$given = json_decode($argv[5] ?? '{}', true, flags: JSON_THROW_ON_ERROR);
require "$site/vendor/autoload.php";

use Symfony\Component\Config\FileLocator;
use Symfony\Component\DependencyInjection\Alias;
use Symfony\Component\DependencyInjection\Argument\AbstractArgument;
use Symfony\Component\DependencyInjection\Argument\IteratorArgument;
use Symfony\Component\DependencyInjection\Argument\ServiceClosureArgument;
use Symfony\Component\DependencyInjection\Argument\ServiceLocatorArgument;
use Symfony\Component\DependencyInjection\Argument\TaggedIteratorArgument;
use Symfony\Component\DependencyInjection\ChildDefinition;
use Symfony\Component\DependencyInjection\ContainerBuilder;
use Symfony\Component\DependencyInjection\ContainerInterface;
use Symfony\Component\DependencyInjection\Definition;
use Symfony\Component\DependencyInjection\Dumper\XmlDumper;
use Symfony\Component\DependencyInjection\Loader\PhpFileLoader;
use Symfony\Component\DependencyInjection\Loader\YamlFileLoader;
use Symfony\Component\DependencyInjection\ParameterBag\ParameterBag;
use Symfony\Component\DependencyInjection\Reference;
use Symfony\Component\ExpressionLanguage\Expression;
use Symfony\Component\Yaml\Tag\TaggedValue;
use Symfony\Component\Yaml\Yaml;

/** Runs one file and keeps its imports in the place of following them. */
final class OneFileLoader extends PhpFileLoader
{
    public array $imports = [];
    /** An import came after a service: YAML loads the imports first. */
    public bool $late = false;

    public function import(mixed $resource, ?string $type = null, bool|string $ignoreErrors = false, ?string $sourceResource = null, $exclude = null): mixed
    {
        $this->late = $this->late || count($this->container->getDefinitions()) > 1 || [] !== array_diff_key($this->container->getParameterBag()->all(), $GLOBALS['given']);
        $this->imports[] = array_filter([
            'resource' => preg_replace('/\.php$/', '.yaml', $resource),
            'type' => $type,
            'ignore_errors' => $ignoreErrors,
            'exclude' => $exclude,
        ], static fn ($value) => null !== $value && false !== $value);

        return null;
    }
}

/** The YAML of one container. */
final class Writer
{
    public array $notes = [];

    public function container(ContainerBuilder $container, array $imports): array
    {
        $content = [];
        if ($imports) {
            $content['imports'] = $imports;
        }
        if ($parameters = $container->getParameterBag()->all()) {
            $content['parameters'] = $this->value($parameters);
        }
        foreach ($container->getDefinitions() as $id => $definition) {
            if ('service_container' !== $id) {
                $content['services'][$id] = $this->definition($definition) ?: null;
            }
        }
        foreach ($container->getAliases() as $id => $alias) {
            $content['services'][$id] = $this->alias($alias);
        }

        return $content;
    }

    private function alias(Alias $alias): string|array
    {
        if (!$alias->isPublic() && !$alias->isDeprecated()) {
            return "@$alias";
        }

        return array_filter([
            'alias' => (string) $alias,
            'public' => $alias->isPublic(),
            'deprecated' => $alias->isDeprecated() ? array_filter($alias->getDeprecation('%alias_id%')) : null,
        ]);
    }

    private function definition(Definition $definition): array
    {
        if ($definition->getErrors()) {
            throw new LogicException('a definition has errors');
        }
        $tags = [];
        foreach ($definition->getTags() as $name => $all) {
            foreach ($all as $attributes) {
                $tags[] = match (true) {
                    !$attributes => $name,
                    isset($attributes['name']) || 1 === count($attributes) && is_array(reset($attributes)) => [$name => $attributes],
                    default => ['name' => $name, ...$attributes],
                };
            }
        }
        $decorated = $definition->getDecoratedService();
        $factory = $definition->getFactory();
        $calls = [];
        foreach ($definition->getMethodCalls() as $call) {
            $arguments = $this->value($call[1]);
            $calls[] = [$call[0] => ($call[2] ?? false) ? new TaggedValue('returns_clone', $arguments) : $arguments];
        }

        return array_filter([
            'parent' => $definition instanceof ChildDefinition ? $definition->getParent() : null,
            'class' => $definition->getClass(),
            'abstract' => $definition->isAbstract() ?: null,
            'synthetic' => $definition->isSynthetic() ?: null,
            'public' => $definition->isPrivate() ? null : $definition->isPublic(),
            'shared' => $definition->isShared() ? null : false,
            'lazy' => $definition->isLazy() ?: null,
            'autowire' => $definition->isAutowired() ?: null,
            'autoconfigure' => $definition->isAutoconfigured() ?: null,
            'file' => $definition->getFile(),
            'deprecated' => $definition->isDeprecated() ? array_filter($definition->getDeprecation('%service_id%')) : null,
            'decorates' => $decorated[0] ?? null,
            'decoration_inner_name' => $decorated[1] ?? null,
            'decoration_priority' => ($decorated[2] ?? 0) ?: null,
            'decoration_on_invalid' => match ($decorated[3] ?? null) {
                ContainerInterface::IGNORE_ON_INVALID_REFERENCE => 'ignore',
                ContainerInterface::NULL_ON_INVALID_REFERENCE => 'null',
                default => null,
            },
            'factory' => null === $factory ? null : $this->callable($factory),
            'configurator' => null === $definition->getConfigurator() ? null : $this->callable($definition->getConfigurator()),
            'arguments' => $this->value($definition->getArguments()) ?: null,
            'properties' => $this->value($definition->getProperties()) ?: null,
            'calls' => $calls ?: null,
            'tags' => $tags ?: null,
        ], static fn ($value) => null !== $value);
    }

    private function callable(string|array|Reference $callable): string|array
    {
        return is_array($callable) ? [$this->value($callable[0]), $callable[1]] : $this->value($callable);
    }

    private function value(mixed $value): mixed
    {
        return match (true) {
            is_array($value) => array_map($this->value(...), $value),
            // A text is not a reference.
            is_string($value) => str_starts_with($value, '@') ? "@$value" : $value,
            $value instanceof Reference => $this->reference($value),
            $value instanceof Expression => "@=$value",
            $value instanceof UnitEnum => new TaggedValue('php/enum', $value::class.'::'.$value->name),
            $value instanceof AbstractArgument => new TaggedValue('abstract', $value->getText()),
            $value instanceof Definition => new TaggedValue('service', $this->definition($value)),
            $value instanceof ServiceClosureArgument => new TaggedValue('service_closure', $this->value($value->getValues()[0])),
            $value instanceof TaggedIteratorArgument => new TaggedValue('tagged_iterator', $this->tagged($value)),
            $value instanceof ServiceLocatorArgument && $value->getTaggedIteratorArgument() => new TaggedValue('tagged_locator', $this->tagged($value->getTaggedIteratorArgument())),
            $value instanceof ServiceLocatorArgument => new TaggedValue('service_locator', $this->value($value->getValues())),
            $value instanceof IteratorArgument => new TaggedValue('iterator', $this->value($value->getValues())),
            is_object($value) => throw new LogicException('no YAML for '.$value::class),
            default => $value,
        };
    }

    private function reference(Reference $reference): string
    {
        return match ($reference->getInvalidBehavior()) {
            ContainerInterface::IGNORE_ON_UNINITIALIZED_REFERENCE => "@!$reference",
            ContainerInterface::IGNORE_ON_INVALID_REFERENCE => "@?$reference",
            ContainerInterface::NULL_ON_INVALID_REFERENCE => $this->null($reference),
            default => "@$reference",
        };
    }

    /** YAML has no "null on invalid": an argument gets null either way. */
    private function null(Reference $reference): string
    {
        $this->notes[] = "nullOnInvalid() of \"$reference\" became ignoreOnInvalid()";

        return "@?$reference";
    }

    private function tagged(TaggedIteratorArgument $tagged): string|array
    {
        $tag = $tagged->getTag();
        $options = array_filter([
            'index_by' => $tagged->getIndexAttribute(),
            'default_index_method' => $tagged->getDefaultIndexMethod(false),
            'default_priority_method' => $tagged->getDefaultPriorityMethod(false),
            'exclude' => $tagged->getExclude(),
            'exclude_self' => $tagged->excludeSelf() ? null : false,
        ], static fn ($value) => null !== $value && [] !== $value);

        return $options ? ['tag' => $tag, ...$options] : $tag;
    }
}

/**
 * Puts the services that `!service` made back in the arguments: PHP files
 * keep the definition there. The compiler inlines them, so both are equal.
 */
function inline_anonymous(ContainerBuilder $container): void
{
    $made = array_filter($container->getDefinitions(), static fn ($id) => preg_match('/^\.\d+_.*~/', $id), ARRAY_FILTER_USE_KEY);
    $inline = static function (mixed $value) use (&$inline, $made): mixed {
        if (is_array($value)) {
            return array_map($inline, $value);
        }
        if ($value instanceof IteratorArgument || $value instanceof ServiceClosureArgument) {
            $value->setValues($inline($value->getValues()));
        }

        return $value instanceof Reference ? $made[(string) $value] ?? $value : $value;
    };
    foreach ($container->getDefinitions() as $definition) {
        $definition->setArguments($inline($definition->getArguments()));
        $definition->setProperties($inline($definition->getProperties()));
        $definition->setMethodCalls($inline($definition->getMethodCalls()));
    }
    foreach (array_keys($made) as $id) {
        $container->removeDefinition($id);
    }
}

$dump = static fn (ContainerBuilder $container): string => str_replace(' on-invalid="null"', ' on-invalid="ignore"', (new XmlDumper($container))->dump());
$converted = $failed = 0;
$files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($directory, FilesystemIterator::SKIP_DOTS));
$paths = array_map(strval(...), iterator_to_array($files, false));
sort($paths);
foreach ($paths as $path) {
    if (!str_ends_with($path, '.php') || !preg_match('/Container(?:Configurator|Builder) \$/', $code = file_get_contents($path))) {
        continue;
    }
    $name = substr($path, strlen(rtrim($directory, '/')) + 1);
    $notes = [];
    if (preg_match_all('/\b(?:class|interface|function)_exists\([^)]*\)|->env\(\)|getParameter\([^)]*\)/', $code, $conditions)) {
        $notes[] = 'decided for this install: '.implode(', ', $conditions[0]);
    }
    try {
        $container = new ContainerBuilder(new ParameterBag($given));
        $loader = new OneFileLoader($container, new FileLocator(dirname($path)), $environment);
        $loader->load($path);
        array_map($container->getParameterBag()->remove(...), array_keys($given));
        $writer = new Writer();
        $content = $writer->container($container, $loader->imports);
        if ($loader->late) {
            $notes[] = 'an import comes after a service';
        }
        $target = "$out/".preg_replace('/\.php$/', '.yaml', $name);
        @mkdir(dirname($target), 0o777, true);
        $flags = Yaml::DUMP_NULL_AS_TILDE | Yaml::DUMP_MULTI_LINE_LITERAL_BLOCK;
        unset($content['imports']);
        file_put_contents($target, Yaml::dump($content, 4, 4, $flags));
        $again = new ContainerBuilder();
        (new YamlFileLoader($again, new FileLocator(dirname($target)), $environment))->load($target);
        inline_anonymous($again);
        if ($dump($container) !== $dump($again)) {
            file_put_contents("$target.php.xml", $dump($container));
            file_put_contents("$target.yaml.xml", $dump($again));
            throw new LogicException("the YAML file gives another container: $target.*.xml");
        }
        $imports = $loader->imports ? Yaml::dump(['imports' => $loader->imports], 2, 4, $flags)."\n" : '';
        file_put_contents($target, "# Upstream: $name\n\n".$imports.($content ? Yaml::dump($content, 4, 4, $flags) : ''));
        ++$converted;
        $notes = [...$notes, ...$writer->notes];
    } catch (Throwable $error) {
        ++$failed;
        $notes[] = 'FAILED: '.$error->getMessage();
    }
    foreach (array_unique($notes) as $note) {
        fwrite(STDERR, "$name: $note\n");
    }
}
fwrite(STDERR, "$converted files, $failed failed\n");
exit($failed ? 1 : 0);
