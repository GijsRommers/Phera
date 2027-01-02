//! A classic request learns only the work it can skip on the next visit.
#![cfg(unix)]
use phera_runtime::{HttpRequest, Runtime, WebWorker};
use std::path::Path;

/// A worker that looks for changed files in every request.
fn site(code: &str) -> (tempfile::TempDir, WebWorker) {
    site_with(code, &[("opcache.revalidate_freq", "0")])
}

fn site_with(code: &str, ini: &[(&str, &str)]) -> (tempfile::TempDir, WebWorker) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("index.php"),
        format!("<?php require __DIR__.'/boot.php'; {code}"),
    )
    .unwrap();
    let mut bootstrap = String::from("<?php require __DIR__.'/config.php';");
    for i in 0..5 {
        let name = format!("part{i}.php");
        std::fs::write(root.join(&name), format!("<?php class Part{i} {{}}")).unwrap();
        bootstrap.push_str(&format!(" require __DIR__.'/{name}';"));
    }
    std::fs::write(root.join("boot.php"), bootstrap).unwrap();
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>1];").unwrap();
    let ini = ini
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    (dir, Runtime::new().with_startup_ini(ini).web_worker(0))
}

async fn answer(worker: &WebWorker, root: &Path, n: u32) -> String {
    answer_of(worker, root, "index.php", n).await
}

async fn answer_of(worker: &WebWorker, root: &Path, script: &str, n: u32) -> String {
    let response = worker
        .handle_request(
            &root.join(script),
            root,
            HttpRequest {
                method: "POST".into(),
                target: format!("/?q={n}"),
                path: "/".into(),
                query: format!("q={n}"),
                protocol: "HTTP/1.1".into(),
                headers: vec![
                    (
                        "Content-Type".into(),
                        b"application/x-www-form-urlencoded".to_vec(),
                    ),
                    ("Cookie".into(), format!("n={n}").into_bytes()),
                    ("X-Id".into(), n.to_string().into_bytes()),
                ],
                body: format!("p={n}").into_bytes(),
                remote_addr: "203.0.113.9:51000".parse().unwrap(),
                local_addr: "127.0.0.1:8080".parse().unwrap(),
                https: false,
            },
        )
        .await;
    assert_eq!(response.status, 200);
    String::from_utf8(response.body).unwrap()
}

fn checkpoint(worker: &WebWorker, root: &Path) -> Box<phera_vm::Vm> {
    worker
        .fork_snapshot(&root.join("index.php"))
        .expect("expected an automatically captured prefix")
        .unwrap()
}

#[tokio::test]
async fn forks_install_new_inputs_and_copy_mutable_roots() {
    let (dir, worker) = site(
        r#"
        $box = new class { public $n = 0; public static $s = 0; function __destruct(){echo "D";} };
        $next = function() use ($box) { static $count=0; return ++$box->n + ++$count + ++$box::$s; };
        spl_autoload_register(function($class){ require __DIR__.'/type.php'; });
        $n = $_SERVER['HTTP_X_ID'];
        usleep(1000);
        echo $n,':',$_GET['q'],':',$_POST['p'],':',$_COOKIE['n'],':',$_REQUEST['q'],':',file_get_contents('php://input'),':',filter_input(INPUT_GET,'q',FILTER_DEFAULT,0),':',$next(),':',++$config['v'],':',Loaded::VALUE;
    "#,
    );
    let root = dir.path();
    std::fs::write(
        root.join("type.php"),
        "<?php class Loaded {const VALUE = 7;}",
    )
    .unwrap();
    let verify = async |n| {
        let got = answer(&worker, root, n).await;
        assert_eq!(got, format!("{n}:{n}:{n}:{n}:{n}:p={n}:{n}:3:2:7D"));
    };
    verify(1).await;
    let fork = checkpoint(&worker, root);
    assert!(fork.global("_SERVER").is_none());
    assert!(fork.global("_GET").is_none());
    assert_eq!(fork.included_files().len(), 8);
    futures_util::future::join_all((2..34).map(verify)).await;
}

#[tokio::test]
async fn prefix_edits_invalidate_before_the_next_request() {
    let (dir, worker) = site("echo $config['v'],$_GET['q'];");
    let root = dir.path();
    assert_eq!(answer(&worker, root, 1).await, "11");
    drop(checkpoint(&worker, root));
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>2];").unwrap();
    assert_eq!(answer(&worker, root, 2).await, "22");
    std::fs::write(root.join("index.php"), "<?php echo 'new';").unwrap();
    assert_eq!(answer(&worker, root, 3).await, "new");
}

/// Package the same eight source files as the source-only checkpoint tests.
fn packaged_site(mode: phera_bytecode::facts::BuildMode) -> (tempfile::TempDir, WebWorker) {
    use phera_aot::{AotImage, FileFlags, ImageFileEntry, ImageInput, ImageManifest, ImageTarget};
    use phera_runtime::image::{compile_bytes_for_target, runtime_abi_hash};
    use std::sync::Arc;

    let (dir, _) = site("echo $config['v'], $_GET['q'];");
    let root = dir.path().canonicalize().unwrap();
    let mut files = Vec::new();
    let mut units = Vec::new();
    for file in std::fs::read_dir(&root).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        let source = std::fs::read(&path).unwrap();
        let canonical = path.to_str().unwrap();
        files.push(ImageFileEntry {
            relative_path: name.to_owned(),
            canonical_path: canonical.to_owned(),
            unit_web: Some(units.len() as u32),
            unit_cli: None,
            source_len: source.len() as u64,
            source_hash: phera_aot::blake2b_128(&source),
            flags: if name == "index.php" {
                FileFlags::ENTRY
            } else {
                FileFlags::NONE
            },
        });
        units.push(Arc::new(
            compile_bytes_for_target(&source, canonical, ImageTarget::Web).unwrap(),
        ));
    }
    let bytes = phera_aot::encode_image(&ImageInput {
        runtime_abi_hash: runtime_abi_hash(),
        manifest: ImageManifest {
            project_root: root.to_str().unwrap().to_owned(),
            mode,
            has_web: true,
            has_cli: false,
            allow: vec![],
            framework: None,
            entries: vec!["index.php".into()],
            include_globs: vec![],
            exclude_globs: vec![],
            include_dev: false,
        },
        files,
        units,
        classmap: vec![],
        program_facts: None,
        audit: Default::default(),
    })
    .unwrap();
    let image = AotImage::from_bytes(bytes.into(), Some(runtime_abi_hash())).unwrap();
    let worker = Runtime::new()
        .with_startup_ini(vec![("opcache.revalidate_freq".into(), "0".into())])
        .with_image(image)
        .web_worker(0);
    (dir, worker)
}

#[tokio::test]
async fn hybrid_checkpoint_tracks_edits_deletion_and_restoration() {
    let (dir, worker) = packaged_site(phera_bytecode::facts::BuildMode::Hybrid);
    let root = dir.path().canonicalize().unwrap();
    let config = root.join("config.php");
    assert_eq!(answer(&worker, &root, 1).await, "11");
    drop(checkpoint(&worker, &root));
    std::fs::write(&config, "<?php $config=['v'=>2];").unwrap();
    assert_eq!(answer(&worker, &root, 2).await, "22");
    drop(checkpoint(&worker, &root));
    std::fs::remove_file(&config).unwrap();
    assert_eq!(answer(&worker, &root, 3).await, "13");
    drop(checkpoint(&worker, &root));
    std::fs::write(&config, "<?php $config=['v'=>4];").unwrap();
    assert_eq!(answer(&worker, &root, 4).await, "44");
}

#[tokio::test]
async fn strict_checkpoint_needs_no_source_files() {
    let (dir, worker) = packaged_site(phera_bytecode::facts::BuildMode::Strict);
    let root = dir.path().canonicalize().unwrap();
    for file in std::fs::read_dir(&root).unwrap() {
        std::fs::remove_file(file.unwrap().path()).unwrap();
    }
    assert_eq!(answer(&worker, &root, 1).await, "11");
    assert_eq!(checkpoint(&worker, &root).included_files().len(), 8);
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>2];").unwrap();
    assert_eq!(answer(&worker, &root, 2).await, "12");
}

/// With `opcache.validate_timestamps=0` an edited file keeps its first code,
/// but what the script asks the filesystem is still asked in every request.
#[tokio::test]
async fn files_that_are_never_checked_keep_their_code_in_a_checkpoint() {
    let (dir, worker) = site_with(
        "echo $config['v'],$flag ? 'on' : 'off',$_GET['q'];",
        &[("opcache.validate_timestamps", "0")],
    );
    let root = dir.path();
    let boot = std::fs::read_to_string(root.join("boot.php")).unwrap();
    std::fs::write(
        root.join("boot.php"),
        format!("{boot} $flag = file_exists(__DIR__.'/flag');"),
    )
    .unwrap();
    assert_eq!(answer(&worker, root, 1).await, "1off1");
    drop(checkpoint(&worker, root));
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>2];").unwrap();
    std::fs::write(root.join("index.php"), "<?php echo 'new';").unwrap();
    assert_eq!(answer(&worker, root, 2).await, "1off2");
    // The changed answer drops the checkpoint. The request then runs from
    // the top, with the code that the worker first loaded.
    std::fs::write(root.join("flag"), "").unwrap();
    assert_eq!(answer(&worker, root, 3).await, "1on3");
    drop(checkpoint(&worker, root));
    std::fs::remove_file(root.join("config.php")).unwrap();
    assert_eq!(answer(&worker, root, 4).await, "1on4");
    std::fs::remove_file(root.join("flag")).unwrap();
    assert_eq!(answer(&worker, root, 5).await, "1off5");
}

/// As opcache, which looks at a script once per `opcache.revalidate_freq`.
#[tokio::test]
async fn a_checkpoint_checks_its_files_once_per_interval() {
    let (dir, worker) = site_with(
        "echo $config['v'],$_GET['q'];",
        &[("opcache.revalidate_freq", "2")],
    );
    let root = dir.path();
    assert_eq!(answer(&worker, root, 1).await, "11");
    let started = std::time::Instant::now();
    drop(checkpoint(&worker, root));
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>2];").unwrap();
    let got = answer(&worker, root, 2).await;
    if started.elapsed() < std::time::Duration::from_secs(1) {
        assert_eq!(got, "12");
    }
    tokio::time::sleep(std::time::Duration::from_millis(2200)).await;
    assert_eq!(answer(&worker, root, 3).await, "23");
}

/// An answer of the filesystem that changes ends the checkpoint, and not the
/// interval in which an edited file keeps its first code. The worker keeps a
/// new checkpoint once it runs the edited file.
#[tokio::test]
async fn an_edit_shows_at_the_end_of_its_interval_when_a_checkpoint_ends_earlier() {
    let (dir, worker) = site_with(
        "$flag = file_exists(__DIR__.'/flag'); usleep(1); echo $config['v'],$flag ? 'on' : 'off',$_GET['q'];",
        &[("opcache.revalidate_freq", "2")],
    );
    let root = dir.path();
    let started = std::time::Instant::now();
    assert_eq!(answer(&worker, root, 1).await, "1off1");
    drop(checkpoint(&worker, root));
    std::fs::write(root.join("config.php"), "<?php $config=['v'=>2];").unwrap();
    std::fs::write(root.join("flag"), "").unwrap();
    for (request, expected) in [(2, "1on2"), (3, "1on3")] {
        let got = answer(&worker, root, request).await;
        if started.elapsed() < std::time::Duration::from_millis(1800) {
            assert_eq!(got, expected);
            assert!(worker.fork_snapshot(&root.join("index.php")).is_none());
        }
    }
    tokio::time::sleep(std::time::Duration::from_millis(2200)).await;
    assert_eq!(answer(&worker, root, 4).await, "2on4");
    drop(checkpoint(&worker, root));
    assert_eq!(answer(&worker, root, 5).await, "2on5");
}

#[tokio::test]
async fn effects_and_handler_registration_run_once_per_request() {
    let (dir, worker) = site(
        r#"
        set_error_handler(function(){echo 'warn:';});
        trigger_error('hello');
        file_put_contents(__DIR__.'/calls','X',FILE_APPEND);
        echo getenv('PHERA_PREFIX_TEMP') === false ? 'clean:' : 'leak:';
        putenv('PHERA_PREFIX_TEMP=yes');
        echo basename(getcwd()),':',$_GET['q'];
        chdir('..');
    "#,
    );
    let root = dir.path();
    for n in 1..=4 {
        assert_eq!(
            answer(&worker, root, n).await,
            format!(
                "warn:clean:{}:{n}",
                root.file_name().unwrap().to_string_lossy()
            )
        );
    }
    drop(checkpoint(&worker, root));
    assert_eq!(std::fs::read(root.join("calls")).unwrap(), b"XXXX");
}

#[tokio::test]
async fn hidden_input_in_a_callback_cannot_poison_the_checkpoint() {
    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($name){ $GLOBALS['found']=$_GET['q']; require __DIR__.'/type.php'; });
        $instance=new Loaded;
        echo $GLOBALS['found'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("type.php"), "<?php class Loaded {}").unwrap();
    for n in 1..=3 {
        assert_eq!(answer(&worker, root, n).await, n.to_string());
    }
}

#[tokio::test]
async fn clock_random_and_indirect_input_are_per_request() {
    for getter in [
        "$_GET['q']",
        "$GLOBALS['_GET']['q']",
        "(function () { return $_GET['q']; })()",
        "(function ($x) { return $x; })($_GET['q'])",
        "filter_input(INPUT_GET, 'q',FILTER_DEFAULT,0)",
    ] {
        let (dir, worker) = site(&format!("$input = {getter}; echo $input;"));
        for n in 1..=3 {
            assert_eq!(answer(&worker, dir.path(), n).await, n.to_string());
        }
    }

    let (dir, worker) = site(
        r#"
        $tick = hrtime(true);
        $random = bin2hex(random_bytes(16));
        echo $tick, ':', $random;
    "#,
    );
    let first = answer(&worker, dir.path(), 1).await;
    drop(checkpoint(&worker, dir.path()));
    let second = answer(&worker, dir.path(), 2).await;
    let (a, x) = first.split_once(':').unwrap();
    let (b, y) = second.split_once(':').unwrap();
    assert!(a.parse::<u64>().unwrap() < b.parse::<u64>().unwrap());
    assert_ne!(x, y);
}

#[tokio::test]
async fn a_request_cannot_change_the_next_workers_environment_or_mask() {
    let (dir, _) = site(
        r#"
        error_reporting(123);
        $mode = getenv('MODE');
        putenv('MODE=modified');
        echo $mode, ':', error_reporting(), ':',getenv('MODE'),':',$_GET['q'];
        error_reporting(0);
    "#,
    );
    for mode in ["one", "two"] {
        let mut env = phera_dotenv::Environment::default();
        env.insert(b"MODE".to_vec(), mode.as_bytes().to_vec());
        let worker = Runtime::with_environment(env).web_worker(0);
        for n in 1..=3 {
            assert_eq!(
                answer(&worker, dir.path(), n).await,
                format!("{mode}:123:modified:{n}")
            );
        }
        drop(checkpoint(&worker, dir.path()));
    }
}

#[tokio::test]
async fn a_symlink_substitution_cannot_keep_a_stale_constant() {
    let (dir, worker) = site("echo $config['v'];");
    let root = dir.path();
    assert_eq!(answer(&worker, root, 1).await, "1");
    drop(checkpoint(&worker, root));
    std::fs::write(root.join("other.php"), "<?php $config=['v'=>7];").unwrap();
    std::fs::remove_file(root.join("config.php")).unwrap();
    std::os::unix::fs::symlink("other.php", root.join("config.php")).unwrap();
    assert_eq!(answer(&worker, root, 2).await, "7");
    assert!(worker.fork_snapshot(&root.join("index.php")).is_none());
}

#[tokio::test]
async fn early_effects_run_in_full_and_tiny_prefixes_are_not_kept() {
    let (dir, worker) = site("");
    let root = dir.path();
    let script = root.join("index.php");
    std::fs::write(
        &script,
        r#"<?php
        file_put_contents(__DIR__.'/calls', 'A', FILE_APPEND);
        require __DIR__.'/boot.php';
        echo $_GET['q'];
    "#,
    )
    .unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, n.to_string());
        assert!(worker.fork_snapshot(&script).is_none());
    }
    assert_eq!(std::fs::read(root.join("calls")).unwrap(), b"AAAA");
}

#[tokio::test]
async fn nested_boundaries_preserve_the_stack_and_prior_side_effects() {
    let (dir, worker) = site(
        r#"
        function render($value, $q) { return "$value:$q"; }
        function dispatch($config) {
            $config['v'] += 2;
            return render($config['v'], $_POST['p']);
        }
        echo dispatch($config);
    "#,
    );
    let root = dir.path();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("3:{n}"));
        drop(checkpoint(&worker, root));
    }
}

#[tokio::test]
async fn dynamic_native_calls_and_streams_are_never_replayed_from_a_copy() {
    for getter in [
        "$read = 'file_get_contents'; $input = $read('php://input');",
        "$input = call_user_func('file_get_contents', 'php://input');",
        "$input = implode('', array_map('file_get_contents', ['php://input']));",
        "$input = (new class { function __get($key) { return file_get_contents('php://input'); } })->body;",
    ] {
        let (dir, worker) = site(&format!("{getter} echo $input;"));
        for n in 1..=3 {
            assert_eq!(answer(&worker, dir.path(), n).await, format!("p={n}"));
        }
    }
}

#[tokio::test]
async fn three_short_files_stay_classic_but_a_long_prefix_can_qualify_by_itself() {
    let (dir, worker) = site("echo $config['v'],$_GET['q'];");
    let root = dir.path();
    let script = root.join("index.php");
    std::fs::write(
        root.join("boot.php"),
        "<?php require __DIR__.'/config.php';",
    )
    .unwrap();
    for n in 1..=2 {
        assert_eq!(answer(&worker, root, n).await, format!("1{n}"));
        assert!(worker.fork_snapshot(&script).is_none());
    }
    let body = (1..=150)
        .map(|i| format!("define('PART_{i}',{i});"))
        .collect::<String>();
    let worker = Runtime::new().web_worker(0);
    std::fs::write(
        &script,
        format!("<?php {body} echo PART_150,':',$_GET['q'];"),
    )
    .unwrap();
    for n in 3..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("150:{n}"));
        drop(checkpoint(&worker, root));
    }
}

#[tokio::test]
async fn an_edit_before_publication_cannot_relabel_the_old_heap() {
    let (dir, worker) = site(
        r#"
        if ($_GET['q'] === '1') {
            file_put_contents(__DIR__.'/config.php', '<?php $config=["v"=>9];');
        }
        echo $config['v'], ':', $_GET['q'];
    "#,
    );
    let root = dir.path();
    assert_eq!(answer(&worker, root, 1).await, "1:1");
    assert!(worker.fork_snapshot(&root.join("index.php")).is_none());
    assert_eq!(answer(&worker, root, 2).await, "9:2");
}

fn includes_marker(worker: &WebWorker, root: &Path) -> bool {
    checkpoint(worker, root)
        .included_files()
        .iter()
        .any(|name| name.ends_with("/marker.php"))
}

#[tokio::test]
async fn metadata_reads_guard_both_absence_and_changes_in_kind() {
    for call in ["file_exists", "is_file", "is_dir", "is_readable"] {
        let (dir, worker) = site(&format!(
            r#"
            $answer={call}(__DIR__.'/flag') ? 'yes' : 'no';
            require __DIR__.'/marker.php';
            echo $answer,':',$_GET['q'];
        "#
        ));
        let root = dir.path();
        std::fs::write(root.join("marker.php"), "<?php").unwrap();
        let flag = root.join("flag");
        for (n, expected) in [
            (1, "no"),
            (2, "no"),
            (3, if call == "is_dir" { "no" } else { "yes" }),
            (4, if call == "is_file" { "no" } else { "yes" }),
            (5, "no"),
        ] {
            match n {
                3 => std::fs::write(&flag, "first").unwrap(),
                4 => {
                    std::fs::remove_file(&flag).unwrap();
                    std::fs::create_dir(&flag).unwrap();
                }
                5 => std::fs::rename(&flag, root.join("renamed")).unwrap(),
                _ => {}
            }
            assert_eq!(
                answer(&worker, root, n).await,
                format!("{expected}:{n}"),
                "{call}"
            );
            assert!(includes_marker(&worker, root), "{call}");
        }
    }
}

#[tokio::test]
async fn stat_and_mtime_results_are_bound_to_the_actual_file() {
    let (dir, worker) = site(
        r#"
        $f=__DIR__.'/data';
        $s=stat($f);
        $t=filemtime($f);
        require __DIR__.'/marker.php';
        echo $s['size'],':',$s[7],':',$t,':',$_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    let data = root.join("data");
    for n in 1..=3 {
        if n != 2 {
            std::fs::write(&data, vec![b'a'; n as usize]).unwrap();
            std::fs::File::open(&data)
                .unwrap()
                .set_modified(
                    std::time::UNIX_EPOCH
                        + std::time::Duration::from_secs(1_600_000_000 + u64::from(n)),
                )
                .unwrap();
        }
        let v = if n == 2 { 1 } else { n };
        assert_eq!(
            answer(&worker, root, n).await,
            format!("{v}:{v}:{}:{n}", 1_600_000_000 + v)
        );
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn realpath_keeps_the_native_cache_visible_after_a_clear() {
    let (dir, worker) = site(
        r#"
        $p=__DIR__.'/link';
        $resolved=realpath($p);
        require __DIR__.'/marker.php';
        $cached=realpath_cache_get();
        echo basename($resolved),':',basename($cached[$p]['realpath']),':',$_GET['q'];
        clearstatcache(true);
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    std::fs::write(root.join("one"), "one").unwrap();
    std::fs::hard_link(root.join("one"), root.join("two")).unwrap();
    let link = root.join("link");
    std::os::unix::fs::symlink("one", &link).unwrap();
    for n in 1..=4 {
        if n == 3 {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink("two", &link).unwrap();
        }
        let name = if n < 3 { "one" } else { "two" };
        assert_eq!(answer(&worker, root, n).await, format!("{name}:{name}:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn earlier_relative_include_candidates_must_stay_missing() {
    let (dir, worker) = site("require __DIR__.'/lib/load.php'; echo $setting,':',$_GET['q'];");
    let root = dir.path();
    std::fs::create_dir(root.join("lib")).unwrap();
    std::fs::write(
        root.join("lib/load.php"),
        "<?php require 'options.php'; require __DIR__.'/marker.php';",
    )
    .unwrap();
    std::fs::write(root.join("lib/marker.php"), "<?php").unwrap();
    std::fs::write(root.join("lib/options.php"), "<?php $setting='caller';").unwrap();
    for (n, expected) in [(1, "caller"), (2, "caller"), (3, "cwd"), (4, "caller")] {
        if n == 3 {
            std::fs::write(root.join("options.php"), "<?php $setting='cwd';").unwrap();
        }
        if n == 4 {
            std::fs::remove_file(root.join("options.php")).unwrap();
        }
        assert_eq!(answer(&worker, root, n).await, format!("{expected}:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn runtime_reads_do_not_hide_ini_writes_or_diagnostics() {
    let (dir, _) = site(
        r#"
        $start=ini_get('precision');
        $version=phpversion();
        $enabled=extension_loaded('json');
        require __DIR__.'/marker.php';
        ini_set('precision', '7');
        set_error_handler(function () { echo 'caught:'; });
        filemtime(__DIR__.'/missing');
        echo $start,':',ini_get('precision'),':',$_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    for precision in ["12", "15"] {
        let worker = Runtime::new()
            .with_startup_ini(vec![("precision".into(), precision.into())])
            .web_worker(0);
        for n in 1..=3 {
            assert_eq!(
                answer(&worker, root, n).await,
                format!("caught:{precision}:7:{n}")
            );
            assert!(includes_marker(&worker, root));
        }
    }
}

#[tokio::test]
async fn a_predicate_changed_in_the_suffix_is_not_published() {
    let (dir, worker) = site(
        r#"
        $value = file_exists(__DIR__.'/generated') ? 'present' : 'absent';
        if ($_GET['q'] === '1') file_put_contents(__DIR__.'/generated', 'new');
        echo $value,':',$_GET['q'];
    "#,
    );
    let root = dir.path();
    assert_eq!(answer(&worker, root, 1).await, "absent:1");
    assert!(worker.fork_snapshot(&root.join("index.php")).is_none());
    assert_eq!(answer(&worker, root, 2).await, "present:2");
}

#[tokio::test]
async fn a_missing_autoload_candidate_is_rechecked_before_resume() {
    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($class) {
            if (is_file($file = __DIR__.'/'.strtolower($class).'.php')) require $file;
        });
        $answer = class_exists('OptionalClass') ? 'yes' : 'no';
        require __DIR__.'/marker.php';
        echo $answer,':',$_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    let source = root.join("optionalclass.php");
    for (n, expected) in [(1, "no"), (2, "no"), (3, "yes"), (4, "yes"), (5, "no")] {
        if n == 3 {
            std::fs::write(&source, "<?php class OptionalClass {}").unwrap();
        }
        if n == 5 {
            std::fs::remove_file(&source).unwrap();
        }
        assert_eq!(answer(&worker, root, n).await, format!("{expected}:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn aliases_from_a_loader_share_static_storage_only_within_the_request() {
    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($class) { require __DIR__.'/type.php'; });
        class_alias('Original', 'AliasName');
        require __DIR__.'/marker.php';
        echo ++AliasName::$n,':',++Original::$n,':',$_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    let source = root.join("type.php");
    for n in 1..=4 {
        let start = if n < 3 { 0 } else { 5 };
        if n == 1 || n == 3 {
            std::fs::write(
                &source,
                format!("<?php class Original {{ public static $n = {start}; }}"),
            )
            .unwrap();
        }
        assert_eq!(
            answer(&worker, root, n).await,
            format!("{}:{}:{n}", start + 1, start + 2)
        );
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn small_prefixes_must_pay_for_repeated_realpath_lookups() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let script = root.join("index.php");
    let reads = "$p = realpath(__FILE__);".repeat(12);
    for (count, captured) in [(50, false), (500, true)] {
        let constants = (0..count)
            .map(|i| format!("define('PART_{i}',{i});"))
            .collect::<String>();
        std::fs::write(
            &script,
            format!("<?php {reads} {constants} echo basename($p),':',$_GET['q'];"),
        )
        .unwrap();
        let worker = Runtime::new().web_worker(0);
        for n in 1..=2 {
            assert_eq!(answer(&worker, root, n).await, format!("index.php:{n}"));
            assert_eq!(worker.fork_snapshot(&script).is_some(), captured);
        }
    }
}

#[tokio::test]
async fn checkpoint_includes_plain_counters_and_string_replacements() {
    let (dir, worker) = site(
        r#"
        class Counter {
            protected int $n = 2;
            function take() { return $this->n++; }
            function back() { return --$this->n; }
        }
        $counter = new Counter();
        $a = $counter->take();
        $b = $counter->back();
        $text = str_replace('a', 'c', 'aAb');
        $text = str_ireplace('a', 'd', $text);
        require __DIR__.'/proof.php';
        echo $_GET['q'], ':', $a, $b, $text, ':', $counter->take(), $counter->take();
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("proof.php"), "<?php class Proof {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("{n}:22cdb:23"));
        assert_eq!(checkpoint(&worker, root).included_files().len(), 9);
    }
}

#[tokio::test]
async fn checkpoint_copies_empty_lists_before_their_first_mutation() {
    let (dir, worker) = site(
        r#"
        $queue = new SplQueue();
        $stack = new SplStack();
        $list = new SplDoublyLinkedList();
        require __DIR__.'/proof.php';
        $n = $_GET['q'];
        $queue->enqueue($n);
        $stack->push($n);
        $list->push($n);
        echo count($queue), count($stack), count($list), ':', $queue->bottom(), $stack->top(), $list->top();
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("proof.php"), "<?php class Proof {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("111:{n}{n}{n}"));
        assert_eq!(checkpoint(&worker, root).included_files().len(), 9);
    }
}

#[tokio::test]
async fn implicit_callbacks_and_by_reference_replacements_remain_per_request() {
    for code in [
        r#"class Counter {
            function __get($key) { return (int) $_GET['q']; }
            function __set($key, $value) { echo $value; }
            function bump() { $this->n++; }
        }
        (new Counter())->bump();"#,
        r#"class Subject {
            function __toString() { return $_GET['q'].'x'; }
        }
        echo str_replace('x', '', new Subject()) + 1;"#,
        r#"$text = str_replace('a', 'b', 'a', $count); echo $count + $_GET['q'];"#,
    ] {
        let (dir, worker) = site(code);
        for n in 1..=4 {
            assert_eq!(answer(&worker, dir.path(), n).await, (n + 1).to_string());
        }
    }
}

#[tokio::test]
async fn dynamic_construction_rechecks_the_class_after_autoload() {
    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($name) { require __DIR__.'/type.php'; });
        $name = 'Loaded';
        $instance = new $name;
        $defaults = get_class_vars($name);
        require __DIR__.'/proof.php';
        echo $_GET['q'], ':', ++$defaults['n'], ':', ++$instance->n, ':', ++Loaded::$s;
    "#,
    );
    let root = dir.path();
    std::fs::write(
        root.join("type.php"),
        "<?php class Loaded { public int $n = 4; public static $s = 6; }",
    )
    .unwrap();
    std::fs::write(root.join("proof.php"), "<?php class Proof {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("{n}:5:5:7"));
        assert_eq!(checkpoint(&worker, root).included_files().len(), 10);
    }

    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($name) { $GLOBALS['found'] = $_GET['q']; require __DIR__.'/type.php'; });
        $name = 'Loaded';
        $instance = new $name;
        echo $GLOBALS['found'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("type.php"), "<?php class Loaded {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, n.to_string());
        assert_eq!(checkpoint(&worker, root).included_files().len(), 8);
    }
}

#[tokio::test]
async fn successful_assertions_allow_a_later_checkpoint() {
    let (dir, worker) = site(
        r#"
        assert(true);
        assert($config['v'] === 1, 'config');
        assert(true, null);
        $check = 'assert';
        $ok = $check(true);
        require __DIR__.'/marker.php';
        echo $ok, ':', $_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php class Marker {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("1:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn assertion_arguments_and_failures_stay_observable() {
    for code in [
        r#"try { assert(false, 'no'); }
           catch (AssertionError $e) { echo $_GET['q']; }"#,
        r#"class Description {
               function __toString() { echo $_GET['q']; return 'ok'; }
           }
           assert(true, new Description());"#,
        r#"assert($_GET['q'] !== ''); echo $_GET['q'];"#,
    ] {
        let (dir, worker) = site(&format!("{code} require __DIR__.'/marker.php';"));
        let root = dir.path();
        std::fs::write(root.join("marker.php"), "<?php class Marker {}").unwrap();
        for n in 1..=4 {
            assert_eq!(answer(&worker, root, n).await, n.to_string());
            assert!(!includes_marker(&worker, root));
        }
    }
}

#[tokio::test]
async fn disabled_assertions_skip_argument_side_effects() {
    let (dir, _) = site(
        r#"
        $called = 0;
        assert(++$called);
        require __DIR__.'/marker.php';
        echo $called, ':', $_GET['q'];
    "#,
    );
    let worker = Runtime::new()
        .with_startup_ini(vec![("zend.assertions".into(), "0".into())])
        .web_worker(0);
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php class Marker {}").unwrap();
    for n in 1..=3 {
        assert_eq!(answer(&worker, root, n).await, format!("0:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

#[tokio::test]
async fn autoload_fallback_keeps_only_the_dependencies_before_construction() {
    let (dir, worker) = site(
        r#"
        $before = file_exists(__DIR__.'/before') ? 'yes' : 'no';
        spl_autoload_register(function($class) { require __DIR__.'/type.php'; });
        $name = 'Loaded';
        $obj = new $name;
        echo $before, ':', $GLOBALS['found'];
    "#,
    );
    let root = dir.path();
    std::fs::write(
        root.join("type.php"),
        r#"<?php
        class Loaded {}
        $after = file_exists(__DIR__.'/after') ? 'yes' : 'no';
        $GLOBALS['found'] = $after.':'.$_GET['q'];
        file_put_contents(__DIR__.'/after', 'X', FILE_APPEND);
        "#,
    )
    .unwrap();
    for (n, expected) in [(1, "no:no:1"), (2, "no:yes:2"), (3, "yes:yes:3")] {
        if n == 3 {
            std::fs::write(root.join("before"), "new").unwrap();
            assert!(worker.fork_snapshot(&root.join("index.php")).is_none());
        }
        assert_eq!(answer(&worker, root, n).await, expected);
        assert_eq!(checkpoint(&worker, root).included_files().len(), 8);
    }
    assert_eq!(std::fs::read(root.join("after")).unwrap(), b"XXX");
}

#[tokio::test]
async fn spl_iterator_and_caught_exception_keep_an_earlier_checkpoint() {
    for code in [
        r#"$q = new SplQueue();
           $q[] = 'v';
           foreach ($q as $value) { echo $value, $_GET['q']; }"#,
        r#"$q = new SplQueue();
           try { $v = $q[0]; }
           catch (OutOfRangeException $e) { $v = 'v'; }
           echo $v, $_GET['q'];"#,
    ] {
        let (dir, worker) = site(code);
        let root = dir.path();
        for n in 1..=4 {
            assert_eq!(answer(&worker, root, n).await, format!("v{n}"));
            // The first request ends in the middle of `$q[0]`, and the
            // second one takes the copy before it.
            if n > 1 {
                assert_eq!(checkpoint(&worker, root).included_files().len(), 8);
            }
        }
    }
}

#[tokio::test]
async fn dynamic_instanceof_uses_linked_classes_without_autoload() {
    let (dir, worker) = site(
        r#"
        spl_autoload_register(function($class) { echo 'unexpected'; });
        $value = new Part1();
        $name = 'Part1';
        $missing = 'Absent';
        $same = $value instanceof $name;
        if (!($value instanceof $value)) echo 'wrong class';
        if ($value instanceof $missing) echo 'missing';
        require __DIR__.'/marker.php';
        echo $same, ':', $_GET['q'];
    "#,
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php class Marker {}").unwrap();
    for n in 1..=4 {
        assert_eq!(answer(&worker, root, n).await, format!("1:{n}"));
        assert!(includes_marker(&worker, root));
    }
}

/// Each of these says at its registration that every request gets the same
/// from it (`DependsOn`), so the checkpoint can come after the call.
#[tokio::test]
async fn a_checkpoint_comes_after_calls_that_depend_on_their_arguments() {
    let calls = [
        "getcwd()",
        "rtrim(' a ')",
        "in_array('b', ['a', 'b'])",
        "array_keys(['a' => 1])",
        "array_merge([1], [2])",
        "dirname('/a/b')",
        "basename('/a/b')",
        "strtr('abc', 'a', 'b')",
        "strpos('abc', 'c')",
        "strrpos('abc', 'c')",
        "substr('abc', 1)",
        "str_contains('abc', 'b')",
        "str_starts_with('abc', 'a')",
        "str_ends_with('abc', 'c')",
        "trim(' a ')",
        "ltrim(' a ')",
        "strlen('abc')",
        "strtolower('ABC')",
        "version_compare('8.5', '8.4')",
        "extension_loaded('pcre')",
        "array_replace_recursive(['a' => [1]], ['a' => [2]])",
    ];
    for call in calls {
        let name = call.split('(').next().unwrap();
        let arguments = &call[name.len()..];
        let (dir, worker) = site(&format!(
            "$first = {call}; $name = '{name}'; $second = $name{arguments}; require __DIR__.'/after.php';
             microtime(); echo $first === $second ? 'same' : 'differs', $_GET['q'];"
        ));
        let root = dir.path();
        std::fs::write(root.join("after.php"), "<?php").unwrap();
        assert_eq!(answer(&worker, root, 1).await, "same1", "{call}");
        let files = checkpoint(&worker, root).included_files();
        assert!(files.iter().any(|f| f.ends_with("after.php")), "{call}");
        assert_eq!(answer(&worker, root, 2).await, "same2", "{call}");
    }
}

#[tokio::test]
async fn a_shared_class_keeps_the_parent_it_was_linked_with() {
    // Linking `Base` raises a deprecation, so each request links it itself.
    let (dir, worker) = site(
        r#"
        $warnings = 0;
        set_error_handler(function () use (&$warnings) { $warnings++; return true; });
        require __DIR__."/base{$_GET['q']}.php";
        require __DIR__.'/child.php';
        echo (new Child)->tell(), '|', get_parent_class('Child')::KIND, '|', $warnings;
    "#,
    );
    let root = dir.path();
    std::fs::write(
        root.join("base1.php"),
        "<?php trait Tells { function tell() { return 'trait'; } }
        class Base implements Countable { use Tells; const KIND = 'one'; function count() {} }",
    )
    .unwrap();
    std::fs::write(
        root.join("base2.php"),
        "<?php class Base implements Countable { const KIND = 'two'; function count() {}
        function tell() { return 'own'; } }",
    )
    .unwrap();
    std::fs::write(root.join("child.php"), "<?php class Child extends Base {}").unwrap();
    for n in [1, 1, 2, 2, 1, 2, 1, 1] {
        let expected = ["trait|one|1", "own|two|1"][n as usize - 1];
        assert_eq!(answer(&worker, root, n).await, expected);
    }
    drop(checkpoint(&worker, root));
}

/// Functions read each request's own superglobals, also between requests
/// that change theirs while others wait.
#[tokio::test]
async fn functions_of_a_fork_read_their_own_superglobals() {
    let (dir, worker) = site(
        r#"
        function own() { return $_SERVER['HTTP_X_ID'] . $_GET['q'] . ($_COOKIE['n'] ?? '-') . ($GLOBALS['mine'] ?? '-'); }
        function has($key) { return array_key_exists($key, $_POST) . isset($_REQUEST[$key]) . count($_POST); }
        function change($n) { $_SERVER['HTTP_X_ID'] = "s$n"; $_GET = ['q' => "g$n"]; unset($_COOKIE['n']); $GLOBALS['mine'] = "m$n"; }
        $before = own() . has('p');
        change($_GET['q']);
        usleep(1000);
        echo $before, ':', own(), ':', $config['v'];
    "#,
    );
    let root = dir.path();
    let verify = async |n| {
        let got = answer(&worker, root, n).await;
        assert_eq!(got, format!("{n}{n}{n}-111:s{n}g{n}-m{n}:1"));
    };
    verify(1).await;
    drop(checkpoint(&worker, root));
    futures_util::future::join_all((2..34).map(verify)).await;
}

/// A loop that would be observed for a long time, as it does the same in
/// every request, and an answer that is the request's own.
const LONG_LOOP: &str = "$sum = 0; for ($i = 0; $i < 3000; $i++) { $sum += $i % 7; }
     echo $sum, ' ', $_GET['q'];";

fn loop_answer(n: u32) -> String {
    format!("{} {n}", (0..3000).map(|i| i % 7).sum::<u32>())
}

/// Each script keeps its checkpoint while others are requested in between.
#[tokio::test]
async fn scripts_in_turn_are_observed_once_each() {
    let (dir, worker) = site(LONG_LOOP);
    let root = dir.path();
    let code = std::fs::read_to_string(root.join("index.php")).unwrap();
    std::fs::write(root.join("other.php"), format!("{code} echo ' other';")).unwrap();
    for n in 1..=20 {
        assert_eq!(answer(&worker, root, n).await, loop_answer(n));
        let other = answer_of(&worker, root, "other.php", n).await;
        assert_eq!(other, format!("{} other", loop_answer(n)));
    }
    assert_eq!(worker.observed_requests(), 2);
    for script in ["index.php", "other.php"] {
        assert!(
            worker.fork_snapshot(&root.join(script)).is_some(),
            "{script}"
        );
    }
}

/// With more scripts in turn than a worker keeps checkpoints of, and than it
/// remembers, they are not observed again and again either.
#[tokio::test]
async fn too_many_scripts_in_turn_are_observed_less_and_less() {
    for (scripts, rounds, most) in [(20, 30, 20 * 6), (100, 4, 100)] {
        let (dir, worker) = site(LONG_LOOP);
        let root = dir.path();
        let code = std::fs::read_to_string(root.join("index.php")).unwrap();
        for script in 0..scripts {
            std::fs::write(root.join(format!("s{script}.php")), &code).unwrap();
        }
        for n in 1..=rounds {
            for script in 0..scripts {
                let got = answer_of(&worker, root, &format!("s{script}.php"), n).await;
                assert_eq!(got, loop_answer(n));
            }
        }
        let observed = worker.observed_requests();
        assert!(observed <= most, "{scripts} scripts: {observed}");
    }
}

/// A file that the script asks for comes and goes: the checkpoint is never
/// right for the next request. The first losses are tried again at once: they
/// can be edits.
#[tokio::test]
async fn a_checkpoint_that_is_always_lost_is_made_less_and_less_often() {
    let (dir, worker) = site(&format!(
        "$there = file_exists(__DIR__.'/flag'); {LONG_LOOP} echo json_encode($there);"
    ));
    let root = dir.path();
    let mut observed = Vec::new();
    for n in 1..=100 {
        if n % 2 == 0 {
            std::fs::write(root.join("flag"), "").unwrap();
        } else {
            let _ = std::fs::remove_file(root.join("flag"));
        }
        let before = worker.observed_requests();
        let answer = answer(&worker, root, n).await;
        assert_eq!(answer, format!("{}{}", loop_answer(n), n % 2 == 0));
        if worker.observed_requests() != before {
            observed.push(n);
        }
    }
    assert_eq!(observed, [1, 2, 3, 4, 6, 10, 18, 34, 66]);
    // Now the file stays, and the script gets its checkpoint after all.
    for n in 101..=300 {
        answer(&worker, root, n).await;
    }
    assert!(worker.fork_snapshot(&root.join("index.php")).is_some());
}

/// The observation of a long loop ends in the middle of it. A request goes on
/// from there, in the interpreter or in compiled code.
#[tokio::test]
async fn a_checkpoint_in_the_middle_of_a_loop_goes_on_with_it() {
    let (dir, worker) = site(
        "$list = []; $sum = 0;
         for ($i = 0; $i < 60000; $i++) { $sum += $i % 7; if ($i % 20000 === 7) { $list[] = [$i, $sum]; } }
         foreach ($list as $key => $pair) { $list[$key][] = $_GET['q']; }
         echo $i, ' ', $sum, ' ', json_encode($list);",
    );
    let root = dir.path();
    let sum = |rounds: u32| (0..rounds).map(|i| i % 7).sum::<u32>();
    for n in 1..=5 {
        let list: Vec<String> = [7, 20007, 40007]
            .map(|i| format!("[{i},{},\"{n}\"]", sum(i + 1)))
            .into();
        let expected = format!("60000 {} [{}]", sum(60000), list.join(","));
        assert_eq!(answer(&worker, root, n).await, expected);
    }
    assert_eq!(worker.observed_requests(), 1);
    assert!(worker.fork_snapshot(&root.join("index.php")).is_some());
}

/// An array that holds itself is freed with the request that started from the
/// checkpoint, and with the checkpoint.
#[tokio::test]
async fn arrays_that_hold_themselves_end_with_their_request() {
    let (dir, worker) = site(
        "(function () { global $d; $d = ['list' => [1, 2]]; $d['self'] = &$d; })();
         require __DIR__.'/marker.php'; echo count($GLOBALS['d']['self']['self']), $_GET['q'];",
    );
    let root = dir.path();
    std::fs::write(root.join("marker.php"), "<?php").unwrap();
    assert_eq!(answer(&worker, root, 1).await, "21");
    assert_eq!(answer(&worker, root, 2).await, "22");
    assert!(includes_marker(&worker, root));
    let fork = checkpoint(&worker, root);
    let Some(phera_value::Value::Array(array)) = fork.global("d") else {
        panic!("no array in the checkpoint");
    };
    let held = phera_value::Shared::downgrade(&array);
    drop(array);
    assert_ne!(held.strong_count(), 0);
    drop(fork);
    assert_eq!(held.strong_count(), 0);
}
