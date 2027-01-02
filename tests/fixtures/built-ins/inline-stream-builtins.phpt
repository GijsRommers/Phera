--TEST--
Inline synchronous stream built-ins match PHP 8.5 across memory, temp, file, filter and wrapper edge cases
--FILE--
<?php
namespace StreamInlineTest;

class Holder {
    public $stream;
    public function __construct($stream) {
        $this->stream = $stream;
    }
}

// 1. php://temp lifecycle via both direct calls and property arguments
$s = fopen('php://temp', 'rw+');
$h = new Holder($s);
var_dump(get_resource_type($h->stream));
$id1 = get_resource_id($h->stream);
var_dump(is_int($id1) && $id1 > 0);
var_dump(fwrite($h->stream, 'hello world'));
var_dump(fputs($h->stream, '!', 1));
var_dump(fwrite($h->stream, 'ignored', 0));
var_dump(fwrite($h->stream, 'neg', -5));
var_dump(ftell($h->stream));
var_dump(feof($h->stream));

$stat = fstat($h->stream);
var_dump(array_keys($stat));
var_dump($stat['size'], $stat[7], $stat['mode'], $stat[2]);

$meta = stream_get_meta_data($h->stream);
var_dump(array_keys($meta));
var_dump($meta['wrapper_type'], $meta['stream_type'], $meta['mode'], $meta['seekable'], $meta['uri']);

// Exact-length read must NOT set EOF until a subsequent read hits 0 bytes
var_dump(rewind($h->stream));
var_dump(ftell($h->stream));
var_dump(fread($h->stream, 12));
var_dump(feof($h->stream));
var_dump(fread($h->stream, 1));
var_dump(feof($h->stream));

// fseek: SEEK_SET, SEEK_CUR, SEEK_END, past-EOF, negative, invalid whence
var_dump(fseek($h->stream, 6, SEEK_SET));
var_dump(feof($h->stream));
var_dump(fread($h->stream, 5));
var_dump(fseek($h->stream, -6, SEEK_END));
var_dump(stream_get_contents($h->stream, 0));
var_dump(feof($h->stream));
var_dump(stream_get_contents($h->stream, 5));
var_dump(feof($h->stream));
var_dump(stream_get_contents($h->stream, -1, 0));
var_dump(feof($h->stream));
var_dump(fseek($h->stream, -1, SEEK_SET));
var_dump(fseek($h->stream, 0, 99));
var_dump(fseek($h->stream, 100, SEEK_SET));
var_dump(fread($h->stream, 4));
var_dump(feof($h->stream));

var_dump(fclose($h->stream));
var_dump(get_resource_type($h->stream));

// 2. php://memory metadata, read-only decline, and spill limit on php://temp/maxmemory
$mem = fopen('php://memory', 'w+b');
$memMeta = stream_get_meta_data($mem);
var_dump(array_keys($memMeta));
var_dump($memMeta['wrapper_type'], $memMeta['stream_type'], $memMeta['mode'], $memMeta['eof'], $memMeta['uri']);
fwrite($mem, 'abcdef');
rewind($mem);
var_dump(stream_get_contents($mem, 3, 2));
var_dump(ftell($mem));
fclose($mem);

$ro = fopen('php://memory', 'rb');
var_dump(fwrite($ro, 'nope'));
fclose($ro);

$spill = fopen('php://temp/maxmemory:8', 'w+b');
var_dump(fwrite($spill, '0123456789abcdef'));
rewind($spill);
var_dump(fread($spill, 16));
fclose($spill);

// 3. Regular file: file_get_contents, fstat, fread, fwrite
$tmp = tempnam(sys_get_temp_dir(), 'phera_inline_stream_');
file_put_contents($tmp, 'file-body-123');
var_dump(file_get_contents($tmp));
$fh = fopen($tmp, 'r+b');
var_dump(fstat($fh)['size']);
var_dump(fread($fh, 4));
var_dump(fwrite($fh, '-XYZ'));
rewind($fh);
var_dump(fread($fh, 20));
fclose($fh);
unlink($tmp);

// 4. Error / ValueError / TypeError decline paths
foreach ([
    fn() => fread($s, 1),
    fn() => fwrite($s, 'x'),
    fn() => feof($s),
    fn() => ftell($s),
    fn() => fseek($s, 0),
    fn() => rewind($s),
    fn() => fstat($s),
    fn() => stream_get_meta_data($s),
    fn() => stream_get_contents($s),
    fn() => fclose($s),
] as $closedCall) {
    try {
        $closedCall();
        echo "unexpected\n";
    } catch (\TypeError $e) {
        echo "TypeError\n";
    }
}

$m2 = fopen('php://memory', 'r+');
try {
    fread($m2, 0);
} catch (\ValueError $e) {
    echo "fread-ValueError\n";
}
try {
    stream_get_contents($m2, -2);
} catch (\ValueError $e) {
    echo "contents-ValueError\n";
}
try {
    fopen('', 'r');
} catch (\ValueError $e) {
    echo "fopen-empty-ValueError\n";
}
fclose($m2);

// 5. Built-in stream filter must still transform reads/writes
$filtered = fopen('php://temp', 'r+');
stream_filter_append($filtered, 'string.toupper', STREAM_FILTER_READ);
fwrite($filtered, 'mixedCase');
rewind($filtered);
var_dump(fread($filtered, 16));
fclose($filtered);

// 6. User stream filter must decline to async path
class ReverseFilter extends \php_user_filter {
    public function filter($in, $out, &$consumed, bool $closing): int {
        while ($bucket = stream_bucket_make_writeable($in)) {
            $bucket->data = strrev($bucket->data);
            $consumed += $bucket->datalen;
            stream_bucket_append($out, $bucket);
        }
        return PSFS_PASS_ON;
    }
}
stream_filter_register('rev.test', ReverseFilter::class);
$uf = fopen('php://temp', 'r+');
stream_filter_append($uf, 'rev.test', STREAM_FILTER_READ);
fwrite($uf, 'abcd');
rewind($uf);
var_dump(fread($uf, 10));
fclose($uf);

// 7. User stream wrapper must override when registered
class DummyWrapper {
    public $context;
    private int $pos = 0;
    private string $data = 'wrapped!';
    public function stream_open($path, $mode, $options, &$opened_path): bool { return true; }
    public function stream_read($count): string {
        $chunk = substr($this->data, $this->pos, $count);
        $this->pos += strlen($chunk);
        return $chunk;
    }
    public function stream_eof(): bool { return $this->pos >= strlen($this->data); }
    public function stream_stat(): array { return ['size' => strlen($this->data)]; }
    public function stream_close(): void {}
}
stream_wrapper_register('dummyinline', DummyWrapper::class);
$w = fopen('dummyinline://x', 'r');
var_dump(fread($w, 20), feof($w), fstat($w)['size']);
fclose($w);
--EXPECT--
string(6) "stream"
bool(true)
int(11)
int(1)
int(0)
int(0)
int(12)
bool(false)
array(26) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
  [3]=>
  int(3)
  [4]=>
  int(4)
  [5]=>
  int(5)
  [6]=>
  int(6)
  [7]=>
  int(7)
  [8]=>
  int(8)
  [9]=>
  int(9)
  [10]=>
  int(10)
  [11]=>
  int(11)
  [12]=>
  int(12)
  [13]=>
  string(3) "dev"
  [14]=>
  string(3) "ino"
  [15]=>
  string(4) "mode"
  [16]=>
  string(5) "nlink"
  [17]=>
  string(3) "uid"
  [18]=>
  string(3) "gid"
  [19]=>
  string(4) "rdev"
  [20]=>
  string(4) "size"
  [21]=>
  string(5) "atime"
  [22]=>
  string(5) "mtime"
  [23]=>
  string(5) "ctime"
  [24]=>
  string(7) "blksize"
  [25]=>
  string(6) "blocks"
}
int(12)
int(12)
int(33206)
int(33206)
array(6) {
  [0]=>
  string(12) "wrapper_type"
  [1]=>
  string(11) "stream_type"
  [2]=>
  string(4) "mode"
  [3]=>
  string(12) "unread_bytes"
  [4]=>
  string(8) "seekable"
  [5]=>
  string(3) "uri"
}
string(3) "PHP"
string(4) "TEMP"
string(3) "w+b"
bool(true)
string(10) "php://temp"
bool(true)
int(0)
string(12) "hello world!"
bool(false)
string(0) ""
bool(true)
int(0)
bool(false)
string(5) "world"
int(0)
string(0) ""
bool(false)
string(5) "world"
bool(false)
string(12) "hello world!"
bool(true)
int(-1)
int(-1)
int(0)
string(0) ""
bool(true)
bool(true)
string(7) "Unknown"
array(9) {
  [0]=>
  string(9) "timed_out"
  [1]=>
  string(7) "blocked"
  [2]=>
  string(3) "eof"
  [3]=>
  string(12) "wrapper_type"
  [4]=>
  string(11) "stream_type"
  [5]=>
  string(4) "mode"
  [6]=>
  string(12) "unread_bytes"
  [7]=>
  string(8) "seekable"
  [8]=>
  string(3) "uri"
}
string(3) "PHP"
string(6) "MEMORY"
string(3) "w+b"
bool(false)
string(12) "php://memory"
string(3) "cde"
int(5)
bool(false)
int(16)
string(16) "0123456789abcdef"
string(13) "file-body-123"
int(13)
string(4) "file"
int(4)
string(13) "file-XYZy-123"
TypeError
TypeError
TypeError
TypeError
TypeError
TypeError
TypeError
TypeError
TypeError
TypeError
fread-ValueError
contents-ValueError
fopen-empty-ValueError
string(9) "MIXEDCASE"
string(4) "dcba"
string(8) "wrapped!"
bool(true)
int(8)
