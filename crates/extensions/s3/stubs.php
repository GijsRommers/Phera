<?php

namespace Phera\S3;

class S3Exception extends \RuntimeException
{
    public readonly string $errorCode;
    public readonly string $requestId;

    public function getStatusCode(): int {}
    public function getErrorCode(): string {}
    public function getRequestId(): string {}
}

final class Client
{
    /** @param array{bucket?:string, region?:string, endpoint?:string, accessKey?:string, secretKey?:string, sessionToken?:string, pathStyle?:bool, timeoutMs?:int, maxRetries?:int, multipartThreshold?:int} $options */
    public function __construct(array $options) {}

    /** @param array{bucket?:string, range?:string, ifNoneMatch?:string} $options */
    public function get(string $key, array $options = []): string {}

    /** @return array{body:string, contentType:?string, etag:?string, size:int, lastModified:?string, metadata:array<array-key,string>, status:int} */
    public function getWithMetadata(string $key, array $options = []): array {}

    /**
     * @param array{bucket?:string, contentType?:string, metadata?:array<array-key,string>, cacheControl?:string, acl?:string, storageClass?:string} $options
     * @return array{etag:?string, versionId:?string}
     */
    public function put(string $key, string $body, array $options = []): array {}

    /** @return array{etag:?string, versionId:?string} */
    public function putFile(string $key, string $path, array $options = []): array {}

    /** @return array{contentType:?string, etag:?string, size:int, lastModified:?string, metadata:array<array-key,string>, status:int} */
    public function getToFile(string $key, string $path, array $options = []): array {}

    /** @return array{contentType:?string, etag:?string, size:int, lastModified:?string, metadata:array<array-key,string>, status:int}|null */
    public function head(string $key, array $options = []): ?array {}

    public function exists(string $key, array $options = []): bool {}

    public function delete(string $key, array $options = []): void {}

    /**
     * @param list<string> $keys
     * @return array{deleted:list<string>, errors:list<array{key:string, code:?string, message:?string}>}
     */
    public function deleteMany(array $keys, array $options = []): array {}

    /**
     * @param array{bucket?:string, sourceBucket?:string, metadataDirective?:string, contentType?:string, metadata?:array<array-key,string>} $options
     * @return array{etag:?string, versionId:?string}
     */
    public function copy(string $sourceKey, string $destKey, array $options = []): array {}

    /**
     * @param array{bucket?:string, maxKeys?:int, delimiter?:string, continuationToken?:string, startAfter?:string} $options
     * @return array{objects:list<array{key:string, size:int, etag:?string, lastModified:?string, storageClass:?string}>, prefixes:list<string>, isTruncated:bool, nextContinuationToken:?string}
     */
    public function list(string $prefix = '', array $options = []): array {}

    /** @param array{bucket?:string, contentType?:string, responseContentDisposition?:string} $options */
    public function presignGet(string $key, int $expiresSeconds = 900, array $options = []): string {}

    /** @param array{bucket?:string, contentType?:string, responseContentDisposition?:string} $options */
    public function presignPut(string $key, int $expiresSeconds = 900, array $options = []): string {}
}
