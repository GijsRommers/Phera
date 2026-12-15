//! Offline deterministic installation checks with project-local archives.
//!
//! Run `cargo test -p phera-packages --test locked_install`; no registry is contacted.

use phera_packages::{Options, dump_autoload, install};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

fn project() -> TempDir {
    tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap()
}

fn archive(directory: &Path, name: &str, files: &[(&str, &str)]) -> Value {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, contents) in files {
        writer
            .start_file(format!("release/{name}"), SimpleFileOptions::default())
            .unwrap();
        writer.write_all(contents.as_bytes()).unwrap();
    }
    let bytes = writer.finish().unwrap().into_inner();
    let filename = format!("{}.zip", name.replace('/', "-"));
    fs::write(directory.join(&filename), &bytes).unwrap();
    json!({"name": name, "version": "1.0.0", "type": "library",
        "dist": {"type": "zip", "url": format!("file://{}", directory.join(filename).display()),
        "shasum": base16ct::lower::encode_string(&Sha1::digest(&bytes)), "reference": "fixture"}})
}

fn php(directory: &Path, code: &str) -> String {
    let binary = std::env::var_os("PHERA_PHP").unwrap_or_else(|| {
        if Path::new("/opt/homebrew/bin/php").exists() {
            "/opt/homebrew/bin/php".into()
        } else {
            "php".into()
        }
    });
    let result = Command::new(binary)
        .args(["-n", "-r", code])
        .current_dir(directory)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn installs_relocatable_composer_autoloader_and_protects_store() {
    let directory = project();
    let root = directory.path();
    let mut dependency = archive(
        root,
        "acme/base",
        &[
            ("src/Thing.php", "<?php namespace Acme; class Thing {}"),
            ("more/Extra.inc", "<?php namespace Acme; class Extra {}"),
            ("more/Another.hh", "<?php namespace Acme; class Another {}"),
            ("more/Skip.inc", "<?php namespace Acme; class Skip {}"),
            ("legacy/Legacy/Item.php", "<?php class Legacy_Item {}"),
            ("include/Loose.php", "<?php return 'include path';"),
            (
                "map/types.php",
                "<?php namespace Shapes; interface Shape {} trait T {} enum E {}",
            ),
            ("map/excluded.php", "<?php class Excluded {}"),
            ("files.php", "<?php $GLOBALS['order'][] = 'base';"),
            (
                "bin/tool",
                "<?php echo basename($GLOBALS['_composer_bin_dir']);",
            ),
        ],
    );
    dependency["autoload"] = json!({"psr-4": {"Acme\\": ["src/", "more/"]},
        "psr-0": {"Legacy_": "legacy/"}, "classmap": ["map/"],
        "exclude-from-classmap": ["/map/excluded.php", "/more/Skip.inc"], "files": ["files.php"]});
    dependency["bin"] = json!(["bin/tool"]);
    dependency["include-path"] = json!(["include"]);
    let mut consumer = archive(
        root,
        "acme/consumer",
        &[("files.php", "<?php $GLOBALS['order'][] = 'consumer';")],
    );
    consumer["require"] = json!({"acme/base": "*"});
    consumer["autoload"] = json!({"files": ["files.php"]});
    let mut dev = archive(root, "acme/dev", &[("Dev.php", "<?php class Dev {}")]);
    dev["autoload"] = json!({"classmap": ["Dev.php"]});
    let manifest = json!({"name": "test/root", "autoload": {
        "files": ["root.php"], "classmap": ["Binary.php"]
    },
        "autoload-dev": {"classmap": ["RootDev.php"]}});
    fs::write(root.join("composer.json"), manifest.to_string()).unwrap();
    fs::write(root.join("root.php"), "<?php $GLOBALS['order'][] = 'root';").unwrap();
    fs::write(root.join("RootDev.php"), "<?php class RootDev {}").unwrap();
    fs::write(root.join("Binary.php"), b"<?php class \xa9 {}").unwrap();
    fs::write(
        root.join("composer.lock"),
        json!({"content-hash": "stale",
        "packages": [consumer, dependency], "packages-dev": [dev]})
        .to_string(),
    )
    .unwrap();
    let mut options = Options {
        cache_dir: Some(root.join("cache")),
        optimize: true,
        no_scripts: true,
        ..Options::default()
    };
    install(root, &options).unwrap();
    let probe = r#"$loader = require 'vendor/autoload.php';
        foreach (['Acme\\Thing', 'Acme\\Extra', 'Acme\\Another', 'Acme\\Skip', 'Legacy_Item', 'Shapes\\Shape', 'Shapes\\T', 'Shapes\\E',
            'Dev', 'RootDev', 'Excluded', 'Missing'] as $name) {
            echo $name, ':', (int)(false !== $loader->findFile($name)), "\n";
        }
        echo implode(',', $GLOBALS['order']), "\n";
        echo (require 'Loose.php'), "\n";
        echo (int)class_exists(chr(0xa9)), "\n";
        echo Composer\InstalledVersions::getPrettyVersion('acme/base'), "\n";
        echo (int)Composer\InstalledVersions::isInstalled('acme/dev', false);"#;
    let expected = "Acme\\Thing:1\nAcme\\Extra:1\nAcme\\Another:1\nAcme\\Skip:0\nLegacy_Item:1\nShapes\\Shape:1\nShapes\\T:1\nShapes\\E:1\n\
        Dev:1\nRootDev:1\nExcluded:0\nMissing:0\nbase,consumer,root\ninclude path\n1\n1.0.0\n0";
    assert_eq!(php(root, probe), expected);
    assert_eq!(php(root, "include 'vendor/bin/tool';"), "bin");
    fs::write(root.join("vendor/acme/base/src/Thing.php"), "corrupted").unwrap();
    fs::remove_dir_all(root.join("vendor")).unwrap();
    options.offline = true;
    let lock_path = root.join("composer.lock");
    let mut lock: Value = serde_json::from_slice(&fs::read(&lock_path).unwrap()).unwrap();
    lock["packages"][0]["description"] = "Metadata changed without changing the archive".into();
    fs::write(&lock_path, lock.to_string()).unwrap();
    install(root, &options).unwrap();
    assert_eq!(php(root, probe), expected);
    let moved = root.join("moved");
    fs::create_dir(&moved).unwrap();
    for name in ["vendor", "root.php", "RootDev.php", "Binary.php"] {
        fs::rename(root.join(name), moved.join(name)).unwrap();
    }
    assert_eq!(php(&moved, probe), expected);
    options.no_dev = true;
    install(root, &options).unwrap();
    assert!(!root.join("vendor/acme/dev").exists());
    dump_autoload(root, &options).unwrap();
}

#[test]
fn frozen_and_offline_fail_with_actionable_errors() {
    let directory = project();
    fs::write(directory.path().join("composer.json"), "{}").unwrap();
    fs::write(
        directory.path().join("composer.lock"),
        json!({"content-hash": "stale",
        "packages": [{"name": "acme/missing", "version": "1.0.0"}]})
        .to_string(),
    )
    .unwrap();
    let mut options = Options {
        frozen: true,
        cache_dir: Some(directory.path().join("cache")),
        ..Options::default()
    };
    assert!(
        install(directory.path(), &options)
            .unwrap_err()
            .to_string()
            .contains("out of date")
    );
    options.frozen = false;
    options.offline = true;
    assert!(
        install(directory.path(), &options)
            .unwrap_err()
            .to_string()
            .contains("acme/missing")
    );
}

#[test]
fn no_dev_removes_previous_packages_and_runs_root_events_in_order() {
    let directory = project();
    let root = directory.path();
    let production = archive(root, "acme/base", &[("Base.php", "<?php class Base {}")]);
    let development = archive(root, "acme/dev", &[("Dev.php", "<?php class Dev {}")]);
    fs::write(
        root.join("composer.json"),
        json!({"scripts": {
            "pre-install-cmd": ["@putenv PHERA_SCRIPT_TEST=present", "printf pre > events.txt"],
            "pre-autoload-dump": "@write-autoload",
            "write-autoload": "printf autoload >> events.txt",
            "post-autoload-dump":
                "test \"$PHERA_SCRIPT_TEST\" = present && printf post >> events.txt",
            "post-install-cmd": "printf install >> events.txt"
        }})
        .to_string(),
    )
    .unwrap();
    fs::write(
        root.join("composer.lock"),
        json!({"content-hash": "stale",
        "packages": [production], "packages-dev": [development]})
        .to_string(),
    )
    .unwrap();
    let mut options = Options {
        cache_dir: Some(root.join("cache")),
        ..Options::default()
    };
    install(root, &options).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("events.txt")).unwrap(),
        "preautoloadpostinstall"
    );
    assert!(root.join("vendor/acme/dev").is_dir());
    options.no_dev = true;
    options.offline = true;
    install(root, &options).unwrap();
    assert!(!root.join("vendor/acme/dev").exists());
    let installed: Value =
        serde_json::from_slice(&fs::read(root.join("vendor/composer/installed.json")).unwrap())
            .unwrap();
    assert_eq!(installed["dev-package-names"], json!([]));
    options.no_scripts = true;
    fs::write(root.join("events.txt"), "unchanged").unwrap();
    install(root, &options).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("events.txt")).unwrap(),
        "unchanged"
    );
}

#[test]
fn rejects_a_dist_checksum_mismatch() {
    let directory = project();
    let root = directory.path();
    let valid = archive(root, "acme/valid", &[("Valid.php", "<?php class Valid {}")]);
    let mut package = archive(root, "acme/base", &[("Base.php", "<?php class Base {}")]);
    package["dist"]["shasum"] = "0000000000000000000000000000000000000000".into();
    fs::write(root.join("composer.json"), "{}").unwrap();
    fs::write(
        root.join("composer.lock"),
        json!({"content-hash": "stale",
        "packages": [valid, package]})
        .to_string(),
    )
    .unwrap();
    let options = Options {
        cache_dir: Some(root.join("cache")),
        ..Options::default()
    };
    assert!(format!("{:#}", install(root, &options).unwrap_err()).contains("Checksum mismatch"));
    assert!(!root.join("vendor").exists());
}

#[test]
fn incomplete_cached_objects_fail_offline_and_are_repaired_online() {
    let directory = project();
    let root = directory.path();
    let package = archive(root, "acme/cache", &[("Thing.php", "<?php class Thing {}")]);
    fs::write(root.join("composer.json"), "{}").unwrap();
    fs::write(
        root.join("composer.lock"),
        json!({"content-hash":"fixture", "packages":[package]}).to_string(),
    )
    .unwrap();
    let mut options = Options {
        cache_dir: Some(root.join("cache")),
        no_scripts: true,
        ..Options::default()
    };
    install(root, &options).unwrap();
    let object = fs::read_dir(root.join("cache/objects"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::remove_file(object.join("Thing.php")).unwrap();
    fs::remove_dir_all(root.join("vendor")).unwrap();
    options.offline = true;
    let error = format!("{:#}", install(root, &options).unwrap_err());
    assert!(
        error.contains("Offline store is missing acme/cache"),
        "{error}"
    );
    options.offline = false;
    install(root, &options).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("vendor/acme/cache/Thing.php")).unwrap(),
        "<?php class Thing {}"
    );
}

#[test]
fn refuses_an_http_dist_without_an_explicit_opt_out() {
    let directory = project();
    let root = directory.path();
    fs::write(root.join("composer.json"), "{}").unwrap();
    fs::write(
        root.join("composer.lock"),
        json!({"content-hash": "fixture", "packages": [{
            "name": "acme/base", "version": "1.0.0",
            "dist": {"type": "zip", "url": "http://127.0.0.1:9/base.zip"}
        }]})
        .to_string(),
    )
    .unwrap();
    let options = Options {
        cache_dir: Some(root.join("cache")),
        no_scripts: true,
        ..Options::default()
    };
    let error = install(root, &options).unwrap_err();
    assert!(format!("{error:#}").contains("Refusing HTTP to 127.0.0.1"));
    assert!(!root.join("vendor").exists());
}
