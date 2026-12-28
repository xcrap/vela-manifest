<?php
declare(strict_types=1);
require __DIR__ . '/../input.php';

$doc = json_decode(readText($argv), false, 128);
if (!is_string($doc->name ?? null) || !is_string($doc->version ?? null)
    || str_contains($doc->name, "\0") || str_contains($doc->version, "\0")) {
    reject("expected a manifest with name and version strings");
}
echo $doc->name, '@', $doc->version, "\n";
