<?php
// Writes the SQL file of each migration class of a shop:
//   php record_migrations.php CORE OUT
// A class whose up() looks at the database needs lines "when" by hand.
[, $core, $out] = $argv;
require $core . '/vendor/autoload.php';

use Doctrine\DBAL\DriverManager;
use Doctrine\DBAL\Schema\Schema;
use Doctrine\DBAL\Schema\Table;
use Psr\Log\NullLogger;

$directory = $core . '/src/Sylius/Bundle/CoreBundle/Migrations';
foreach (glob($directory . '/Version*.php') as $file) {
    $name = basename($file, '.php');
    $class = 'Sylius\\Bundle\\CoreBundle\\Migrations\\' . $name;
    $isPostgreSql = is_subclass_of($class, 'Sylius\\Bundle\\CoreBundle\\Doctrine\\Migrations\\AbstractPostgreSQLMigration');
    $connection = DriverManager::getConnection([
        'driver' => $isPostgreSql ? 'pdo_pgsql' : 'pdo_mysql',
        'host' => 'nowhere',
        'serverVersion' => $isPostgreSql ? '16' : '8.4',
    ]);
    $run = static function (string $method, bool $withMessenger) use ($class, $connection): array {
        $_ENV['SYLIUS_MESSENGER_TRANSPORT_MAIN_DSN'] = $withMessenger ? 'doctrine://default' : '';
        $migration = new $class($connection, new NullLogger());
        $migration->$method(new Schema());

        return array_map(static fn ($query) => rtrim(trim($query->getStatement()), ';') . ";\n", $migration->getSql());
    };
    $up = $run('up', false);
    $messenger = array_slice($run('up', true), count($up));
    $text = '-- description: ' . (new $class($connection, new NullLogger()))->getDescription() . "\n"
        . '-- platform: ' . ($isPostgreSql ? 'postgresql' : 'mysql') . "\n\n-- up\n" . implode('', $up);
    if ($messenger !== []) {
        $text .= "-- messenger\n" . implode('', $messenger);
    }
    file_put_contents($out . '/' . $name . '.sql', $text . "\n-- down\n" . implode('', $run('down', false)));
}
