<?php

// Records what the messages and key files of Halite give: messages of the
// two formats, damaged ones, key files, and the classes of the errors.
// The port is written from these results, and not from the source of Halite.

declare(strict_types=1);

$shop = '/tmp/sylius/core';
$loader = require $shop.'/vendor/autoload.php';
if ($old = $argv[1] ?? null) {
    $loader->setPsr4('ParagonIE\\Halite\\', $old.'/src');
    $loader->setClassMapAuthoritative(false);
}

use ParagonIE\Halite\KeyFactory;
use ParagonIE\Halite\Symmetric\Crypto;
use ParagonIE\HiddenString\HiddenString;

function result(callable $run): array
{
    try {
        return ['gives' => $run()];
    } catch (Throwable $e) {
        return ['throws' => [$e::class, $e->getMessage(), $e->getCode()], 'parents' => array_values(class_parents($e))];
    }
}

$file = tempnam('/tmp', 'key');
unlink($file);
KeyFactory::save(KeyFactory::generateEncryptionKey(), $file);
$text = file_get_contents($file);
$key = KeyFactory::loadEncryptionKey($file);

$texts = ['', 'a', 's:3:"abc";', str_repeat("0123456789abcdef", 4), str_repeat('long ', 60), "\x00\xff\xc3\xa9"];
$messages = [];
foreach ($texts as $plain) {
    $messages[] = ['text' => bin2hex($plain), 'message' => Crypto::encrypt(new HiddenString($plain), $key)];
}

$whole = $messages[2]['message'];
$bytes = ParagonIE\ConstantTime\Base64UrlSafe::decode($whole);
$code = ParagonIE\ConstantTime\Base64UrlSafe::encode(...);
$flip = static function (int $at) use ($bytes): string { $bytes[$at] = $bytes[$at] ^ "\x01"; return $bytes; };
$damaged = [
    'empty' => '',
    'short' => $code(substr($bytes, 0, 3)),
    'header_only' => $code(substr($bytes, 0, 4)),
    'no_text' => $code(substr($bytes, 0, 123)),
    'cut' => $code(substr($bytes, 0, -1)),
    'without_padding' => rtrim($whole, '='),
    'not_base64' => '*'.substr($whole, 1),
    'usual_base64' => base64_encode($bytes),
    'new_line' => $whole."\n",
    'first_byte' => $code($flip(0)),
    'second_byte' => $code($flip(1)),
    'version' => $code(substr_replace($bytes, "\x07", 2, 1)),
    'minor_version_0' => $code(substr_replace($bytes, "\x31\x42\x05\x00", 0, 4)),
    'minor_version_2' => $code(substr_replace($bytes, "\x31\x42\x05\x02", 0, 4)),
    'version_4' => $code(substr_replace($bytes, "\x31\x42\x04\x00", 0, 4)),
    'version_3' => $code(substr_replace($bytes, "\x31\x42\x03\x00", 0, 4)),
    'salt' => $code($flip(5)),
    'nonce' => $code($flip(40)),
    'text' => $code($flip(61)),
    'mac' => $code($flip(strlen($bytes) - 1)),
];
$errors = [];
foreach ($damaged as $name => $message) {
    $errors[$name] = ['message' => $message] + result(static fn () => bin2hex(Crypto::decrypt($message, $key)->getString()));
}

$raw = hex2bin($text);
$sum = static fn (string $start): string => bin2hex($start.sodium_crypto_generichash($start, '', 64));
$files = [
    'good' => $text,
    'upper_case' => strtoupper($text),
    'new_line' => $text."\n",
    'empty' => '',
    'short' => substr($text, 0, 20),
    'one_digit_less' => substr($text, 0, -1),
    'one_byte_less' => substr($text, 0, -2),
    'not_hexadecimal' => 'zz'.substr($text, 2),
    'checksum' => substr($text, 0, -2).(str_ends_with($text, '00') ? '01' : '00'),
    'minor_version_0' => $sum("\x31\x40\x05\x00".substr($raw, 4, 32)),
    'minor_version_2' => $sum("\x31\x40\x05\x02".substr($raw, 4, 32)),
    'version_4' => $sum("\x31\x40\x04\x00".substr($raw, 4, 32)),
    'type' => $sum("\x31\x42\x05\x00".substr($raw, 4, 32)),
    'key_of_31_bytes' => $sum("\x31\x40\x05\x00".substr($raw, 4, 31)),
    'key_of_33_bytes' => $sum("\x31\x40\x05\x00".substr($raw, 4, 32).'a'),
];
$keys = [];
foreach ($files as $name => $content) {
    file_put_contents($file, $content);
    $keys[$name] = ['file' => $content] + result(static fn () => bin2hex(KeyFactory::loadEncryptionKey($file)->getRawKeyMaterial()));
}
unlink($file);
$keys['missing'] = ['file' => null] + result(static fn () => KeyFactory::loadEncryptionKey('/tmp/no/such.key'));
$keys['folder'] = ['file' => null] + result(static fn () => KeyFactory::loadEncryptionKey('/tmp'));

echo json_encode(['key' => $text, 'messages' => $messages, 'damaged' => $errors, 'files' => $keys], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), "\n";
