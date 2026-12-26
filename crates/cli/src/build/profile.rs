//! LLVM profiles for the native crate of `phera build`: the stock profile of
//! the runtime that ships with Phera, and one trained on the application.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

/// How often each route is requested, for each profile.
const REQUESTS: usize = 50;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const STOP_TIMEOUT: Duration = Duration::from_secs(120);
/// Where a training script finds the server that is being trained.
const URL_VARIABLE: &str = "PHERA_TRAIN_URL";
/// In the crate: what a training found, for later builds.
pub(super) const DIRECTORY: &str = "profile";
const STOCK_PREFIX: &str = "phera-runtime-";
const SUFFIX: &str = ".profdata";

/// What `--train` and `--train-script` run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Training {
    /// A path of the application, and the status it must answer with when
    /// that is not a success or a redirect.
    Route {
        path: String,
        status: Option<u16>,
    },
    Script(PathBuf),
}

impl Training {
    /// `/path`, or `404:/path` for a route that must answer with that status.
    pub(super) fn route(text: &str) -> Result<Self, String> {
        let (status, path) = match text.split_once(':') {
            Some((status, path)) if status.bytes().all(|byte| byte.is_ascii_digit()) => {
                let status = status
                    .parse()
                    .ok()
                    .filter(|code| (200..=599).contains(code));
                (Some(status.ok_or_else(|| invalid_route(text))?), path)
            }
            _ => (None, text),
        };
        // The request line is written as given.
        if !path.starts_with('/') || path.bytes().any(|byte| byte <= b' ' || byte == 0x7f) {
            return Err(invalid_route(text));
        }
        Ok(Self::Route {
            path: path.to_owned(),
            status,
        })
    }
}

fn invalid_route(text: &str) -> String {
    format!("Invalid --train `{text}`. Expected a route such as `/users/1` or `404:/missing`.")
}

/// The compiler cargo will use: profiles only fit the version they are from.
pub(super) struct Compiler {
    version: String,
    profdata: Option<PathBuf>,
}

impl Compiler {
    pub(super) fn find() -> Option<Self> {
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let ask = |arguments: &[&str]| {
            let output = Command::new(&rustc).args(arguments).output().ok()?;
            let text = output.status.success().then_some(output.stdout)?;
            Some(String::from_utf8(text).ok()?.trim().to_owned())
        };
        let version = ask(&["-vV"])?;
        let tool = format!("llvm-profdata{}", std::env::consts::EXE_SUFFIX);
        // Another version of the tool may write a format this compiler cannot read.
        let profdata = ask(&["--print", "target-libdir"])
            .and_then(|libraries| Some(Path::new(&libraries).parent()?.join("bin").join(tool)))
            .filter(|tool| tool.is_file());
        Some(Self { version, profdata })
    }

    pub(super) fn can_train(&self) -> bool {
        self.profdata.is_some()
    }

    fn tool(&self) -> Result<Command, String> {
        let tool = self.profdata.as_ref().ok_or("llvm-profdata is missing")?;
        Ok(Command::new(tool))
    }

    /// Everything a profile counted, or nothing when the tool does not say.
    fn total(&self, profile: &Path) -> Result<u64, String> {
        let output = self.tool()?.arg("show").arg(profile).output();
        let output = output.map_err(|error| format!("failed to run llvm-profdata: {error}"))?;
        let text = String::from_utf8_lossy(&output.stdout);
        let total = text
            .lines()
            .find_map(|line| line.strip_prefix("Total count: "));
        Ok(total
            .and_then(|count| count.trim().parse().ok())
            .unwrap_or(0))
    }

    /// Merges profiles, each counted as often as its weight says.
    fn merge(
        &self,
        inputs: &[(u64, &Path)],
        output: &Path,
        without: Option<&str>,
    ) -> Result<(), String> {
        let mut command = self.tool()?;
        // Sparse: a function that no training reached is compiled without
        // a profile, not as one that never runs.
        command.args(["merge", "-sparse", "-o"]).arg(output);
        if let Some(name) = without {
            command.arg(format!("--no-function={name}"));
        }
        for (weight, input) in inputs {
            let mut argument = std::ffi::OsString::from(format!("--weighted-input={weight},"));
            argument.push(input);
            command.arg(argument);
        }
        let result = command
            .output()
            .map_err(|error| format!("failed to run llvm-profdata: {error}"))?;
        if !result.status.success() {
            return Err(format!(
                "llvm-profdata could not merge the profile: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ));
        }
        Ok(())
    }
}

/// How often to count something of size `total` to make it as large as `goal`.
fn weight(goal: u64, total: u64) -> u64 {
    goal.div_ceil(total.max(1)).clamp(1, u64::from(u32::MAX))
}

/// The weights of the profiles of scripts, then of servers, from what each
/// counted. The compiler takes for hot what makes up 99% of all counts. One
/// script with a tight loop would raise that bar above everything a request
/// does. So each script counts the same, and the requests as much as all
/// scripts together.
fn weights(scripts: &[u64], servers: &[u64]) -> (Vec<u64>, Vec<u64>) {
    let largest = scripts.iter().copied().max().unwrap_or(0);
    let of_scripts: Vec<_> = scripts
        .iter()
        .map(|&total| weight(largest, total))
        .collect();
    let all_scripts = largest.saturating_mul(scripts.len() as u64);
    let served = servers.iter().sum();
    (of_scripts, vec![weight(all_scripts, served); servers.len()])
}

/// How much more a training on the application counts than the stock profile,
/// which then only speaks for what the training did not reach.
const OWN_TRAINING: u64 = 20;

/// File name of the stock profile for this compiler and these sources. A
/// profile of anything else would not match, function by function.
pub(super) fn stock_name(compiler: &Compiler, sources: &Path) -> std::io::Result<String> {
    let mut files = vec![sources.join("Cargo.lock"), sources.join("Cargo.toml")];
    for package in fs::read_dir(sources.join("crates"))? {
        let package = package?.path();
        let own = ["Cargo.toml", "build.rs"].map(|name| package.join(name));
        files.extend(own.into_iter().filter(|file| file.is_file()));
        collect_files(&package.join("src"), &mut files)?;
    }
    files.sort();
    let mut hash = Sha256::new();
    hash.update(&compiler.version);
    for file in &files {
        let name = file.strip_prefix(sources).unwrap_or(file).to_string_lossy();
        let content = fs::read(file)?;
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update((content.len() as u64).to_le_bytes());
        hash.update(&content);
    }
    Ok(format!("{STOCK_PREFIX}{}{SUFFIX}", short_hash(hash)))
}

/// Whether a file name is that of a stock profile, for any version.
pub(crate) fn is_stock_profile(name: &str) -> bool {
    name.strip_prefix(STOCK_PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
        .is_some_and(|key| key.len() == 16 && key.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn short_hash(hash: Sha256) -> String {
    base16ct::lower::encode_string(&hash.finalize()[..8])
}

fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            collect_files(&entry.path(), files)?;
        } else {
            files.push(entry.path());
        }
    }
    Ok(())
}

/// Directories that can hold the stock profile: next to `phera`, as in the
/// release archive, and the target directory of a source checkout.
pub(super) fn stock_directories(sources: &Path) -> Vec<PathBuf> {
    let executable = std::env::current_exe().and_then(|path| path.canonicalize());
    let beside = executable
        .ok()
        .and_then(|path| Some(path.parent()?.to_owned()));
    beside
        .into_iter()
        .chain([sources.join("target/phera-profile")])
        .collect()
}

/// The stock profile, or why there is none, in one line.
pub(super) fn find_stock(
    compiler: &Compiler,
    sources: &Path,
    directories: &[PathBuf],
) -> Result<PathBuf, String> {
    let name = stock_name(compiler, sources)
        .map_err(|error| format!("cannot read the Phera sources: {error}"))?;
    if let Some(found) = directories
        .iter()
        .map(|dir| dir.join(&name))
        .find(|file| file.is_file())
    {
        return Ok(found);
    }
    let is_stock = |entry: fs::DirEntry| is_stock_profile(&entry.file_name().to_string_lossy());
    let other = directories
        .iter()
        .any(|dir| fs::read_dir(dir).is_ok_and(|entries| entries.flatten().any(is_stock)));
    Err(if other {
        "the runtime profile is for another version of Rust or of the Phera sources".to_owned()
    } else {
        "no runtime profile next to `phera`".to_owned()
    })
}

/// Raw profiles of one training, and the profile made from them.
pub(super) struct Recording {
    raw: tempfile::TempDir,
}

impl Recording {
    pub(super) fn new(crate_dir: &Path) -> Result<Self, String> {
        let raw = tempfile::Builder::new()
            .prefix(".phera-train-")
            .tempdir_in(crate_dir)
            .map_err(|error| format!("cannot create a training directory: {error}"))?;
        Ok(Self { raw })
    }

    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.raw.path().join(name)
    }

    /// Pattern for `LLVM_PROFILE_FILE`: a file for each process.
    pub(super) fn pattern(&self, process: Process) -> PathBuf {
        self.path(match process {
            Process::Server => "server-%p-%m.profraw",
            Process::Script => "script-%p-%m.profraw",
        })
    }

    /// The recorded profiles and their weights.
    fn weighted(&self, compiler: &Compiler) -> Result<Vec<(u64, PathBuf)>, String> {
        let is_server = |file: &PathBuf| {
            let name = file.file_name().unwrap_or_default();
            name.to_string_lossy().starts_with("server-")
        };
        let (servers, scripts): (Vec<_>, Vec<_>) = self.files()?.into_iter().partition(is_server);
        let totals = |files: &[PathBuf]| -> Result<Vec<_>, String> {
            files.iter().map(|file| compiler.total(file)).collect()
        };
        let (of_scripts, of_servers) = weights(&totals(&scripts)?, &totals(&servers)?);
        let scripts = of_scripts.into_iter().zip(scripts);
        Ok(scripts.chain(of_servers.into_iter().zip(servers)).collect())
    }

    fn files(&self) -> Result<Vec<PathBuf>, String> {
        let mut files = Vec::new();
        collect_files(self.raw.path(), &mut files)
            .map_err(|error| format!("cannot read the training profiles: {error}"))?;
        files.retain(|file| file.extension().is_some_and(|kind| kind == "profraw"));
        files.sort();
        if files.is_empty() {
            return Err("the training wrote no profile".to_owned());
        }
        Ok(files)
    }

    /// Merges what was recorded, with the stock profile if there is one, into
    /// a file of `crate_dir` named after its content: cargo then notices that
    /// a profile changed.
    pub(super) fn finish(
        &self,
        compiler: &Compiler,
        stock: Option<&Path>,
        crate_dir: &Path,
    ) -> Result<PathBuf, String> {
        let own = self.path("own.profdata");
        compiler.merge(&borrowed(&self.weighted(compiler)?), &own, None)?;
        let merged = match stock {
            None => own,
            Some(stock) => {
                let goal = compiler.total(stock)?.saturating_mul(OWN_TRAINING);
                let own_weight = weight(goal, compiler.total(&own)?);
                let merged = self.path("merged.profdata");
                compiler.merge(&[(own_weight, &own), (1, stock)], &merged, None)?;
                merged
            }
        };
        let write = || -> std::io::Result<PathBuf> {
            let mut hash = Sha256::new();
            hash.update(fs::read(&merged)?);
            let directory = crate_dir.join(DIRECTORY);
            fs::create_dir_all(&directory)?;
            let kept = directory.join(format!("trained-{}{SUFFIX}", short_hash(hash)));
            fs::rename(&merged, &kept)?;
            for entry in fs::read_dir(&directory)?.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if entry.path() != kept && name.starts_with("trained-") && name.ends_with(SUFFIX) {
                    fs::remove_file(entry.path())?;
                }
            }
            Ok(kept)
        };
        write().map_err(|error| format!("cannot keep the trained profile: {error}"))
    }

    /// Writes a stock profile: what was recorded, without the functions of
    /// the application itself.
    pub(super) fn write_stock(
        &self,
        compiler: &Compiler,
        sources: &Path,
        package: &str,
        directory: &Path,
    ) -> Result<PathBuf, String> {
        let recorded = self.weighted(compiler)?;
        let name = stock_name(compiler, sources)
            .map_err(|error| format!("cannot read the Phera sources: {error}"))?;
        fs::create_dir_all(directory)
            .map_err(|error| format!("cannot create `{}`: {error}", directory.display()))?;
        let output = directory.join(name);
        compiler.merge(
            &borrowed(&recorded),
            &output,
            Some(&package.replace('-', "_")),
        )?;
        Ok(output)
    }
}

fn borrowed(files: &[(u64, PathBuf)]) -> Vec<(u64, &Path)> {
    let files = files.iter();
    files
        .map(|(weight, file)| (*weight, file.as_path()))
        .collect()
}

/// What a process of the training is for.
#[derive(Debug, Clone, Copy)]
pub(super) enum Process {
    Server,
    Script,
}

/// Runs the training once with `command`, which starts a new process of the
/// executable to train. Any answer or exit status that is not the expected
/// one ends the build: a profile of an error page is worse than none.
pub(super) fn run(
    training: &[Training],
    project: &Path,
    command: &dyn Fn(Process) -> Command,
) -> Result<(), String> {
    let serves = training
        .iter()
        .any(|item| matches!(item, Training::Route { .. }));
    let server = serves
        .then(|| TrainedServer::start(command(Process::Server), project))
        .transpose()?;
    for item in training {
        match (item, &server) {
            (Training::Route { path, status }, Some(server)) => {
                for _ in 0..REQUESTS {
                    let answered = server
                        .get(path)
                        .map_err(|error| format!("training route `{path}` failed: {error}"))?;
                    let good = match status {
                        Some(status) => answered == *status,
                        None => (200..400).contains(&answered),
                    };
                    if !good {
                        return Err(format!(
                            "training route `{path}` answered {answered}{}; nothing was built",
                            match status {
                                Some(status) => format!(" instead of {status}"),
                                None => String::new(),
                            }
                        ));
                    }
                }
            }
            (Training::Route { .. }, None) => unreachable!("a route starts the server"),
            (Training::Script(script), server) => {
                let mut run = command(Process::Script);
                run.arg("run")
                    .arg(script)
                    .current_dir(project)
                    .stdout(Stdio::null());
                if let Some(server) = server {
                    run.env(URL_VARIABLE, format!("http://{}", server.address));
                }
                let status = run.status().map_err(|error| {
                    format!("cannot run training script `{}`: {error}", script.display())
                })?;
                if !status.success() {
                    return Err(format!(
                        "training script `{}` ended with {status}; nothing was built",
                        script.display()
                    ));
                }
            }
        }
    }
    server.map_or(Ok(()), TrainedServer::stop)
}

struct TrainedServer {
    process: Child,
    address: SocketAddr,
}

impl TrainedServer {
    fn start(mut command: Command, project: &Path) -> Result<Self, String> {
        command.args(["serve", "--listen", "127.0.0.1:0", "--workers", "1"]);
        if project.join("public").is_dir() {
            command.arg("public");
        }
        let mut process = command
            .current_dir(project)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("cannot start the training server: {error}"))?;
        let mut output = BufReader::new(process.stdout.take().expect("piped output"));
        let mut line = String::new();
        let address = loop {
            line.clear();
            if !output.read_line(&mut line).is_ok_and(|read| read != 0) {
                break None;
            }
            let listening = line
                .split_once("http://")
                .and_then(|(_, rest)| rest.split(' ').next());
            if let Some(address) = listening.and_then(|text| text.trim().parse().ok()) {
                break Some(address);
            }
        };
        let Some(address) = address else {
            let _ = process.kill();
            let _ = process.wait();
            return Err("the training server did not start".to_owned());
        };
        // What the application prints must not fill the pipe.
        std::thread::spawn(move || std::io::copy(&mut output, &mut std::io::sink()));
        Ok(Self { process, address })
    }

    /// The status of one request, after its whole answer.
    fn get(&self, path: &str) -> std::io::Result<u16> {
        let mut stream = TcpStream::connect(self.address)?;
        stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {}\r\nAccept: */*\r\nConnection: close\r\n\r\n",
            self.address
        )?;
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer)?;
        answer
            .strip_prefix(b"HTTP/1.1 ")
            .and_then(|rest| std::str::from_utf8(rest.get(..3)?).ok()?.parse().ok())
            .ok_or_else(|| std::io::Error::other("no HTTP answer"))
    }

    /// Ends the server the way that lets it write its profile.
    fn stop(mut self) -> Result<(), String> {
        #[cfg(unix)]
        {
            let pid = rustix::process::Pid::from_child(&self.process);
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
        }
        #[cfg(not(unix))]
        let _ = self.process.kill();
        let started = Instant::now();
        loop {
            match self.process.try_wait() {
                Ok(Some(status)) if status.success() => return Ok(()),
                Ok(Some(status)) => return Err(format!("the training server ended with {status}")),
                Ok(None) if started.elapsed() < STOP_TIMEOUT => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                _ => return Err("the training server did not stop".to_owned()),
            }
        }
    }
}

impl Drop for TrainedServer {
    fn drop(&mut self) {
        if !matches!(self.process.try_wait(), Ok(Some(_))) {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_can_name_the_status_they_expect() {
        let route = |path: &str, status| Training::Route {
            path: path.to_owned(),
            status,
        };
        assert_eq!(Training::route("/a?b=c:d"), Ok(route("/a?b=c:d", None)));
        assert_eq!(Training::route("404:/none"), Ok(route("/none", Some(404))));
        for text in [
            "",
            "a",
            ":/a",
            "99:/a",
            "x:/a",
            "/a b",
            "/a\r\nX: y",
            "http://a/",
        ] {
            assert!(Training::route(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn requests_count_as_much_as_all_scripts() {
        let (scripts, servers) = weights(&[5_000, 100, 0], &[30, 20]);
        assert_eq!((scripts[0], scripts[1]), (1, 50));
        assert_eq!(servers, [300, 300]);
        assert_eq!(weights(&[], &[7]), (vec![], vec![1]));
        assert_eq!(weights(&[7], &[]), (vec![1], vec![]));
    }

    #[test]
    fn a_stock_profile_fits_one_compiler_and_one_state_of_the_sources() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sources = dir.path().join("sources");
        fs::create_dir_all(sources.join("crates/vm/src/deep")).expect("sources");
        for file in [
            "Cargo.lock",
            "Cargo.toml",
            "crates/vm/Cargo.toml",
            "crates/vm/src/deep/a.rs",
        ] {
            fs::write(sources.join(file), file).expect("source");
        }
        let compiler = |version: &str| Compiler {
            version: version.to_owned(),
            profdata: None,
        };
        let shipped = [dir.path().join("bin")];
        fs::create_dir(&shipped[0]).expect("bin");
        let missing = find_stock(&compiler("1"), &sources, &shipped).expect_err("none yet");
        assert!(missing.contains("no runtime profile"), "{missing}");

        let profile = shipped[0].join(stock_name(&compiler("1"), &sources).expect("name"));
        fs::write(&profile, b"").expect("profile");
        assert_eq!(find_stock(&compiler("1"), &sources, &shipped), Ok(profile));
        let other = find_stock(&compiler("2"), &sources, &shipped).expect_err("compiler");
        assert!(other.contains("another version"), "{other}");
        fs::write(sources.join("crates/vm/src/deep/a.rs"), "changed").expect("source");
        let other = find_stock(&compiler("1"), &sources, &shipped).expect_err("sources");
        assert!(other.contains("another version"), "{other}");
    }
}
