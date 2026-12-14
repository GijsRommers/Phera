//! End-to-end PHP 8.5 parity and CHA invalidation tests for Stage 7A
//! (Whole-Program CHA Devirtualizer, Cross-File Bytecode Inliner & Post-Inline
//! Constant Folder).
//!
//! Every test builds a real multi-file project with Composer classmap preload
//! so `Runtime::preload_composer` runs `whole_program::optimize_world`, then
//! executes through the web runtime (verifying both inlined fast paths and
//! dynamic invalidation / bailout paths) and asserts exact parity with PHP 8.5.

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::{HttpRequest, Runtime};

fn make_request(target: &str) -> HttpRequest {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let address: SocketAddr = "127.0.0.1:8080".parse().expect("address");
    HttpRequest {
        method: "GET".to_string(),
        target: target.to_string(),
        path: path.to_string(),
        query: query.to_string(),
        protocol: "HTTP/1.1".to_string(),
        headers: vec![("Host".to_string(), b"example.test:8080".to_vec())],
        body: Vec::new(),
        remote_addr: "203.0.113.9:51000".parse().expect("address"),
        local_addr: address,
        https: false,
    }
}

fn php_oracle(entry: &Path) -> Option<String> {
    let php = find_php()?;
    if !php_version_id().is_some_and(|id| (80500..80600).contains(&id)) {
        return None;
    }
    let output = Command::new(php)
        .arg("-n")
        .arg(entry)
        .output()
        .expect("run PHP 8.5");
    assert!(output.status.success(), "PHP failed: {output:?}");
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

struct MultiFileProject {
    root: PathBuf,
}

impl MultiFileProject {
    fn new(
        name: &str,
        files: &[(&str, &str)],
        classmap: &[(&str, &str)],
        autoload_files: &[&str],
    ) -> Self {
        let root = std::env::temp_dir().join(format!(
            "phera-stage7a-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.subsec_nanos())
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("vendor/composer")).expect("composer dir");
        for (rel, body) in files {
            let full = root.join(rel);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).expect("parent dir");
            }
            std::fs::write(&full, body).expect("write php");
        }
        let mut cm = String::from("<?php\n$baseDir = dirname(__DIR__, 2);\nreturn array(\n");
        for (class, rel) in classmap {
            let escaped = class.replace('\\', "\\\\");
            cm.push_str(&format!("    '{escaped}' => $baseDir . '/{rel}',\n"));
        }
        cm.push_str(");\n");
        std::fs::write(root.join("vendor/composer/autoload_classmap.php"), cm)
            .expect("write classmap");

        let mut af = String::from("<?php\n$baseDir = dirname(__DIR__, 2);\nreturn array(\n");
        for (i, rel) in autoload_files.iter().enumerate() {
            af.push_str(&format!("    'f{i}' => $baseDir . '/{rel}',\n"));
        }
        af.push_str(");\n");
        std::fs::write(root.join("vendor/composer/autoload_files.php"), af)
            .expect("write autoload_files");

        Self { root }
    }

    fn run_preloaded(&self, entry_rel: &str) -> String {
        let rt = Runtime::new();
        let summary = rt.preload_composer(&self.root).expect("preload");
        assert!(summary.compiled > 0, "expected preloaded files");
        let entry = self.root.join(entry_rel);
        let req = make_request("/index.php");
        let tokio_rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio");
        let resp = tokio_rt.block_on(rt.handle_request(&entry, &self.root, req));
        String::from_utf8_lossy(&resp.body).into_owned()
    }

    fn assert_matches_php(&self, entry_rel: &str, expected: &str) {
        let actual = self.run_preloaded(entry_rel);
        assert_eq!(actual, expected, "preloaded Phera output mismatch");
        if let Some(php_out) = php_oracle(&self.root.join(entry_rel)) {
            assert_eq!(actual, php_out, "Phera output differs from PHP 8.5 oracle");
        }
    }
}

impl Drop for MultiFileProject {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn cha_invalidation_on_eval_subclass_override() {
    let proj = MultiFileProject::new(
        "eval-override",
        &[
            (
                "src/Base.php",
                r#"<?php
class BaseModel {
    protected string $primaryKey = 'id';
    public bool $incrementing = true;
    public function getKeyName(): string { return $this->primaryKey; }
    public function getIncrementing(): bool { return $this->incrementing; }
    public function summary(): string {
        return $this->getKeyName() . ':' . ($this->getIncrementing() ? 'inc' : 'noinc');
    }
}
"#,
            ),
            (
                "src/Child.php",
                r#"<?php
class UserModel extends BaseModel {
    protected string $primaryKey = 'user_id';
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Base.php';
require __DIR__ . '/src/Child.php';
$u = new UserModel();
echo $u->summary(), "\n";
eval('class DynamicOverride extends BaseModel { public function getKeyName(): string { return "uuid"; } public function getIncrementing(): bool { return false; } }');
$d = new DynamicOverride();
echo $d->summary(), "\n";
echo $u->summary(), "\n";
"#,
            ),
        ],
        &[
            ("BaseModel", "src/Base.php"),
            ("UserModel", "src/Child.php"),
        ],
        &[],
    );
    proj.assert_matches_php("index.php", "user_id:inc\nuuid:noinc\nuser_id:inc\n");
}

#[test]
fn private_and_protected_property_visibility_across_inheritance() {
    let proj = MultiFileProject::new(
        "visibility",
        &[
            (
                "src/ParentCls.php",
                r#"<?php
class ParentCls {
    private string $secret = 'parent_secret';
    protected string $shared = 'parent_shared';
    public function getSecret(): string { return $this->secret; }
    public function getShared(): string { return $this->shared; }
}
"#,
            ),
            (
                "src/ChildCls.php",
                r#"<?php
class ChildCls extends ParentCls {
    private string $secret = 'child_secret';
    protected string $shared = 'child_shared';
    public function reveal(): string {
        return $this->getSecret() . '|' . $this->secret . '|' . $this->getShared();
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/ParentCls.php';
require __DIR__ . '/src/ChildCls.php';
$c = new ChildCls();
echo $c->reveal(), "\n";
"#,
            ),
        ],
        &[
            ("ParentCls", "src/ParentCls.php"),
            ("ChildCls", "src/ChildCls.php"),
        ],
        &[],
    );
    proj.assert_matches_php("index.php", "parent_secret|child_secret|child_shared\n");
}

#[test]
fn late_static_binding_and_explicit_static_calls_preserved() {
    let proj = MultiFileProject::new(
        "lsb",
        &[
            (
                "src/Root.php",
                r#"<?php
class Root {
    protected static array $cache = ['Root' => 'root_val', 'Leaf' => 'leaf_val'];
    protected static function lookup(): string {
        return static::$cache[static::class];
    }
    public static function explicitSelf(): string {
        return Root::lookup();
    }
    public static function forwarded(): string {
        return static::lookup();
    }
}
"#,
            ),
            (
                "src/Leaf.php",
                r#"<?php
class Leaf extends Root {
    public function fromInstance(): string {
        return static::lookup() . '|' . self::lookup() . '|' . Root::explicitSelf();
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Root.php';
require __DIR__ . '/src/Leaf.php';
$l = new Leaf();
echo Root::forwarded(), '|', Leaf::forwarded(), '|', $l->fromInstance(), "\n";
"#,
            ),
        ],
        &[("Root", "src/Root.php"), ("Leaf", "src/Leaf.php")],
        &[],
    );
    proj.assert_matches_php(
        "index.php",
        "root_val|leaf_val|leaf_val|leaf_val|root_val\n",
    );
}

#[test]
fn backtrace_type_error_coercion_and_unset_property_parity() {
    let proj = MultiFileProject::new(
        "errors-traces",
        &[
            (
                "src/Helper.php",
                r#"<?php
class Helper {
    public string $val = 'ok';
    public function __get(string $name): mixed {
        return 'magic:' . $name . ':' . debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS)[1]['function'];
    }
    public function readVal(): string {
        return $this->val;
    }
    public function typedStr(string $s): string {
        return $s;
    }
    public function callerRead(): string {
        return $this->readVal();
    }
    public function callerTyped(mixed $x): string {
        return $this->typedStr($x);
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Helper.php';
$h = new Helper();
echo $h->callerRead(), "\n";
echo $h->callerTyped('hello'), "\n";
echo $h->callerTyped(123), "\n";
try {
    $h->callerTyped([]);
} catch (TypeError $e) {
    $trace = $e->getTrace();
    echo "caught:", $trace[0]['function'], "->", $trace[1]['function'], "\n";
}
unset($h->val);
echo $h->callerRead(), "\n";
"#,
            ),
        ],
        &[("Helper", "src/Helper.php")],
        &[],
    );
    proj.assert_matches_php(
        "index.php",
        "ok\nhello\n123\ncaught:typedStr->callerTyped\nmagic:val:readVal\n",
    );
}

#[test]
fn magic_get_constant_folding_dynamic_prop_shadowing_and_readonly_static() {
    let proj = MultiFileProject::new(
        "magic-get-fold",
        &[
            (
                "src/Unit.php",
                r#"<?php
enum UnitEnumTest: string {
    case Year = 'year';
    case Month = 'month';
    public static function toName(self|string $u): string {
        return $u instanceof self ? $u->value : $u;
    }
}
"#,
            ),
            (
                "src/DateLike.php",
                r#"<?php
#[AllowDynamicProperties]
class DateLike {
    private array $parts = ['Y' => '2026', 'n' => '12'];
    public function __get(string $name): mixed {
        return $this->get($name);
    }
    public function get(UnitEnumTest|string $name): mixed {
        static $formats = ['year' => 'Y', 'month' => 'n'];
        $name = UnitEnumTest::toName($name);
        if (isset($formats[$name])) {
            return (int) $this->parts[$formats[$name]];
        }
        return 'other:' . $name;
    }
    public function formatYearAndDyn(string $u): string {
        return $this->year . ':' . $this->$u;
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Unit.php';
require __DIR__ . '/src/DateLike.php';
$d = new DateLike();
echo $d->formatYearAndDyn('month'), "\n";
echo $d->formatYearAndDyn('unknown'), "\n";
echo $d->get(UnitEnumTest::Year), "\n";
// Dynamic property shadows __get!
$d->year = 9999;
echo $d->formatYearAndDyn('month'), "\n";
"#,
            ),
        ],
        &[
            ("UnitEnumTest", "src/Unit.php"),
            ("DateLike", "src/DateLike.php"),
        ],
        &[],
    );
    proj.assert_matches_php("index.php", "2026:12\n2026:other:unknown\n2026\n9999:12\n");
}

#[test]
fn namespaced_builtin_guard_invalidated_by_eval_override() {
    let proj = MultiFileProject::new(
        "ns-builtin-eval",
        &[
            (
                "src/NsHelper.php",
                r#"<?php
namespace MyNs;
class Checker {
    public function check(mixed $v): string {
        return is_string($v) ? 'str' : 'not';
    }
    public function checkAfter(mixed $v): string {
        return is_string($v) ? 'str' : 'not';
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/NsHelper.php';
$c = new \MyNs\Checker();
echo $c->check('abc'), '|', $c->check(42), "\n";
eval('namespace MyNs; function is_string($x): bool { return false; }');
// A fresh call site (`checkAfter`) invoked after the namespaced function is declared
// MUST observe `\MyNs\is_string` even though `NsHelper.php` was preloaded before `eval`.
echo $c->checkAfter('abc'), "\n";
"#,
            ),
        ],
        &[("MyNs\\Checker", "src/NsHelper.php")],
        &[],
    );
    proj.assert_matches_php("index.php", "str|not\nnot\n");
}

#[test]
fn free_function_inlining_and_undefined_function_error_preserved() {
    let proj = MultiFileProject::new(
        "free-fn",
        &[
            (
                "src/helpers.php",
                r#"<?php
function unwrap_val(mixed $v): mixed {
    return $v instanceof \BackedEnum ? $v->value : $v;
}
"#,
            ),
            (
                "src/Caller.php",
                r#"<?php
class FreeCaller {
    public function run(mixed $v): mixed {
        return unwrap_val($v);
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Caller.php';
$c = new FreeCaller();
try {
    $c->run('x');
    echo "UNEXPECTED\n";
} catch (Error $e) {
    echo "undef_ok\n";
}
require __DIR__ . '/src/helpers.php';
echo $c->run('hello'), '|', $c->run(42), "\n";
"#,
            ),
        ],
        &[("FreeCaller", "src/Caller.php")],
        &["src/helpers.php"],
    );
    proj.assert_matches_php("index.php", "undef_ok\nhello|42\n");
}

#[test]
fn destructors_func_get_args_and_mutable_statics_preserved() {
    let proj = MultiFileProject::new(
        "destruct-fga",
        &[
            (
                "src/Tracker.php",
                r#"<?php
class Guarded {
    public static array $log = [];
    public function __construct(public string $tag) {}
    public function __destruct() { self::$log[] = 'drop:' . $this->tag; }
}
class Ops {
    public function makeTemp(string $t): string {
        $g = new Guarded($t);
        return $g->tag;
    }
    public function variadicLike($a): array {
        return func_get_args();
    }
    public function counter(): int {
        static $n = 0;
        $n++;
        return $n;
    }
    public function runAll(): string {
        $a = $this->makeTemp('t1');
        Guarded::$log[] = 'after:' . $a;
        $args = $this->variadicLike(1, 2, 3);
        return implode(',', Guarded::$log) . '|' . count($args) . '|' . $this->counter() . ':' . $this->counter();
    }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Tracker.php';
$o = new Ops();
echo $o->runAll(), "\n";
"#,
            ),
        ],
        &[("Guarded", "src/Tracker.php"), ("Ops", "src/Tracker.php")],
        &[],
    );
    proj.assert_matches_php("index.php", "drop:t1,after:t1|3|1:2\n");
}

#[test]
fn optimize_world_stats_and_aot_roundtrip() {
    let mut u1 = phera_compiler::compile(
        r#"<?php
class A {
    protected string $k = 'id';
    public function getK(): string { return $this->k; }
    public function useK(): string { return $this->getK(); }
    public function choose(string $name): bool { return $name === 'id'; }
    public function keyIsId(): bool { return $this->choose('id'); }
}
"#,
        "a.php",
    )
    .expect("compile");
    u1.source_hash = Some(phera_aot::blake2b_128(b"a"));

    let original = u1.clone();
    let mut units = vec![u1];
    let stats = phera_compiler::whole_program::optimize_world_deterministic(
        &mut units,
        &BTreeSet::new(),
        &BTreeSet::new(),
    );
    assert!(
        stats.sites_inlined >= 1,
        "expected at least 1 inlined site, got {stats:?}"
    );
    assert_eq!(units[0].cha_world, 1);
    assert!(stats.constants_folded > 0);
    for (before, after) in original.functions.iter().zip(&units[0].functions) {
        assert_eq!(before.registers, after.registers);
        if before.name.ends_with("useK") {
            assert_eq!(before, after);
        }
        for inst in after.instructions.iter() {
            if let phera_bytecode::Instruction::GuardCha { fallback, .. } = inst {
                assert!(matches!(
                    after.instructions[fallback.index()],
                    phera_bytecode::Instruction::CallMethod { .. }
                ));
            }
        }
    }

    // Verify AOT wire codec & validator accept the optimized unit cleanly!
    let input = phera_aot::ImageInput {
        manifest: phera_aot::ImageManifest {
            project_root: "/tmp".into(),
            mode: phera_bytecode::facts::BuildMode::Hybrid,
            has_web: true,
            has_cli: false,
            framework: None,
            entries: vec!["a.php".into()],
            allow: Vec::new(),
            include_globs: Vec::new(),
            exclude_globs: Vec::new(),
            include_dev: false,
        },
        runtime_abi_hash: [0u8; 16],
        files: vec![phera_aot::ImageFileEntry {
            relative_path: "a.php".into(),
            canonical_path: "/tmp/a.php".into(),
            unit_web: Some(0),
            unit_cli: None,
            source_len: 1,
            source_hash: phera_aot::blake2b_128(b"a"),
            flags: phera_aot::FileFlags::ENTRY,
        }],
        units: vec![std::sync::Arc::new(units[0].clone())],
        program_facts: Some(phera_bytecode::facts::ProgramFacts::default()),
        classmap: Vec::new(),
        audit: phera_bytecode::facts::DynamicAudit::default(),
    };
    let encoded = phera_aot::encode_image(&input).expect("encode");
    let decoded = phera_aot::AotImage::from_bytes(encoded.into(), Some([0u8; 16])).expect("decode");
    let verified = decoded.verify_all_units().expect("verify");
    assert_eq!(verified, 1);
    let roundtripped = decoded.load_unit(0).expect("load");
    assert_eq!(roundtripped.cha_world, 1);
}

#[test]
fn cha_invalidation_on_class_alias() {
    let proj = MultiFileProject::new(
        "class-alias",
        &[
            (
                "src/Original.php",
                r#"<?php
class OrigBase {
    public function label(): string { return 'orig'; }
    public function run(): string { return $this->label(); }
}
"#,
            ),
            (
                "src/Alt.php",
                r#"<?php
class AltBase extends OrigBase {
    public function label(): string { return 'alt'; }
}
"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__ . '/src/Original.php';
$o = new OrigBase();
echo $o->run(), "\n";
class_alias('OrigBase', 'AliasedOrig');
eval('class DynamicViaAlias extends AliasedOrig { public function label(): string { return "via_alias"; } }');
$d = new DynamicViaAlias();
echo $d->run(), "\n";
"#,
            ),
        ],
        &[("OrigBase", "src/Original.php")],
        &[],
    );
    proj.assert_matches_php("index.php", "orig\nvia_alias\n");
}

#[test]
fn guarded_literal_call_survives_eval_and_autoload() {
    let source = r#"<?php
class Check {
    public function accepts(string $s): bool { return $s === 'yes'; }
    public function run(): string { return $this->accepts('yes') ? 'Y' : 'N'; }
}
"#;
    let mut units = [phera_compiler::compile(source, "Check.php").unwrap()];
    let stats = phera_compiler::whole_program::optimize_world(
        &mut units,
        &BTreeSet::new(),
        &BTreeSet::new(),
    );
    assert_eq!(stats.sites_inlined, 1);
    let proj = MultiFileProject::new(
        "late",
        &[
            ("Check.php", source),
            (
                "Late.php",
                r#"<?php class Late extends Check {
            public function accepts(string $s): bool { return false; }
        }"#,
            ),
            (
                "index.php",
                r#"<?php
require __DIR__.'/Check.php';
echo (new Check)->run();
spl_autoload_register(function($class){ require __DIR__.'/Late.php'; });
echo (new Late)->run();
eval('class Other extends Check {public function accepts(string $s):bool{return false;}}');
echo (new Other)->run();
"#,
            ),
        ],
        &[("Check", "Check.php")],
        &[],
    );
    proj.assert_matches_php("index.php", "YNN");
}

#[test]
fn conditional_cross_file_guard_preserves_null_object_and_reference_paths() {
    let helper = r#"<?php
if (!function_exists('unwrap')) {
    function unwrap($v, $fallback = null) {
        return match (true) {
            $v instanceof stdClass => $v->name,
            default => $v ?? strtoupper('missing')
        };
    }
}
"#;
    let caller = r#"<?php
class Caller {
    public function run($v) { return unwrap($v); }
}
"#;
    let mut units = [
        phera_compiler::compile(helper, "helper.php").unwrap(),
        phera_compiler::compile(caller, "caller.php").unwrap(),
    ];
    let stats = phera_compiler::whole_program::optimize_world(
        &mut units,
        &BTreeSet::new(),
        &BTreeSet::new(),
    );
    assert_eq!(
        stats.sites_inlined, 1,
        "{:?}",
        units[0].functions[0].instructions
    );
    let proj = MultiFileProject::new(
        "conditional",
        &[
            ("helper.php", helper),
            ("caller.php", caller),
            (
                "index.php",
                r#"<?php
require __DIR__.'/caller.php';
$c=new Caller;
try { $c->run('x'); } catch (Error $e) { echo 'undefined|'; }
require __DIR__.'/helper.php';
echo $c->run('scalar'),'|',$c->run(null),'|',$c->run((object)['name'=>'object']);
$v=['a']; $alias=&$v; $copy=$c->run($alias); $copy[0]='b';
echo '|',$v[0],$copy[0];
"#,
            ),
        ],
        &[("Caller", "caller.php")],
        &["helper.php"],
    );
    proj.assert_matches_php("index.php", "undefined|scalar|MISSING|object|ab");
}
