<?php

/*
 * copy_to_postgresql.php MYSQL-DSN POSTGRESQL-DSN USER PASSWORD
 *
 * Copies the rows of each table from MySQL to the same table of an empty
 * PostgreSQL database that has the tables already.
 */

$source = new PDO($argv[1], 'root', '', [PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION]);
$target = new PDO($argv[2], $argv[3], $argv[4], [PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION]);
// The constraints are not checked, so that the order of the tables is free.
$target->exec("SET session_replication_role = 'replica'");
$target->beginTransaction();
$columns = $target->query("SELECT table_name, column_name, data_type FROM information_schema.columns WHERE table_schema = 'public' ORDER BY table_name, ordinal_position");
$tables = [];
foreach ($columns as $column) {
    $tables[$column['table_name']][$column['column_name']] = $column['data_type'];
}
$target->exec('TRUNCATE '.implode(', ', array_map(fn (string $table): string => "\"$table\"", array_keys($tables))).' CASCADE');
foreach ($tables as $table => $types) {
    $names = array_keys($types);
    $quoted = implode(', ', array_map(fn (string $name): string => "\"$name\"", $names));
    $insert = $target->prepare("INSERT INTO \"$table\" ($quoted) VALUES (".implode(', ', array_fill(0, count($names), '?')).')');
    $rows = $source->query("SELECT * FROM `$table`", PDO::FETCH_ASSOC);
    foreach ($rows as $row) {
        $row = array_change_key_case($row);
        foreach ($names as $index => $name) {
            $value = $row[strtolower($name)];
            if ('uuid' === $types[$name] && null !== $value) {
                $value = bin2hex($value);
            }
            $type = match ($types[$name]) {
                'boolean' => PDO::PARAM_BOOL,
                'bytea' => PDO::PARAM_LOB,
                default => PDO::PARAM_STR,
            };
            $insert->bindValue($index + 1, 'boolean' === $types[$name] && null !== $value ? (bool) $value : $value, null === $value ? PDO::PARAM_NULL : $type);
        }
        $insert->execute();
    }
}
$target->commit();
// Each sequence goes on after the highest number.
foreach ($tables as $table => $types) {
    if (isset($types['id']) && in_array($types['id'], ['integer', 'bigint'], true)) {
        $sequence = $target->query("SELECT to_regclass('{$table}_id_seq')")->fetchColumn();
        if ($sequence) {
            $target->exec("SELECT setval('$sequence', GREATEST((SELECT COALESCE(MAX(id), 1) FROM \"$table\"), 1))");
        }
    }
}
echo count($tables), " tables\n";
