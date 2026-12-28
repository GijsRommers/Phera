//! A classic request learns only the work it can skip on the next visit.
#![cfg(unix)]
use phera_runtime::{HttpRequest, Runtime, WebWorker};
use std::path::Path;

fn site(code: &str) -> (tempfile::TempDir, WebWorker) {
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
    (dir, Runtime::new().web_worker(0))
}

async fn answer(worker: &WebWorker, root: &Path, n: u32) -> String {
    let response = worker
        .handle_request(
            &root.join("index.php"),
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
