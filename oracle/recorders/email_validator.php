<?php
// Records what egulias/email-validator answers, for the Rust tests:
//
// - "providers": the data providers of the upstream tests, as PHPUnit
//   gives them to the test methods;
// - "outcomes": for every string a provider holds, and for generated
//   strings, the tokens EmailLexer makes, the parts EmailParser finds and
//   what RFCValidation, NoRFCWarningsValidation, MessageIDValidation and
//   SpoofCheckValidation answer (valid, error, warnings).
//
// Strings that are not UTF-8 are {"hex": ...}; objects are {"class": short
// name, "props": {...}} with every initialized property of the class and
// its parents; arrays that are not lists are {"map": [[key, value], ...]}.
//
//   scripts/record.sh email_validator   (needs ext/intl: SpoofCheckValidation)

declare(strict_types=1);

$root = dirname(__DIR__, 2);
$prefixes = [
    'Egulias\\EmailValidator\\Tests\\' => "$root/upstream/egulias/email-validator/tests/",
    'Egulias\\EmailValidator\\' => "$root/upstream/egulias/email-validator/src/",
    'Doctrine\\Common\\Lexer\\' => "$root/upstream/doctrine/lexer/src/",
];
spl_autoload_register(static function (string $class) use ($prefixes): void {
    foreach ($prefixes as $prefix => $dir) {
        if (str_starts_with($class, $prefix)) {
            $file = $dir . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
            if (is_file($file)) {
                require $file;
            }
            return;
        }
    }
});

// The test classes only need PHPUnit's TestCase to load.
eval('namespace PHPUnit\Framework; abstract class TestCase {}');

use Egulias\EmailValidator\EmailLexer;
use Egulias\EmailValidator\EmailParser;
use Egulias\EmailValidator\Validation\Extra\SpoofCheckValidation;
use Egulias\EmailValidator\Validation\MessageIDValidation;
use Egulias\EmailValidator\Validation\NoRFCWarningsValidation;
use Egulias\EmailValidator\Validation\RFCValidation;

function encode(mixed $value): mixed
{
    if (is_string($value)) {
        return mb_check_encoding($value, 'UTF-8') ? $value : ['hex' => bin2hex($value)];
    }
    if (is_array($value)) {
        if (array_is_list($value)) {
            return array_map('encode', $value);
        }
        $map = [];
        foreach ($value as $key => $item) {
            $map[] = [$key, encode($item)];
        }
        return ['map' => $map];
    }
    if ($value instanceof \UnitEnum) {
        return ['enum' => $value->name];
    }
    if (is_object($value)) {
        $props = [];
        for ($class = new ReflectionClass($value); $class; $class = $class->getParentClass()) {
            foreach ($class->getProperties() as $property) {
                if ($property->isStatic() || array_key_exists($property->getName(), $props)) {
                    continue;
                }
                if ($property->getDeclaringClass()->getName() !== $class->getName()) {
                    continue;
                }
                if (!$property->isInitialized($value)) {
                    continue;
                }
                $props[$property->getName()] = encode($property->getValue($value));
            }
        }
        ksort($props);
        return ['class' => (new ReflectionClass($value))->getShortName(), 'props' => $props ?: new stdClass()];
    }
    return $value;
}

$tests = 'Egulias\\EmailValidator\\Tests\\EmailValidator\\';
$providerMethods = [
    'EmailLexerTest' => ['getTokens', 'invalidUTF8CharsProvider'],
    'EmailParserTest' => ['emailPartsProvider'],
    'Validation\\RFCValidationTest' => ['getValidEmails', 'getValidEmailsWithWarnings', 'getInvalidEmails', 'getInvalidEmailsWithErrors'],
    'Validation\\RFCValidationDomainPartTest' => ['getValidEmails', 'getInvalidEmails', 'getInvalidEmailsWithErrors', 'getValidEmailsWithWarnings', 'invalidUTF16Chars'],
    'Validation\\MessageIDValidationTest' => ['validMessageIDs', 'invalidMessageIDs'],
    'Validation\\NoRFCWarningsValidationTest' => ['getEmailsWithWarnings', 'getValidEmailsWithoutWarnings'],
    'Validation\\Extra\\SpoofCheckValidationTest' => ['validUTF8EmailsProvider'],
    'Validation\\DNSCheckValidationTest' => ['validEmailsProvider', 'localOrReservedEmailsProvider'],
];

$providers = [];
$inputs = [];
$collect = static function (mixed $value) use (&$collect, &$inputs): void {
    if (is_string($value)) {
        $inputs[$value] = true;
    } elseif (is_int($value)) {
        $inputs[(string) $value] = true;
    } elseif (is_array($value)) {
        array_walk($value, $collect);
    }
};
foreach ($providerMethods as $class => $methods) {
    foreach ($methods as $method) {
        $rows = ($tests . $class)::$method();
        $providers[str_replace('\\', '/', $class) . '::' . $method] = encode($rows);
        foreach ($rows as $row) {
            foreach ($row as $value) {
                if (!is_object($value)) {
                    $collect($value);
                }
            }
        }
    }
}
// the inputs the tests write in their bodies
foreach ([
    "\x80\x81\x82@\x83\x84\x85.\x86\x87\x88", 'non-email-string', 'test()@example.com', 'invalid-email',
    'example@example.com', "foo\tbar", "áÇ@bar.com", 'foo-bar', '  ',
    'some-local-part@some-random-but-large-domain-part.example.com', 'another-local-part@another.example.com',
    "Кириллица" . "latin漢字" . "ひらがな" . "カタカナ", 'example@invalid.example.com', 'nullmx@example.com',
] as $input) {
    $inputs[$input] = true;
}

// generated strings: tokens of every kind, in random order
mt_srand(20261212);
$pieces = ['a', 'bc', '1', '.', '..', '@', '"', '\\', '(', ')', '[', ']', ' ', "\t", "\r\n", "\r", "\n", '-', ':',
    'IPv6', '::', ',', ';', '<', '>', 'é', 'ъ', '漢', "\x80", "\x00", '_', "'", '/', '127.0.0.1', '+', '{', '}'];
for ($i = 0; $i < 600; $i++) {
    $parts = [];
    $length = mt_rand(1, 10);
    for ($j = 0; $j < $length; $j++) {
        $parts[] = $pieces[mt_rand(0, count($pieces) - 1)];
    }
    $string = implode('', $parts);
    if ($i % 2 === 0) {
        // most of them with one @ in the middle
        $string = 'local' . $string . '@domain' . implode('', array_slice($parts, 0, 3)) . '.com';
    }
    $inputs[$string] = true;
}
// white space, comments and literals around the parts of an address
$pieces = ['a', 'b', '.', '@', '(', ')', '(c)', '[', ']', '[127.0.0.1]', ' ', ' ', "\t", "\r\n ", "\r\n", "\n", "\r", '"', '\\'];
for ($i = 0; $i < 500; $i++) {
    $parts = [];
    for ($j = 0, $length = mt_rand(1, 5); $j < $length; $j++) {
        $parts[] = $pieces[mt_rand(0, count($pieces) - 1)];
    }
    $string = implode('', $parts);
    $inputs[match ($i % 4) {
        0 => "$string@example.com",
        1 => "a{$string}b@example.com",
        2 => "a@$string",
        3 => "a@(c)$string.com",
    }] = true;
}
foreach (['example@[IPv6:2001:db8::1]', 'example@[IPv6::1]', 'example@[IPv6:1:2:3:4:5:6:7:8:9]',
    'example@[1.2.3.4]', 'example@[IPv6:1::2:1.2.3.4]', 'example@[IPv6:::]', 'a@b', 'a@b.c',
    str_repeat('a', 64) . '@example.com', str_repeat('a', 65) . '@example.com',
    'a@' . str_repeat('b', 63) . '.com', 'a@' . str_repeat('b', 64) . '.com',
    'a@' . str_repeat(str_repeat('b', 60) . '.', 4) . 'com', str_repeat('a', 64) . '@' . str_repeat(str_repeat('b', 60) . '.', 3) . 'com',
    'a@ñandu.cl', 'ñandu@ñandu.cl', 'a@' . str_repeat('ñ', 30) . '.cl', 'a@' . str_repeat('ñ', 60) . '.cl',
    'a(b(c)d)@e.com', 'a@b(c).d', 'a@(b)c.d', '"a\\"b"@c.d', '"a\\\\"@c.d', 'a\\ b@c.d', 'a@b..c', 'a@b.-c',
    "a\r\n b@c.d", "a@b\r\n c.d", "a\r\n\r\n b@c.d", 'a@[b', 'a@[b]c', 'a@b[c]', "a@[\x7f]", 'a@[\\]',
    'Кириллица@Кириллица', 'latin漢字ひらがなカタカナ@example.com', 'latinΑλφα@example.com', 'аpple@example.com',
    'paypal@раypal.com', 'ελληνικά@παράδειγμα.δοκιμή', '조선말漢字@example.com', '漢字ㄅㄆ@example.com', '१२३@example.com',
] as $input) {
    $inputs[$input] = true;
}

$validations = [
    'rfc' => static fn () => new RFCValidation(),
    'no_rfc_warnings' => static fn () => new NoRFCWarningsValidation(),
    'message_id' => static fn () => new MessageIDValidation(),
    'spoof' => static fn () => new SpoofCheckValidation(),
];

$outcomes = [];
foreach (array_keys($inputs) as $input) {
    $input = (string) $input;
    $lexer = new EmailLexer();
    $lexer->setInput($input);
    $tokens = [];
    while ($lexer->lookahead !== null) {
        $lexer->moveNext();
        $tokens[] = [$lexer->current->value, $lexer->current->type, $lexer->current->position];
    }
    $outcome = [
        'input' => encode($input),
        'invalid_tokens' => $lexer->hasInvalidTokens(),
        'tokens' => encode($tokens),
    ];
    $parser = new EmailParser(new EmailLexer());
    $result = $parser->parse($input);
    $outcome['parser'] = [
        'valid' => $result->isValid(),
        'code' => $result->code(),
        'description' => encode($result->description()),
        'local' => encode($parser->getLocalPart()),
        'domain' => encode($parser->getDomainPart()),
        'warnings' => encode($parser->getWarnings()),
    ];
    foreach ($validations as $name => $make) {
        $validation = $make();
        $valid = $validation->isValid($input, new EmailLexer());
        $outcome[$name] = [
            'valid' => $valid,
            'error' => encode($validation->getError()),
            'warnings' => encode($validation->getWarnings()),
        ];
    }
    $outcomes[] = $outcome;
}

echo json_encode(
    ['php' => PHP_VERSION, 'icu' => INTL_ICU_VERSION, 'providers' => $providers, 'outcomes' => $outcomes],
    JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR
), "\n";
