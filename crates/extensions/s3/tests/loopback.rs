#![forbid(unsafe_code)]
mod mock;

use bytes::Bytes;
use http::Request;
use http_body_util::{BodyExt, Full};
use hyper_util::{client::legacy::Client, rt::TokioExecutor};
use phera_runtime::{BootReport, HttpRequest, Runtime};
use std::{fs, path::Path, sync::atomic::Ordering, time::Duration};
use tokio::{task::LocalSet, time::timeout};

fn source(endpoint: &str, body: &str) -> String {
    format!(
        r#"<?php
use Phera\S3\{{Client, S3Exception}};
$options = ['bucket'=>'store', 'endpoint'=>'{endpoint}', 'region'=>'us-east-1', 'accessKey'=>'local',
    'secretKey'=>'mock-secret', 'sessionToken'=>'a+b/=', 'timeoutMs'=>10000];
$c = new Client($options);
{body}"#
    )
}

async fn run(dir: &Path, endpoint: &str, body: &str) -> String {
    let script = dir.join("index.php");
    fs::write(&script, source(endpoint, body)).unwrap();
    let result = LocalSet::new()
        .run_until(Runtime::new().run_file(&script, &[], None))
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&result.output).into_owned();
    assert_eq!(result.status, 0, "{text}");
    text
}

#[tokio::test]
async fn metadata_round_trips_php_keys_and_rejects_empty_names() {
    let (endpoint, _) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        &endpoint,
        r#"
$c->put('obj', 'original', ['metadata'=>['42'=>'number', '042'=>'literal', -7=>'negative']]);
try {
    $c->put('obj', 'overwritten', ['metadata'=>[''=>'bad']]);
} catch (S3Exception $e) { echo $e->getErrorCode(), "\n"; }
$r = $c->getWithMetadata('obj');
$m = $r['metadata'];
echo $r['body'], '/', $m['42'], '/', $m[42], '/', $m['042'], '/', $c->head('obj')['metadata'][-7];
"#,
    )
    .await;
    assert_eq!(
        out,
        "InvalidArgument\noriginal/number/number/literal/negative"
    );
}

#[tokio::test]
async fn invalid_source_buckets_never_reach_the_service() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        &endpoint,
        r#"
foreach (['', '.', '..', 'a/b', 'a b', 'a?b'] as $bucket) {
    try { $c->copy('from', 'to', ['sourceBucket'=>$bucket]); }
    catch (S3Exception $e) { echo $e->getErrorCode(), "\n"; }
}
"#,
    )
    .await;
    assert_eq!(out, "InvalidArgument\n".repeat(6));
    assert_eq!(mock.connections.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn invalid_late_delete_key_prevents_every_batch() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        &endpoint,
        r#"
$keys = array_fill(0, 1000, 'keep');
foreach (['', false, "\xff", "bad\0key", str_repeat('x', 1025)] as $invalid) {
    $keys[1000] = $invalid;
    try { $c->deleteMany($keys); }
    catch (S3Exception $e) { echo $e->getErrorCode(), "\n"; }
}
"#,
    )
    .await;
    assert_eq!(out, "InvalidArgument\n".repeat(5));
    assert!(mock.data.lock().unwrap().batches.is_empty());
    assert_eq!(mock.connections.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn client_cannot_be_cloned() {
    let (endpoint, _) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        &endpoint,
        r#"
try { $copy = clone $c; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo $c->get('fast');
"#,
    )
    .await;
    assert_eq!(
        out,
        "Trying to clone an uncloneable object of class Phera\\S3\\Client\nfast"
    );
}

#[tokio::test]
async fn presigning_normalizes_default_ports_and_host_case_only() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(
        dir.path(),
        "https://S3.Example.com:443/Base",
        r#"
echo explode('?', $c->presignGet('Key'))[0], "\n";
$options['endpoint'] = 'http://127.0.0.1:80';
echo explode('?', (new Client($options))->presignPut('Key'))[0], "\n";
$options['endpoint'] = 'https://S3.Example.com:8443';
$options['pathStyle'] = false;
echo explode('?', (new Client($options))->presignGet('Key', options:['bucket'=>'Store']))[0];
"#,
    )
    .await;
    assert_eq!(
        out,
        "https://s3.example.com/Base/store/Key\nhttp://127.0.0.1/store/Key\nhttps://store.s3.example.com:8443/Key"
    );
}

#[tokio::test]
async fn objects_pagination_batches_and_pooling() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &endpoint, r#"
$key = 'a &/+%';
$p = $c->put($key,"a\0bc",['contentType'=>'text/plain','metadata'=>['name'=>'test'],
    'cacheControl'=>'no-store','acl'=>'private','storageClass'=>'STANDARD']);
echo $p['etag'], '/', $p['versionId'], "\n";
$m = $c->getWithMetadata($key);
echo bin2hex($m['body']), '/', $m['contentType'], '/', $m['metadata']['name'], '/', $m['size'], '/', $m['status'], "\n";
echo $c->head($key)['size'], '/', (int)$c->exists($key), '/', bin2hex($c->get($key,['range'=>'bytes=1-2'])), "\n";
$copy=$c->copy($key, 'dup', ['sourceBucket'=>'store','metadataDirective'=>'REPLACE','metadata'=>['name'=>'other']]);
echo $copy['etag'], '/', bin2hex($c->get('dup')), "\n";
$c->delete('dup');
echo (int)($c->head('dup')===null), '/', (int)$c->exists('dup'), "\n";
$a=$c->list('a &/', ['maxKeys'=>1,'delimiter'=>'/','startAfter'=>'a &/0']);
$b=$c->list('a &/', ['continuationToken'=>$a['nextContinuationToken']]);
echo $a['objects'][0]['key'], '|', $a['objects'][0]['etag'], '|', $a['prefixes'][0], '|', (int)$a['isTruncated'], '|',
    $b['objects'][0]['key'], '|', $b['objects'][0]['size'], '|', (int)$b['isTruncated'], "\n";
$keys=array_fill(0,999,'filler');
$keys[]=$key;
$keys[]='protected';
$r=$c->deleteMany($keys);
echo count($r['deleted']), '|', $r['deleted'][999], '|', $r['errors'][0]['code'], '|', (int)$c->exists($key);
"#).await;
    assert_eq!(
        out,
        "tag/v1\n61006263/text/plain/test/4/200\n4/1/0062\ncopied/61006263\n1/0\na &/a|\"a\"|a &/sub/|1|a &/b|8|0\n1000|a &/+%|AccessDenied|0"
    );
    assert_eq!(mock.data.lock().unwrap().batches, [1000, 1]);
    assert_eq!(mock.connections.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn service_errors_and_retries() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &endpoint, r#"
foreach (['missing','denied'] as $key) {
    try { $c->get($key); } catch (S3Exception $e) {
        echo $e->getStatusCode(), '/', $e->getErrorCode(), '/', $e->getMessage(), '/', $e->getRequestId(), "\n";
    }
}
try { $c->exists('denied'); } catch (S3Exception $e) {echo $e->getCode(), '/', $e->getRequestId(), "\n";}
try { $c->get('ignored',['ifNoneMatch'=>'tag']); } catch (S3Exception $e) {echo $e->getStatusCode(), "\n";}
try { $c->copy('a','bad-copy'); } catch (S3Exception $e) { echo $e->getErrorCode(), "\n"; }
echo $c->get('retry'), "\n";
$options['maxRetries']=0;
$options['timeoutMs']=50;
try { (new Client($options))->get('timeout'); } catch (S3Exception $e) {echo $e->getErrorCode();}
"#).await;
    assert_eq!(
        out,
        "404/NoSuchKey/bad & gone/xml-id\n403/AccessDenied/bad & gone/xml-id\n403/header-id\n304\nInternalError\nretried\nTimeout"
    );
    assert_eq!(mock.data.lock().unwrap().retries, 2);
}

#[tokio::test]
async fn multipart_abort_and_streaming_with_low_memory() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let mut large = vec![42; 8 * 1024 * 1024];
    large.extend_from_slice(b"last part");
    fs::write(dir.path().join("input"), &large).unwrap();
    fs::write(dir.path().join("small"), "small").unwrap();
    let out = run(dir.path(), &endpoint, r#"
ini_set('memory_limit','2M');
$c->putFile('small',__DIR__.'/small');
echo $c->get('small'), "\n";
echo $c->putFile('large',__DIR__.'/input')['etag'], "\n";
try { $c->putFile('broken',__DIR__.'/input'); } catch (S3Exception $e) {echo $e->getErrorCode(), "\n";}
try { $c->get('huge'); } catch (S3Exception $e) {echo $e->getErrorCode(), "\n";}
try { $c->getWithMetadata('chunked'); } catch (S3Exception $e) {echo $e->getErrorCode(), "\n";}
echo $c->getToFile('large',__DIR__.'/output')['size'], "\n";
try { $c->getToFile('missing',__DIR__.'/output'); } catch (S3Exception $e) {echo $e->getErrorCode();}
"#).await;
    assert_eq!(
        out,
        format!(
            "small\ncomplete\nBadPart\nMemoryLimitExceeded\nMemoryLimitExceeded\n{}\nNoSuchKey",
            large.len()
        )
    );
    assert!(fs::read(dir.path().join("output")).unwrap() == large);
    let data = mock.data.lock().unwrap();
    assert_eq!((data.completed, data.aborted), (1, 1));
}

#[tokio::test]
async fn presigned_requests_and_environment() {
    let (endpoint, _mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &endpoint, r#"
putenv("AWS_ENDPOINT_URL=".$options['endpoint']);
putenv("AWS_REGION=us-east-1");
putenv("AWS_ACCESS_KEY_ID=local");
putenv("AWS_SECRET_ACCESS_KEY=mock-secret");
putenv("AWS_SESSION_TOKEN=a+b/=");
$c=new Client([]);
echo $c->presignPut('presigned',options:['bucket'=>'store','contentType'=>'text/plain']), "\n";
echo $c->presignGet('presigned',900,['bucket'=>'store','responseContentDisposition'=>'attachment; filename=a+b.txt']), "\n";
foreach ([0,-1,604801] as $ttl) {
    try { $c->presignGet('key',$ttl); } catch (ValueError $e) {echo 'X';}
}
"#).await;
    let mut lines = out.lines();
    let http = Client::builder(TokioExecutor::new()).build_http::<Full<Bytes>>();
    let put = Request::put(lines.next().unwrap())
        .header("content-type", "text/plain")
        .body(Full::from("hello"))
        .unwrap();
    assert_eq!(http.request(put).await.unwrap().status(), 200);
    let get = http
        .get(lines.next().unwrap().parse().unwrap())
        .await
        .unwrap();
    assert_eq!(get.into_body().collect().await.unwrap().to_bytes(), "hello");
    assert_eq!(lines.next(), Some("XXX"));
}

fn request(key: &str) -> HttpRequest {
    HttpRequest {
        method: "GET".into(),
        target: format!("/index.php?key={key}"),
        path: "/index.php".into(),
        query: format!("key={key}"),
        protocol: "HTTP/1.1".into(),
        headers: vec![("Host".into(), b"example.test".to_vec())],
        body: Vec::new(),
        remote_addr: "127.0.0.1:1234".parse().unwrap(),
        local_addr: "127.0.0.1:80".parse().unwrap(),
        https: false,
    }
}

#[tokio::test]
async fn cancelled_upload_also_aborts() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("input"), "upload").unwrap();
    timeout(Duration::from_secs(5), async {
        tokio::select! {
            out = run(dir.path(), &endpoint, "$c->putFile('cancel', __DIR__.'/input', ['multipartThreshold'=>1]);") => panic!("{out}"),
            () = mock.entered.notified() => {}
        }
        mock.cleaned.notified().await;
    }).await.unwrap();
    assert_eq!(mock.data.lock().unwrap().aborted, 1);
}

#[tokio::test(flavor = "current_thread")]
async fn snapshot_client_overlaps_requests_on_one_worker() {
    let (endpoint, mock) = mock::start().await;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let script = root.join("index.php");
    fs::write(
        &script,
        source(
            &endpoint,
            r#"Phera\snapshot(); echo $c->get($_GET['key']);"#,
        ),
    )
    .unwrap();
    LocalSet::new()
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            assert!(matches!(
                worker.boot(&script, root).await,
                BootReport::Snapshot { .. }
            ));
            let slow = worker.handle_request(&script, root, request("slow"));
            let fast = async {
                mock.entered.notified().await;
                let response = worker.handle_request(&script, root, request("fast")).await;
                assert_eq!(response.body.as_slice(), b"fast");
                mock.release.notify_one();
            };
            // The slow request cannot finish until the fast request has returned.
            let (response, ()) =
                timeout(Duration::from_secs(5), async { tokio::join!(slow, fast) })
                    .await
                    .unwrap();
            assert_eq!(response.body.as_slice(), b"released");
            assert_eq!(
                worker
                    .handle_request(&script, root, request("fast"))
                    .await
                    .body
                    .as_slice(),
                b"fast"
            );
        })
        .await;
}

#[tokio::test]
async fn addressing_and_required_options() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), "https://objects.example:9443/base", r#"
echo explode('?', $c->presignGet('a//b +%'))[0], "\n";
$options['pathStyle'] = false;
echo explode('?', (new Client($options))->presignGet('a', 604800, ['bucket'=>'other']))[0], "\n";
putenv('AWS_ENDPOINT_URL');
putenv('AWS_REGION');
unset($options['endpoint'], $options['pathStyle'], $options['region']);
echo explode('?', (new Client($options))->presignGet('a'))[0], "\n";
unset($options['bucket']);
try { (new Client($options))->presignGet('key'); } catch (S3Exception $e) { echo $e->getErrorCode(), "\n"; }
$options['endpoint']='ftp://example.com';
try { new Client($options); } catch (S3Exception $e) { echo $e->getErrorCode(); }
"#).await;
    assert_eq!(
        out,
        "https://objects.example:9443/base/store/a//b%20%2B%25\nhttps://other.objects.example:9443/base/a\nhttps://store.s3.us-east-1.amazonaws.com/a\nInvalidArgument\nInvalidArgument"
    );
}
