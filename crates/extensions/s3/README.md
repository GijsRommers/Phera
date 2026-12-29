# S3 object storage

`Phera\S3\Client` signs requests with AWS Signature Version 4. In
`phera serve`, a network wait yields to other PHP requests on the worker.
The worker shares a Hyper connection pool across clients. HTTPS uses
rustls, system trust roots and ALPN for HTTP/2 or HTTP/1.1.

```php
use Phera\S3\{Client, S3Exception};

// Reads credentials from the environment.
$s3 = new Client(['bucket' => 'reports', 'region' => 'eu-west-1']);
$s3->put('today.txt', "ready\n", [
    'contentType' => 'text/plain',
    'metadata' => ['team' => 'ops'],
]);
try {
    $file = $s3->getWithMetadata('today.txt');
    echo $file['metadata']['team'], ' ', $file['body'];
} catch (S3Exception $e) {
    echo $e->getStatusCode(), ' ', $e->getErrorCode(), ' ', $e->getRequestId();
}
```

## Configuration

Pass an array to the constructor. Explicit options take precedence over
the request environment, including values set with `putenv()`.

| Option | Default and behavior |
| --- | --- |
| `bucket` | Optional default. Supply `bucket` in the method's options if omitted. Every operation accepts this override. |
| `region` | `AWS_REGION`, then `us-east-1`. Used in the signing scope. |
| `endpoint` | `AWS_ENDPOINT_URL`, then `https://s3.<region>.amazonaws.com`. A custom URL may include a port and base path. Use HTTPS for remote storage. |
| `accessKey`, `secretKey` | Required. Fall back to `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`. |
| `sessionToken` | Optional, defaults to `AWS_SESSION_TOKEN`. Set an empty string to omit it. |
| `pathStyle` | Defaults to true for custom endpoints (`host/bucket/key`) and false for AWS (`bucket.host/key`). |
| `timeoutMs` | 30000 per HTTP attempt, including the body transfer. |
| `maxRetries` | 2 additional attempts on HTTP 429, 5xx, timeouts and transport errors. Backoff doubles from 50 ms to a maximum of 1600 ms. |
| `multipartThreshold` | 8388608 bytes (8 MiB). Can also be set on `putFile`. |

For a local S3-compatible service such as MinIO, set its credentials in
the environment and supply its endpoint.

```php
$s3 = new Phera\S3\Client([
    'endpoint' => 'http://127.0.0.1:9000',
    'bucket' => 'local',
]);
```

A client constructed before `Phera\snapshot()` keeps its configuration,
including credentials, across requests. Construct a new client to pick
up rotated credentials. Clients cannot be cloned or serialized.

## Reads and writes

Keys are UTF-8 strings. Pass the original key, including any slashes,
spaces or percent signs. Bodies are binary PHP strings. All methods below
take an optional final `array $options = []`.

- `get($key)` returns the body. Read options include `range` (for example
  `bytes=0-99`) and `ifNoneMatch` (an ETag including its quotes).
- `getWithMetadata($key)` returns `body`, `contentType`, `etag`, `size` in
  bytes, `lastModified`, `metadata` and HTTP `status`. Metadata keys are
  lowercase without the `x-amz-meta-` prefix. ETags retain their quotes.
- `head($key)` returns the same fields except `body`, or null on 404.
  `exists($key)` returns false on 404. Both propagate permission errors.
- `getToFile($key, $path)` streams to a temporary file beside the
  destination and replaces it after a successful transfer. Returns the
  same fields as `head`. Buffered downloads and XML response bodies are
  checked against the remaining PHP `memory_limit` as data arrives.
- `put($key, $body)` returns `etag` and `versionId` (null when absent).
  Options include `contentType`, `cacheControl`, `acl`, `storageClass`
  and `metadata` (nonempty string or integer keys and ASCII header values).
  Numeric keys follow PHP array rules, so `42` and `'42'` refer to the
  same entry while `'042'` remains a separate string key.
- `putFile($key, $path)` accepts the same options and returns the same
  fields. Keep the local file unchanged during upload. Each file range
  is hashed, rewound and streamed in 64 KiB chunks. Files above the
  threshold use sequential multipart uploads with 8 MiB parts, enlarged
  as needed to stay within 10,000 parts. After receiving an upload ID,
  the client attempts to abort on failure or cancellation. A service
  outage or worker shutdown can prevent cleanup.
- `copy($sourceKey, $destKey)` returns `etag` and `versionId`. Set
  `sourceBucket` for cross-bucket copies. Use `metadataDirective` set to
  `REPLACE` with `contentType` and `metadata` to replace source metadata.
- `delete($key)` returns void. `deleteMany($keys)` sends batches of up to
  1,000 keys with Content-MD5. Inspect both `deleted` (keys) and `errors`
  (entries with `key`, `code` and `message`). The client checks every key
  before sending the first batch. Use nonempty UTF-8 keys within the
  [S3 limit of 1,024 bytes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/object-keys.html)
  that can be represented in [XML 1.0](https://www.w3.org/TR/xml/#charsets).
  Earlier batches may have succeeded
  when a later network request fails.

## Listing and sharing objects

`list($prefix = '', $options = [])` returns one ListObjectsV2 page.
Options include `maxKeys` (0 to 1000), `delimiter`, `startAfter` and
`continuationToken`. Each object has `key`, `size`, `etag`,
`lastModified` and `storageClass`. Common prefixes appear in `prefixes`.

```php
$options = ['delimiter' => '/', 'maxKeys' => 100];
do {
    $page = $s3->list('daily/', $options);
    foreach ($page['objects'] as $object) {
        echo $object['key'], ' ', $object['size'], "\n";
    }
    $options['continuationToken'] = $page['nextContinuationToken'];
} while ($page['isTruncated']);

$download = $s3->presignGet('daily/report.pdf', 600, [
    'responseContentDisposition' => 'attachment; filename="report.pdf"',
]);
$upload = $s3->presignPut('incoming/report.pdf', 600, [
    'contentType' => 'application/pdf',
]);
```

Both methods sign locally with `UNSIGNED-PAYLOAD`. The default lifetime is
900 seconds. Values outside 1 to 604800 throw `ValueError`. A signed
`contentType` requires the caller to send that exact Content-Type header.
Treat the URL as a temporary credential.

## Failures and tests

`Phera\S3\S3Exception` extends `RuntimeException`. Its message comes from
the service when available. `getStatusCode()` and `getCode()` return the
HTTP status, or zero for local failures. `getErrorCode()` and
`getRequestId()` expose the S3 code and request ID. HEAD errors often
carry only an HTTP status and request ID. Conditional GET returning 304
throws. Copy and multipart completion can also report an XML error with
status 200. If a response is lost, a retried write may already have taken
effect. Set `maxRetries` to zero when that matters.

Run `cargo test --locked -p phera-ext-s3` for loopback tests and the
AWS [header](https://docs.aws.amazon.com/AmazonS3/latest/developerguide/sig-v4-header-based-auth.html)
and [query](https://docs.aws.amazon.com/AmazonS3/latest/developerguide/sigv4-query-string-auth.html)
signature examples. The runtime's `native_parameter_tables_match_php_stubs`
test checks the declarations in `stubs.php`.
