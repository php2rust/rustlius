<?php
// The order of getInterfaceNames() of each class: interface_order.php SITE CLASSES_JSON OUT
require $argv[1].'/vendor/autoload.php';
ini_set('memory_limit','-1');
$out = [];
foreach (json_decode(file_get_contents($argv[2]), true)['classes'] as $c) {
    try { $r = new ReflectionClass($c['name']); } catch (Throwable) { continue; }
    $out[$r->getName()] = ['parent' => $r->getParentClass() ? $r->getParentClass()->getName() : null, 'all' => $r->getInterfaceNames(), 'declared' => $c['interfaces'] ?? [], 'internal' => $r->isInternal()];
}
file_put_contents($argv[3], json_encode($out));
