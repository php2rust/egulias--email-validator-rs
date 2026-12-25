<?php
// Generated domain labels, and whether idn_to_ascii() reports
// IDNA_ERROR_LABEL_TOO_LONG for them, as DomainPart::isLabelTooLong() asks:
//
//   {"php": ..., "icu": ..., "labels": [[label, bool], ...]}
//
// The labels do not have the four deviation characters of UTS #46 (U+00DF,
// U+03C2, U+200C, U+200D): ICU 76 changed their default processing.
//
//   scripts/record.sh idn_labels   (needs ext/intl)

declare(strict_types=1);

mt_srand(20261226);
$chars = ['ä', 'ñ', 'a', 'b', '-', 'ı', 'İ', 'א', 'ב', '١', '1', "\u{ad}", 'ㅏ', '漢', 'Ⅳ', 'ﬁ', '²', "\u{301}", 'Ａ', 'ᄀ', 'क', "\u{94d}"];
$labels = [
    'xn--' . str_repeat('a', 70), 'xn--' . str_repeat('9', 70), 'xn--' . str_repeat('a', 70) . '-',
    'xn--' . str_repeat('a', 70) . '-é', 'xn--' . str_repeat('b', 70) . '-9caa', 'ab--' . str_repeat('a', 70),
    str_repeat('a', 70) . '-', str_repeat('a', 63), str_repeat('a', 64), str_repeat('é', 40) . 'xn--',
];
while (count($labels) < 1500) {
    $set = [];
    for ($n = mt_rand(2, 4); $n > 0; $n--) {
        $set[] = $chars[mt_rand(0, count($chars) - 1)];
    }
    $label = '';
    for ($n = mt_rand(20, 62); $n > 0; $n--) {
        $label .= mt_rand(0, 2) ? $set[0] : $set[mt_rand(0, count($set) - 1)];
    }
    $labels[] = $label;
    // The same label in its ASCII form.
    $ascii = idn_to_ascii($label, IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46, $info) ?: ($info['result'] ?? '');
    if (str_starts_with($ascii, 'xn--')) {
        $labels[] = $ascii;
    }
}

$rows = [];
foreach ($labels as $label) {
    idn_to_ascii($label, IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46, $info);
    $rows[] = json_encode([$label, (bool) ($info['errors'] & IDNA_ERROR_LABEL_TOO_LONG)], JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR);
}
echo '{"php": "', PHP_VERSION, '", "icu": "', INTL_ICU_VERSION, "\", \"labels\": [\n", implode(",\n", $rows), "\n]}\n";
