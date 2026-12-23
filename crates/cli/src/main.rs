//! The `alg` command line.

mod args;
mod error;
mod exit;
mod output;

use std::process::ExitCode;

use exit::{ErrorKind, Outcome};
use model::diagnostic::Diagnostic;
use model::output::Envelope;
use model::versions::VersionInfo;

fn run(argv: Vec<std::ffi::OsString>) -> Outcome {
    let result = match args::parse(argv) {
        Ok(p) if p.version => {
            let mut e = Envelope::new(Some("version".to_string()), exit::status(&Outcome::Pass));
            e.result = Some(VersionInfo::current());
            output::write_envelope(&e).map(|()| Outcome::Pass)
        }
        Ok(_) => usage("no command given: use --version".to_string()),
        Err(u) => usage(u.message),
    };
    result.unwrap_or(Outcome::Error(ErrorKind::Tool))
}

fn usage(message: String) -> Result<Outcome, error::CliError> {
    let outcome = Outcome::Error(ErrorKind::Usage);
    let mut e = Envelope::<()>::new(None, exit::status(&outcome));
    e.diagnostics.push(Diagnostic::usage(message));
    output::write_envelope(&e).map(|()| outcome)
}

fn main() -> ExitCode {
    let outcome = run(std::env::args_os().collect());
    ExitCode::from(exit::exit_code(&outcome))
}
