<?php
declare(strict_types=1);

// Writes the SQL that creates the tables of the shop, for MySQL and PostgreSQL.
// record_schema.php CORE OUT

[, $core, $out] = $argv;
require "$core/vendor/autoload.php";
error_reporting(E_ALL & ~E_USER_DEPRECATED & ~E_DEPRECATED);
$urls = [
    'mysql' => 'mysql://root@127.0.0.1:3390/sylius?serverVersion=8.4&charset=utf8mb4',
    'postgresql' => 'postgresql://shop:shop@127.0.0.1:3391/shop?serverVersion=16&charset=utf8',
];
$platform = $argv[3];
$_SERVER['DATABASE_URL'] = $_ENV['DATABASE_URL'] = $urls[$platform];
(new Symfony\Component\Dotenv\Dotenv())->bootEnv("$core/.env", 'prod');
$kernel = new App\Kernel('prod', false);
$kernel->boot();
$manager = $kernel->getContainer()->get('doctrine.orm.entity_manager');
$classes = $manager->getMetadataFactory()->getAllMetadata();
$tool = new Doctrine\ORM\Tools\SchemaTool($manager);
$sql = $tool->getCreateSchemaSql($classes);
file_put_contents("$out/schema_$platform.sql", implode(";\n", $sql) . ";\n");
echo count($sql), " statements\n";
