<?php
// `new DateTime($text, $zone)` and `new DateTimeZone($name)`: a list of
// [text, name of the zone, result].
//
//   php oracle/record_new_dates.php > crates/class/tests/data/new_dates.json

date_default_timezone_set('UTC');
$cases = [];
foreach (['2026-07-01 12:00', '2026-07-01 12:00 +05:00', '@86400'] as $text) {
    foreach ([null, 'Europe/Berlin', '+05:30', 'EST', 'UTC', 'Mars/Base', ''] as $name) {
        try {
            $zone = null === $name ? null : new DateTimeZone($name);
            $result = (new DateTimeImmutable($text, $zone))->format('c e T');
        } catch (Exception $e) {
            $result = [$e::class, $e->getMessage()];
        }
        $cases[] = [$text, $name, $result];
    }
}
echo json_encode($cases, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR), "\n";
