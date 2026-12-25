//! The `site` binary: builds the project site into `target/site`.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage: site [-h|--help]\n\n\
Builds the project site from the repository into target/site.\n\
Run it from the repository root. It takes no other arguments.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_help = |a: &String| a == "-h" || a == "--help";
    if args.len() == 1 && is_help(&args[0]) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Some(other) = args.iter().find(|a| !is_help(a)).or(args.get(1)) {
        return fail(2, &format!("unknown argument '{other}'"));
    }
    let cwd = match std::env::current_dir() {
        Ok(p) => p,
        Err(e) => return fail(2, &format!("cannot read the working folder: {e}")),
    };
    if !cwd.join("Cargo.toml").is_file() || !cwd.join(".factory9/roadmap").is_dir() {
        return fail(2, "run from the repository root");
    }
    let out = cwd.join("target").join("site");
    if let Err(e) = prepare(&out) {
        return fail(2, &format!("cannot write '{}': {e}", out.display()));
    }
    match site::build(&cwd, &out) {
        Ok(report) => {
            eprintln!("site: wrote {} pages to target/site", report.pages);
            ExitCode::SUCCESS
        }
        Err(site::BuildError::Source(errors)) => {
            for e in &errors {
                eprintln!("{e}");
            }
            fail(1, &format!("{} errors", errors.len()))
        }
        Err(site::BuildError::Write { path, source }) => {
            fail(2, &format!("cannot write '{}': {source}", path.display()))
        }
    }
}

/// Empties the output folder: removes it when present, then creates it.
fn prepare(out: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(out) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(out)?,
        Ok(_) => fs::remove_file(out)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    fs::create_dir_all(out)
}

fn fail(code: u8, message: &str) -> ExitCode {
    eprintln!("site: {message}");
    ExitCode::from(code)
}
