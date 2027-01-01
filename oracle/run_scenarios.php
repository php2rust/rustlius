<?php
declare(strict_types=1);

// Runs each scenario of a folder with the entity manager of the shop, and
// writes what the database and the entities have at the end.
// run_scenarios.php CORE SCENARIOS OUT mysql|postgresql [NAME]

[, $core, $scenarios, $out, $platform] = $argv;
require "$core/vendor/autoload.php";
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$core/.env", 'prod');

/** Keeps the mails, which the templates of a later phase write. */
final class MailRecorder extends Sylius\Component\Mailer\Renderer\Adapter\AbstractAdapter
{
    /** @var list<array{string, array}> */
    public array $mails = [];

    public function render(Sylius\Component\Mailer\Model\EmailInterface $email, array $data = []): Sylius\Component\Mailer\Renderer\RenderedEmail
    {
        $this->mails[] = [$email->getCode(), $data];

        return new Sylius\Component\Mailer\Renderer\RenderedEmail('A subject', 'A body');
    }
}

final class Scenario
{
    /** @var array<string, object> */
    public array $objects = [];
    /** @var list<mixed> */
    public array $log = [];

    public function __construct(private Doctrine\ORM\EntityManagerInterface $manager, private Psr\Container\ContainerInterface $container, private string $folder)
    {
    }

    public function value(mixed $value): mixed
    {
        if (is_array($value)) {
            return array_map($this->value(...), $value);
        }
        if (is_string($value) && str_starts_with($value, '@')) {
            return $this->objects[substr($value, 1)];
        }
        if (is_string($value) && str_starts_with($value, 'date:')) {
            return new DateTime(substr($value, 5));
        }
        if (is_string($value) && str_starts_with($value, 'immutable:')) {
            return new DateTimeImmutable(substr($value, 10));
        }

        return $value;
    }

    public function show(mixed $value): mixed
    {
        if ($value instanceof DateTimeInterface) {
            return 'now' === recent($value->format('Y-m-d H:i:s')) ? 'now' : $value->format('c');
        }
        if ($value instanceof Doctrine\ORM\PersistentCollection && !$value->isInitialized()) {
            return 'not loaded';
        }
        if ($value instanceof Traversable) {
            $value = iterator_to_array($value);
        }
        if (is_array($value)) {
            return array_map($this->show(...), $value);
        }
        if (is_string($value)) {
            return recent($value);
        }
        if (is_object($value)) {
            $name = array_search($value, $this->objects, true);

            return false === $name ? $value::class : "@$name";
        }

        return $value;
    }

    public function run(array $step): void
    {
        [$what, $name] = $step + [1 => null];
        $rest = array_map($this->value(...), array_slice($step, 2));
        match ($what) {
            // The steps of another file.
            'include' => array_map($this->run(...), json_decode(file_get_contents("$this->folder/$name"), true)),
            'service' => $this->objects[$name] = $this->container->get($rest[0]),
            // What a method gives, under a new name.
            'keep' => $this->objects[$name] = $this->objects[ltrim($step[2], '@')]->{$rest[1]}(...array_slice($rest, 2)),
            // A private property: the service that an object got.
            'part' => $this->objects[$name] = (new ReflectionProperty($rest[0], $rest[1]))->getValue($rest[0]),
            // The current request, with a session in "NAME_session".
            'request' => $this->request($name, $rest[0]),
            'new' => $this->objects[$name] = new $rest[0](...array_slice($rest, 1)),
            'call' => $this->objects[$name]->{$rest[0]}(...array_slice($rest, 1)),
            'set' => $this->manager->getClassMetadata($this->objects[$name]::class)
                ->setFieldValue($this->objects[$name], $rest[0], $rest[1]),
            'show' => $this->log[] = [$name, $rest[0], $this->show($this->objects[$name]->{$rest[0]}(...array_slice($rest, 1)))],
            'persist' => $this->manager->persist($this->objects[$name]),
            'remove' => $this->manager->remove($this->objects[$name]),
            'refresh' => $this->manager->refresh($this->objects[$name]),
            'find' => $this->objects[$name] = $this->manager->getRepository($rest[0])->findOneBy($rest[1]),
            'flush' => $this->manager->flush(),
            'clear' => $this->manager->clear(),
            'getters' => $this->log[] = [$name, 'getters', $this->getters($this->objects[$name])],
            'violations' => $this->log[] = [$name, 'violations', $this->attempt(fn () => $this->violations($this->objects[$name], $rest[0] ?? null))],
            // What a method gives, or its error.
            'try' => $this->log[] = [$name, $rest[0], $this->attempt(fn () => $this->objects[$name]->{$rest[0]}(...array_slice($rest, 1)))],
        };
    }

    private function request(string $name, array $options): void
    {
        $request = Symfony\Component\HttpFoundation\Request::create(
            $options['uri'],
            $options['method'] ?? 'GET',
            $options['parameters'] ?? [],
            server: $options['server'] ?? [],
            content: $options['content'] ?? null,
        );
        $request->attributes->add($options['attributes'] ?? []);
        $session = new Symfony\Component\HttpFoundation\Session\Session(
            new Symfony\Component\HttpFoundation\Session\Storage\MockArraySessionStorage(),
        );
        $request->setSession($session);
        $this->container->get('request_stack')->push($request);
        $this->objects[$name] = $request;
        $this->objects[$name . '_session'] = $session;
    }

    private function attempt(Closure $call): mixed
    {
        try {
            return $this->show($call());
        } catch (Throwable $thrown) {
            // The name of the database, and the place of a wrong call, are
            // not part of the result.
            $message = str_replace($this->manager->getConnection()->getDatabase() . '.', '', $thrown->getMessage());

            return [$thrown::class, preg_replace('/, called in \S+ on line \d+$/', '', without_tokens($message))];
        }
    }

    /** What each public method without arguments says about an object. */
    private function getters(object $object): array
    {
        $values = [];
        foreach ((new ReflectionClass($object))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
            if (preg_match('/^(get|is|has)[A-Z]/', $method->name) && 0 === $method->getNumberOfRequiredParameters()) {
                $values[] = $method->name;
            }
        }
        sort($values);

        return array_map(fn (string $name) => [$name, $this->attempt(fn () => $object->$name())], $values);
    }

    /** The errors that the validator finds in an object. */
    private function violations(object $object, ?array $groups): array
    {
        $found = [];
        foreach ($this->container->get('validator')->validate($object, null, $groups) as $violation) {
            $found[] = [$violation->getPropertyPath(), $violation->getMessageTemplate(), $this->show($violation->getParameters()), $violation->getCode()];
        }

        return $found;
    }

    /** The values of all entities that have a name. */
    public function entities(): array
    {
        $entities = [];
        foreach ($this->objects as $name => $object) {
            // A name with a dollar sign is not one of an entity.
            if (str_starts_with($name, '$') || null === $object) {
                continue;
            }
            $class = $this->manager->getClassMetadata($object::class);
            $entities[$name] = [];
            foreach ([...$class->getFieldNames(), ...$class->getAssociationNames()] as $field) {
                $entities[$name][$field] = $this->show($class->getFieldValue($object, $field));
            }
            ksort($entities[$name]);
        }

        return $entities;
    }
}

function without_tokens(string $text): string
{
    return preg_replace('/(?<![\w~-])[\w~-]{64}(?![\w~-])/', '64 random characters', $text) ?? $text;
}

function recent(mixed $value): mixed
{
    if (is_string($value)) {
        $value = preg_replace_callback('/[\w-]+=*#ENCRYPTED/', static fn (array $found) => strlen($found[0]) . ' encrypted characters', $value) ?? $value;
        $value = without_tokens($value);
    }
    if (is_string($value) && preg_match('/^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d$/', $value)
        && abs(time() - strtotime($value)) < 86400) {
        return 'now';
    }
    if (is_string($value) && preg_match('/^(\$argon2id?\$[^$]+\$)/', $value, $matches)) {
        return $matches[1];
    }
    if (is_string($value) && preg_match('/^(?:[\w~-]{64}|[\w~-]{43})$/', $value)) {
        return strlen($value) . ' random characters';
    }
    if (is_string($value) && preg_match('/^PRE-([\dA-Fa-f]*)-END$/', $value, $matches)) {
        return 'PRE-' . str_repeat('*', strlen($matches[1])) . '-END';
    }
    if (is_string($value) && (preg_match('/^[\da-f]{8}(-[\da-f]{4}){3}-[\da-f]{12}$/', $value) || 16 === strlen($value) && !mb_check_encoding($value, 'UTF-8'))) {
        return 'UUID';
    }
    if (is_resource($value)) {
        return bin2hex(stream_get_contents($value));
    }

    return is_string($value) && !mb_check_encoding($value, 'UTF-8') ? bin2hex($value) : $value;
}

function tables(Doctrine\DBAL\Connection $connection): array
{
    $tables = $connection->createSchemaManager()->listTableNames();
    sort($tables);

    return array_diff($tables, ['sylius_migrations']);
}

foreach (glob("$scenarios/*.json") as $file) {
    $name = basename($file, '.json');
    if (isset($argv[5]) && !fnmatch($argv[5], $name)) {
        continue;
    }
    // A message runs at once, and not in a worker.
    foreach (['SYLIUS_MESSENGER_TRANSPORT_MAIN_DSN', 'SYLIUS_MESSENGER_TRANSPORT_CATALOG_PROMOTION_REMOVAL_DSN'] as $variable) {
        $dsn[$variable] ??= $_ENV[$variable];
        $_ENV[$variable] = $_SERVER[$variable] = str_starts_with($name, 'sync_') ? 'sync://' : $dsn[$variable];
    }
    $kernel = new App\Kernel('prod', false);
    $kernel->boot();
    $manager = $kernel->getContainer()->get('doctrine.orm.entity_manager');
    $connection = $manager->getConnection();
    $tables = tables($connection);
    if ('mysql' === $platform) {
        $connection->executeStatement('SET FOREIGN_KEY_CHECKS = 0');
        foreach ($tables as $table) {
            $connection->executeStatement("TRUNCATE TABLE $table");
        }
        $connection->executeStatement('SET FOREIGN_KEY_CHECKS = 1');
    } else {
        $connection->executeStatement('TRUNCATE TABLE ' . implode(', ', $tables) . ' RESTART IDENTITY CASCADE');
        foreach ($connection->fetchFirstColumn("SELECT sequencename FROM pg_sequences WHERE schemaname = 'public'") as $sequence) {
            $connection->executeStatement("ALTER SEQUENCE $sequence RESTART");
        }
    }
    $connection->executeQuery("SELECT 'begin $name'");
    $mails = new MailRecorder();
    $kernel->getContainer()->set('sylius.email_renderer.adapter.twig', $mails);
    $scenario = new Scenario($manager, $kernel->getContainer(), $scenarios);
    $error = null;
    try {
        foreach (json_decode(file_get_contents($file), true, flags: JSON_THROW_ON_ERROR) as $step) {
            $scenario->run($step);
        }
    } catch (Throwable $thrown) {
        $error = [$thrown::class, str_replace("`scen_php`.", "", $thrown->getMessage())];
    }
    $connection->executeQuery("SELECT 'end $name'");
    $rows = [];
    foreach ($tables as $table) {
        $found = $connection->fetchAllAssociative("SELECT * FROM $table");
        $found = array_map(static fn (array $row) => array_map(recent(...), $row), $found);
        usort($found, static fn (array $a, array $b) => strcmp(json_encode($a), json_encode($b)));
        if ([] !== $found) {
            $rows[$table] = $found;
        }
    }
    $result = ['error' => $error, 'log' => $scenario->log, 'mails' => $scenario->show($mails->mails), 'entities' => $scenario->entities(), 'rows' => $rows];
    file_put_contents("$out/{$name}_$platform.json", json_encode($result, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION) . "\n");
    echo $name, $error ? " stops: $error[0]: $error[1]" : ' runs', "\n";
}
