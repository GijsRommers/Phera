//! In-process unit & integration tests for `Redis::SERIALIZER_PHP` against a
//! minimal RESP2 mock server so serializer parity is verified even without an
//! external Redis daemon.

use phera_extension_api::value::Shared;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use phera_ext_redis::Redis;
use phera_ext_serialize::Serialize;
use phera_extension_api::testing::{TestContext, instantiate};
use phera_extension_api::{
    ArrayKey, ClassEntry, Extension, NativeMethod, Object, PhpArray, Registry, Value, prepare_call,
};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

type HashFields = Vec<(Vec<u8>, Vec<u8>)>;

#[derive(Default)]
struct Store {
    strings: HashMap<Vec<u8>, Vec<u8>>,
    hashes: HashMap<Vec<u8>, HashFields>,
    lists: HashMap<Vec<u8>, VecDeque<Vec<u8>>>,
    seen_commands: Vec<Vec<Vec<u8>>>,
}

async fn start_mock_redis() -> (u16, Arc<Mutex<Store>>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let store = Arc::new(Mutex::new(Store::default()));
    let server_store = Arc::clone(&store);
    let handle = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let store = Arc::clone(&server_store);
            tokio::spawn(async move {
                let (read_half, mut write_half) = stream.into_split();
                let mut reader = BufReader::new(read_half);
                loop {
                    let Some(args) = read_resp_command(&mut reader).await else {
                        break;
                    };
                    let reply = execute(&store, args);
                    if write_half.write_all(&reply).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    (port, store, handle)
}

async fn read_resp_command<R: AsyncBufReadExt + Unpin>(reader: &mut R) -> Option<Vec<Vec<u8>>> {
    let mut line = String::new();
    if reader.read_line(&mut line).await.ok()? == 0 {
        return None;
    }
    let count: usize = line.trim().strip_prefix('*')?.parse().ok()?;
    let mut args = Vec::with_capacity(count);
    for _ in 0..count {
        line.clear();
        if reader.read_line(&mut line).await.ok()? == 0 {
            return None;
        }
        let len: usize = line.trim().strip_prefix('$')?.parse().ok()?;
        let mut buf = vec![0u8; len];
        reader.read_exact(&mut buf).await.ok()?;
        let mut crlf = [0u8; 2];
        reader.read_exact(&mut crlf).await.ok()?;
        args.push(buf);
    }
    Some(args)
}

fn resp_bulk(bytes: Option<&[u8]>) -> Vec<u8> {
    match bytes {
        Some(data) => {
            let mut out = format!("${}\r\n", data.len()).into_bytes();
            out.extend_from_slice(data);
            out.extend_from_slice(b"\r\n");
            out
        }
        None => b"$-1\r\n".to_vec(),
    }
}

fn resp_array(items: &[Option<Vec<u8>>]) -> Vec<u8> {
    let mut out = format!("*{}\r\n", items.len()).into_bytes();
    for item in items {
        out.extend_from_slice(&resp_bulk(item.as_deref()));
    }
    out
}

fn execute(store: &Arc<Mutex<Store>>, args: Vec<Vec<u8>>) -> Vec<u8> {
    let verb = args[0].to_ascii_uppercase();
    let mut state = store.lock().unwrap();
    if verb != b"RESET" {
        state.seen_commands.push(args.clone());
    }
    match verb.as_slice() {
        b"RESET" => b"+RESET\r\n".to_vec(),
        b"PING" => b"+PONG\r\n".to_vec(),
        b"SET" => {
            state.strings.insert(args[1].clone(), args[2].clone());
            b"+OK\r\n".to_vec()
        }
        b"GET" => resp_bulk(state.strings.get(&args[1]).map(Vec::as_slice)),
        b"MSET" => {
            for [key, val] in args[1..].as_chunks::<2>().0 {
                state.strings.insert(key.clone(), val.clone());
            }
            b"+OK\r\n".to_vec()
        }
        b"MGET" => {
            let items: Vec<Option<Vec<u8>>> = args[1..]
                .iter()
                .map(|k| state.strings.get(k).cloned())
                .collect();
            resp_array(&items)
        }
        b"HSET" => {
            let entry = state.hashes.entry(args[1].clone()).or_default();
            let mut added = 0i64;
            for [field, val] in args[2..].as_chunks::<2>().0 {
                if let Some(existing) = entry.iter_mut().find(|(f, _)| f == field) {
                    existing.1 = val.clone();
                } else {
                    entry.push((field.clone(), val.clone()));
                    added += 1;
                }
            }
            format!(":{added}\r\n").into_bytes()
        }
        b"HGET" => {
            let found = state
                .hashes
                .get(&args[1])
                .and_then(|fields| fields.iter().find(|(f, _)| *f == args[2]))
                .map(|(_, v)| v.as_slice());
            resp_bulk(found)
        }
        b"HGETALL" => {
            let mut flat = Vec::new();
            if let Some(fields) = state.hashes.get(&args[1]) {
                for (f, v) in fields {
                    flat.push(Some(f.clone()));
                    flat.push(Some(v.clone()));
                }
            }
            resp_array(&flat)
        }
        b"LPUSH" => {
            let list = state.lists.entry(args[1].clone()).or_default();
            for item in &args[2..] {
                list.push_front(item.clone());
            }
            format!(":{}\r\n", list.len()).into_bytes()
        }
        b"RPUSH" => {
            let list = state.lists.entry(args[1].clone()).or_default();
            for item in &args[2..] {
                list.push_back(item.clone());
            }
            format!(":{}\r\n", list.len()).into_bytes()
        }
        b"LPOP" => {
            let popped = state.lists.get_mut(&args[1]).and_then(VecDeque::pop_front);
            resp_bulk(popped.as_deref())
        }
        b"LRANGE" => {
            let items: Vec<Option<Vec<u8>>> = state
                .lists
                .get(&args[1])
                .map(|list| list.iter().cloned().map(Some).collect())
                .unwrap_or_default();
            resp_array(&items)
        }
        _ => b"-ERR unsupported mock command\r\n".to_vec(),
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    registry.class(ClassEntry::class("Exception"));
    registry.class(ClassEntry::class("RuntimeException"));
    Serialize.register(&mut registry);
    Redis.register(&mut registry);
    registry
}

async fn call_method(
    registry: &Registry,
    ctx: &mut TestContext,
    object: &Shared<Object>,
    name: &str,
    mut args: Vec<Value>,
) -> phera_extension_api::NativeResult {
    let class = registry
        .get_class("Redis")
        .expect("Redis class is registered");
    let entry = class
        .methods
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("missing Redis::{name}"));
    let full_name = format!("Redis::{}", entry.name);
    prepare_call(&full_name, entry.params, &mut args, ctx)?;
    match entry.handler {
        NativeMethod::Sync(function) => function(ctx, Some(object), &args),
        NativeMethod::Async(function) => function(ctx, Some(Shared::clone(object)), args).await,
        _ => panic!("unsupported handler kind for {full_name}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn serializer_php_round_trips_all_types_and_commands() {
    let (port, store, server) = start_mock_redis().await;
    let registry = registry();
    let mut ctx = TestContext::default();
    let redis = instantiate(&registry, "Redis").expect("instantiate Redis");

    // Connect to in-process mock RESP2 server.
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "connect",
            vec![Value::from("127.0.0.1"), Value::Int(i64::from(port))],
        )
        .await
        .unwrap(),
        Value::Bool(true)
    );

    // Configure OPT_SERIALIZER = SERIALIZER_PHP (1) and OPT_PREFIX.
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "setOption",
            vec![Value::Int(1), Value::Int(1)],
        )
        .await
        .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "getOption",
            vec![Value::Int(1)]
        )
        .await
        .unwrap(),
        Value::Int(1)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "setOption",
            vec![Value::Int(2), Value::from("app:")],
        )
        .await
        .unwrap(),
        Value::Bool(true)
    );

    // Nested array value.
    let mut nested = PhpArray::new();
    nested.insert(ArrayKey::str("n"), Value::Int(42));
    nested.insert(ArrayKey::str("flag"), Value::Bool(false));
    nested.insert(ArrayKey::str("empty"), Value::Null);
    nested.insert(ArrayKey::str("bin"), Value::from(b"a\0b\xFFc".as_slice()));
    let nested_val = Value::from(nested);

    // Round-trip SET / GET for scalars, binary strings, null, false, arrays.
    let samples: Vec<(&str, Value, &[u8])> =
        vec![
        ("null", Value::Null, b"N;"),
        ("false", Value::Bool(false), b"b:0;"),
        ("true", Value::Bool(true), b"b:1;"),
        ("int", Value::Int(42), b"i:42;"),
        ("neg", Value::Int(-17), b"i:-17;"),
        ("float", Value::Float(1.5), b"d:1.5;"),
        ("empty", Value::from(""), b"s:0:\"\";"),
        ("str", Value::from("hello"), b"s:5:\"hello\";"),
        ("bin", Value::from(b"a\0b\xFFc".as_slice()), b"s:5:\"a\0b\xFFc\";"),
        (
            "arr",
            nested_val.clone(),
            b"a:4:{s:1:\"n\";i:42;s:4:\"flag\";b:0;s:5:\"empty\";N;s:3:\"bin\";s:5:\"a\0b\xFFc\";}",
        ),
    ];

    for (key, value, expected_wire) in &samples {
        assert_eq!(
            call_method(
                &registry,
                &mut ctx,
                &redis,
                "set",
                vec![Value::from(*key), value.clone()],
            )
            .await
            .unwrap(),
            Value::Bool(true)
        );
        // Key must be prefixed & NOT serialized; value MUST be PHP-serialized.
        let prefixed_key = format!("app:{key}").into_bytes();
        assert_eq!(
            store
                .lock()
                .unwrap()
                .strings
                .get(&prefixed_key)
                .map(Vec::as_slice),
            Some(*expected_wire),
            "wire payload mismatch for key {key}"
        );

        let got = call_method(&registry, &mut ctx, &redis, "get", vec![Value::from(*key)])
            .await
            .unwrap();
        assert_eq!(got, *value, "round-trip mismatch for key {key}");
    }

    // Missing key still returns false (not null).
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "get",
            vec![Value::from("missing")]
        )
        .await
        .unwrap(),
        Value::Bool(false)
    );

    // MSET / MGET round-trip.
    let mut mset_map = PhpArray::new();
    mset_map.insert(ArrayKey::str("m1"), nested_val.clone());
    mset_map.insert(ArrayKey::str("m2"), Value::Bool(false));
    mset_map.insert(ArrayKey::str("m3"), Value::Null);
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "mSet",
            vec![Value::from(mset_map)]
        )
        .await
        .unwrap(),
        Value::Bool(true)
    );
    let mut mget_keys = PhpArray::new();
    mget_keys.push(Value::from("m1")).unwrap();
    mget_keys.push(Value::from("m2")).unwrap();
    mget_keys.push(Value::from("m3")).unwrap();
    mget_keys.push(Value::from("nope")).unwrap();
    let mget = call_method(
        &registry,
        &mut ctx,
        &redis,
        "mGet",
        vec![Value::from(mget_keys)],
    )
    .await
    .unwrap();
    let mut expected_mget = PhpArray::new();
    expected_mget.push(nested_val.clone()).unwrap();
    expected_mget.push(Value::Bool(false)).unwrap();
    expected_mget.push(Value::Null).unwrap();
    expected_mget.push(Value::Bool(false)).unwrap();
    assert_eq!(mget, Value::from(expected_mget));

    // HSET / HGET / HGETALL: hash field names are NOT serialized, values ARE.
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "hSet",
            vec![Value::from("hash"), Value::from("f1"), nested_val.clone()],
        )
        .await
        .unwrap(),
        Value::Int(1)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "hSet",
            vec![Value::from("hash"), Value::from("f2"), Value::Bool(false)],
        )
        .await
        .unwrap(),
        Value::Int(1)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "hGet",
            vec![Value::from("hash"), Value::from("f1")],
        )
        .await
        .unwrap(),
        nested_val
    );
    let mut expected_hash = PhpArray::new();
    expected_hash.insert(ArrayKey::str("f1"), nested_val.clone());
    expected_hash.insert(ArrayKey::str("f2"), Value::Bool(false));
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "hGetAll",
            vec![Value::from("hash")]
        )
        .await
        .unwrap(),
        Value::from(expected_hash)
    );

    // LPUSH / RPUSH / LPOP / LRANGE.
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "lPush",
            vec![Value::from("list"), Value::Int(10)],
        )
        .await
        .unwrap(),
        Value::Int(1)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "rPush",
            vec![Value::from("list"), nested_val.clone()],
        )
        .await
        .unwrap(),
        Value::Int(2)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "lPop",
            vec![Value::from("list")]
        )
        .await
        .unwrap(),
        Value::Int(10)
    );
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "lPop",
            vec![Value::from("list")]
        )
        .await
        .unwrap(),
        nested_val
    );

    // Raw/invalid serialized data in Redis falls back cleanly to raw string
    // on GET and _unpack with NO warnings, while _unserialize throws RedisException.
    for (k, raw) in [
        ("raw_text", b"plain-text".as_slice()),
        ("raw_empty", b"".as_slice()),
        ("raw_trunc", b"s:99:\"truncated\";".as_slice()),
    ] {
        store
            .lock()
            .unwrap()
            .strings
            .insert(format!("app:{k}").into_bytes(), raw.to_vec());
        assert_eq!(
            call_method(&registry, &mut ctx, &redis, "get", vec![Value::from(k)])
                .await
                .unwrap(),
            Value::from(raw)
        );
        assert_eq!(
            call_method(
                &registry,
                &mut ctx,
                &redis,
                "_unpack",
                vec![Value::from(raw)]
            )
            .await
            .unwrap(),
            Value::from(raw)
        );
        let err = call_method(
            &registry,
            &mut ctx,
            &redis,
            "_unserialize",
            vec![Value::from(raw)],
        )
        .await
        .unwrap_err();
        let (class, message, _, _) = err
            .into_exception_parts()
            .expect("expected RedisException throw");
        assert_eq!(class, "RedisException");
        assert!(
            message.contains("Invalid serialized data, or unserialization error"),
            "unexpected _unserialize message: {message}"
        );
    }

    // Valid _serialize / _unserialize / _pack / _unpack.
    let ser = call_method(
        &registry,
        &mut ctx,
        &redis,
        "_serialize",
        vec![nested_val.clone()],
    )
    .await
    .unwrap();
    assert_eq!(
        call_method(
            &registry,
            &mut ctx,
            &redis,
            "_unserialize",
            vec![ser.clone()]
        )
        .await
        .unwrap(),
        nested_val
    );
    assert_eq!(
        call_method(&registry, &mut ctx, &redis, "_unpack", vec![ser])
            .await
            .unwrap(),
        nested_val
    );
    assert!(
        ctx.diagnostics.entries.is_empty(),
        "unexpected PHP warnings/notices: {:?}",
        ctx.diagnostics.entries
    );

    // Close connection cleanly before shutting down mock server.
    let _ = call_method(&registry, &mut ctx, &redis, "close", vec![]).await;
    server.abort();
}
