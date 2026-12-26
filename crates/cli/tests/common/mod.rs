#![allow(dead_code)]
//! Helpers shared by the CLI integration tests. Each test file compiles this module.

use std::collections::BTreeMap;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::SystemTime;

use jsonschema::Validator;

pub mod graph_cases;

// ---- The harness lock: no process starts while a file is being written ----
//
// A child that forks while another thread holds a write-open executable keeps that file
// open in the child, and a later exec of it fails with ETXTBSY. Writers take the write
// side, spawns the read side (so spawns run in parallel).

static HARNESS_LOCK: RwLock<()> = RwLock::new(());

/// The write side: held around one file write, never across a spawn or a nested take.
pub fn lock_writes() -> RwLockWriteGuard<'static, ()> {
    HARNESS_LOCK.write().unwrap_or_else(PoisonError::into_inner)
}

/// The read side: held only around `Command::spawn`.
pub fn lock_spawns() -> RwLockReadGuard<'static, ()> {
    HARNESS_LOCK.read().unwrap_or_else(PoisonError::into_inner)
}

/// Spawn the command under the spawn lock; the lock is released before this returns.
pub fn spawn_command(cmd: &mut Command) -> Child {
    let spawned = {
        let _guard = lock_spawns();
        cmd.spawn()
    };
    spawned.unwrap_or_else(|e| panic!("cannot run {:?}: {e}", cmd.get_program()))
}

/// Like `Command::output()`, with the spawn under the lock and the wait outside it.
pub fn run_command(cmd: &mut Command) -> Output {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    spawn_command(cmd)
        .wait_with_output()
        .unwrap_or_else(|e| panic!("cannot wait for {:?}: {e}", cmd.get_program()))
}

/// The repository root.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// True for exactly `X.Y.Z` with decimal digits only.
pub fn is_exact_version(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The packages of the workspace members, from `cargo metadata --no-deps --locked`.
pub fn workspace_packages() -> Vec<serde_json::Value> {
    let out = run_command(
        Command::new(env!("CARGO"))
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--locked",
                "--manifest-path",
            ])
            .arg(workspace_root().join("Cargo.toml")),
    );
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("cargo metadata output is JSON");
    let ids: Vec<&str> = meta["workspace_members"]
        .as_array()
        .expect("workspace_members")
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    meta["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .filter(|p| ids.contains(&p["id"].as_str().expect("package id")))
        .cloned()
        .collect()
}

fn compile(relative: &str) -> Validator {
    let path = workspace_root().join(relative);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{relative}: {e}"));
    let schema: serde_json::Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{relative}: {e}"));
    jsonschema::draft202012::new(&schema).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// The compiled envelope schema `schemas/cli-output-0.1.schema.json`.
pub fn envelope_schema() -> Validator {
    compile("schemas/cli-output-0.1.schema.json")
}

/// The compiled graph schema `schemas/graph-0.1.schema.json` (the file exists from T7 on).
pub fn graph_schema() -> Validator {
    compile("schemas/graph-0.1.schema.json")
}

/// The JSON block of the specification, lines 96-318 of the Markdown file (the fence is line 96).
pub fn md_example_graph() -> serde_json::Value {
    let path = workspace_root().join("Algorithm_Language_Project_Specification.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[95], "~~~json", "the example block moved");
    assert_eq!(lines[318], "~~~", "the example block moved");
    serde_json::from_str(&lines[96..318].join("\n")).expect("the example block is JSON")
}

/// The example graph `examples/sum.graph.json`.
pub fn example_graph() -> serde_json::Value {
    let path = workspace_root().join("examples/sum.graph.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

/// `example_graph()` with `functions` replaced by `n` copies of its first function, with ids `f0..f{n-1}`.
pub fn example_with_functions(n: usize) -> serde_json::Value {
    let mut g = example_graph();
    let f0 = g["functions"][0].clone();
    let list: Vec<serde_json::Value> = (0..n)
        .map(|i| {
            let mut f = f0.clone();
            f["id"] = serde_json::json!(format!("f{i}"));
            f
        })
        .collect();
    g["functions"] = serde_json::Value::Array(list);
    g
}

/// Set the value at the JSON pointer; panics with the pointer when it does not resolve.
pub fn set_at(value: &mut serde_json::Value, pointer: &str, new: serde_json::Value) {
    *value
        .pointer_mut(pointer)
        .unwrap_or_else(|| panic!("pointer does not resolve: {pointer}")) = new;
}

/// Remove the object member or array item at the JSON pointer; panics with the pointer when it
/// does not resolve.
pub fn remove_at(value: &mut serde_json::Value, pointer: &str) {
    let (parent, last) = pointer
        .rsplit_once('/')
        .unwrap_or_else(|| panic!("pointer does not resolve: {pointer}"));
    let last = last.replace("~1", "/").replace("~0", "~");
    let target = value
        .pointer_mut(parent)
        .unwrap_or_else(|| panic!("pointer does not resolve: {pointer}"));
    let removed = match target {
        serde_json::Value::Object(m) => m.remove(&last).is_some(),
        serde_json::Value::Array(a) => match last.parse::<usize>() {
            Ok(i) if i < a.len() => {
                a.remove(i);
                true
            }
            _ => false,
        },
        _ => false,
    };
    assert!(removed, "pointer does not resolve: {pointer}");
}

/// The compiled result schema `schemas/cli/version-0.1.schema.json`.
pub fn version_result_schema() -> Validator {
    compile("schemas/cli/version-0.1.schema.json")
}

/// Run the built `alg` binary with the arguments.
pub fn run_alg(args: &[&str]) -> std::process::Output {
    run_command(Command::new(env!("CARGO_BIN_EXE_alg")).args(args))
}

/// AC-08: stdout is exactly one JSON object, one `\n`, then nothing; it validates against the
/// envelope schema. Returns the object.
pub fn assert_one_object(stdout: &[u8]) -> serde_json::Value {
    assert_eq!(
        stdout.first(),
        Some(&b'{'),
        "the first byte of stdout must be `{{`: no whitespace or log text before the object"
    );
    assert!(
        stdout.ends_with(b"}\n"),
        "the last two bytes of stdout must be `}}` and `\\n`"
    );
    let mut stream = serde_json::Deserializer::from_slice(stdout).into_iter::<serde_json::Value>();
    let value = stream
        .next()
        .expect("stdout is empty")
        .unwrap_or_else(|e| panic!("stdout is not JSON: {e}"));
    let end = stream.byte_offset();
    assert_eq!(
        &stdout[end..],
        b"\n",
        "exactly one newline must follow the object"
    );
    assert!(value.is_object(), "the value is not an object");
    let schema = envelope_schema();
    let errors: Vec<String> = schema.iter_errors(&value).map(|e| e.to_string()).collect();
    assert!(errors.is_empty(), "envelope schema errors: {errors:?}");
    value
}

/// A text line with its 1-based line number.
pub type Numbered = (usize, String);

pub const GATES: [&str; 4] = [
    "cargo fmt --check",
    "cargo clippy --all-targets --locked -- -D warnings",
    "cargo test --locked",
    "cargo deny check",
];

/// The lines of every fenced ```sh block.
pub fn readme_sh_blocks(text: &str) -> Vec<Numbered> {
    let mut out = Vec::new();
    let mut inside = false;
    for (i, line) in text.lines().enumerate() {
        if inside {
            if line.trim_end() == "```" {
                inside = false;
            } else {
                out.push((i + 1, line.to_string()));
            }
        } else if line.trim_end() == "```sh" {
            inside = true;
        }
    }
    out
}

// ---- Fake-tool harness for the shell scripts under `scripts/` ----

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Both shells every script test runs under.
pub const SHELLS: [Shell; 2] = [Shell::Dash, Shell::BashPosix];

/// Process output as text.
pub fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).to_string()
}

/// The pinned values, read from the repository files, never typed in a test: the toolchain
/// channel of `rust-toolchain.toml` and `ARG CARGO_DENY_VERSION=` of the Dockerfile.
pub fn pinned_versions() -> (String, String) {
    let root = workspace_root();
    let toolchain: toml::Table = std::fs::read_to_string(root.join("rust-toolchain.toml"))
        .unwrap()
        .parse()
        .expect("rust-toolchain.toml is TOML");
    let chan = toolchain["toolchain"]["channel"]
        .as_str()
        .expect("[toolchain] channel")
        .to_string();
    let docker = std::fs::read_to_string(root.join(".devcontainer/Dockerfile")).unwrap();
    let deny = docker
        .lines()
        .find_map(|l| l.strip_prefix("ARG CARGO_DENY_VERSION="))
        .expect("ARG CARGO_DENY_VERSION=")
        .to_string();
    (chan, deny)
}

/// The shell a script runs under.
#[derive(Clone, Copy, Debug)]
pub enum Shell {
    Dash,
    BashPosix,
}

/// One answer of a fake tool: when the joined arguments start with the prefix, print
/// the stdout and exit with the code.
pub type Answer<'a> = (&'a str, &'a str, i32);

/// A temporary repository copy, HOME, and a `bin/` of fake tools. `bin/` is the only
/// PATH a script sees.
pub struct ScriptEnv {
    pub root: PathBuf,
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The first file called `name` in a folder of the real PATH.
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            let _guard = lock_writes();
            std::fs::copy(entry.path(), &target).unwrap(); // keeps the file mode
        }
    }
}

impl ScriptEnv {
    pub fn new() -> ScriptEnv {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("alg-script-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["repo", "home/.cargo", "home/.rustup", "bin"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let me = ScriptEnv { root };
        let src = workspace_root();
        if src.join("scripts").is_dir() {
            copy_tree(&src.join("scripts"), &me.repo().join("scripts"));
        }
        for f in [
            "rust-toolchain.toml",
            ".devcontainer/Dockerfile",
            "Cargo.lock",
        ] {
            let bytes = std::fs::read(src.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            me.write_repo_bytes(f, &bytes);
        }
        me
    }

    pub fn repo(&self) -> PathBuf {
        self.root.join("repo")
    }
    pub fn home(&self) -> PathBuf {
        self.root.join("home")
    }
    pub fn bin(&self) -> PathBuf {
        self.root.join("bin")
    }
    pub fn log_path(&self) -> PathBuf {
        self.root.join("call.log")
    }

    fn write_repo_bytes(&self, rel: &str, bytes: &[u8]) {
        let p = self.repo().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let _guard = lock_writes();
        std::fs::write(p, bytes).unwrap();
    }

    pub fn write_repo_file(&self, rel: &str, text: &str) {
        self.write_repo_bytes(rel, text.as_bytes());
    }

    pub fn remove_repo_file(&self, rel: &str) {
        std::fs::remove_file(self.repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    }

    fn write_exe(&self, name: &str, text: &str) {
        let p = self.bin().join(name);
        let _guard = lock_writes();
        let _ = std::fs::remove_file(&p);
        std::fs::write(&p, text).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Write `bin/<name>`: it logs `<name> <args>` to `call.log`, then answers with the
    /// first answer whose prefix starts the joined arguments, else with `default`.
    pub fn fake_tool(&self, name: &str, answers: &[Answer], default: (&str, i32)) {
        let mut s = String::from("#!/bin/sh\n");
        s += &format!(
            "echo \"{name} $*\" >> {}\n",
            sh_quote(&self.log_path().to_string_lossy())
        );
        for (prefix, out, code) in answers {
            s += &format!(
                "case \"$*\" in {}*) printf '%s' {}; exit {code};; esac\n",
                sh_quote(prefix),
                sh_quote(out)
            );
        }
        s += &format!("printf '%s' {}\nexit {}\n", sh_quote(default.0), default.1);
        self.write_exe(name, &s);
    }

    /// Make the tool "not on PATH".
    pub fn remove_tool(&self, name: &str) {
        let _ = std::fs::remove_file(self.bin().join(name));
    }

    /// `uname -s` prints `s`, `uname -m` prints `m`.
    pub fn fake_uname(&self, s: &str, m: &str) {
        self.fake_tool(
            "uname",
            &[("-s", &format!("{s}\n"), 0), ("-m", &format!("{m}\n"), 0)],
            ("", 0),
        );
    }

    /// Write the fake `rustup`: `toolchain list` prints `channel_list`, `component list`
    /// prints one line per component.
    pub fn fake_rustup(&self, channel_list: &str, components: &[&str]) {
        let comps: String = components.iter().map(|c| format!("{c}\n")).collect();
        self.fake_tool(
            "rustup",
            &[
                ("toolchain list", channel_list, 0),
                ("component list", &comps, 0),
            ],
            ("", 0),
        );
    }

    /// `curl` prints a small installer that logs `rustup-init <args>` and exits with the code.
    pub fn fake_curl_installer(&self, exit_code: i32) {
        self.fake_curl_installer_with(exit_code, &[]);
    }

    /// Like `fake_curl_installer`; the installer also copies the fake `tools` into
    /// `$CARGO_HOME/bin`. Each tool is moved out of `bin/` into `stash/` now, so that it is
    /// not on PATH until the installer runs.
    pub fn fake_curl_installer_with(&self, exit_code: i32, tools: &[&str]) {
        let stash = self.root.join("stash");
        std::fs::create_dir_all(&stash).unwrap();
        let mut copies = String::new();
        for t in tools {
            std::fs::rename(self.bin().join(t), stash.join(t)).unwrap();
            copies += &format!(
                "cp {} \"$CARGO_HOME/bin/\"\n",
                sh_quote(&stash.join(t).to_string_lossy())
            );
        }
        let mut installer = format!(
            "#!/bin/sh\necho \"rustup-init $*\" >> {}\n",
            sh_quote(&self.log_path().to_string_lossy())
        );
        if !copies.is_empty() {
            installer += &format!("mkdir -p \"$CARGO_HOME/bin\"\n{copies}");
        }
        installer += &format!("exit {exit_code}\n");
        self.fake_tool("curl", &[], (&installer, 0));
    }

    /// Link the real POSIX utilities the scripts may call into `bin/`.
    pub fn link_posix_utils(&self) {
        for name in [
            "cat", "grep", "sed", "tr", "printf", "mkdir", "ls", "head", "cut", "wc", "env",
            "chmod", "rm", "cp",
        ] {
            let real = find_on_path(name)
                .unwrap_or_else(|| panic!("POSIX utility `{name}` is not on the real PATH"));
            let link = self.bin().join(name);
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(real, link).unwrap();
        }
    }

    /// Run `repo/scripts/<script>` under the shell with a cleared environment.
    pub fn run_script(
        &self,
        shell: Shell,
        script: &str,
        args: &[&str],
        stdin: Option<&[u8]>,
        extra_env: &[(&str, &str)],
    ) -> Output {
        let (name, flags): (&str, &[&str]) = match shell {
            Shell::Dash => ("dash", &[]),
            Shell::BashPosix => ("bash", &["--posix"]),
        };
        let exe = find_on_path(name)
            .unwrap_or_else(|| panic!("`{name}` is needed to test the scripts but is not on PATH"));
        let link = self.bin().join("sh");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&exe, link).unwrap();
        let home = self.home();
        let mut cmd = Command::new(exe);
        cmd.args(flags)
            .arg(format!("scripts/{script}"))
            .args(args)
            .current_dir(self.repo())
            .env_clear()
            .env("PATH", self.bin())
            .env("HOME", &home)
            .env("CARGO_HOME", home.join(".cargo"))
            .env("RUSTUP_HOME", home.join(".rustup"))
            .env("LC_ALL", "C");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd.stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        let mut child = spawn_command(&mut cmd);
        if let Some(bytes) = stdin {
            let mut pipe = child.stdin.take().unwrap();
            let _ = pipe.write_all(bytes); // the script may exit before it reads
        }
        child.wait_with_output().unwrap()
    }

    /// The lines of `call.log` in order; empty when there is no log.
    pub fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.log_path())
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }
}

impl Drop for ScriptEnv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Every file under `dir`: relative path -> (size, modification time).
pub fn tree_snapshot(dir: &Path) -> BTreeMap<String, (u64, SystemTime)> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, (u64, SystemTime)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let meta = std::fs::symlink_metadata(&path).unwrap();
            if meta.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                out.insert(rel, (meta.len(), meta.modified().unwrap()));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}
