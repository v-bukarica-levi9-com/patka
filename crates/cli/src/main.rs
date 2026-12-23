//! The `alg` command line.

mod args;
mod error;
mod exit;
mod logging;
mod output;

use std::process::ExitCode;
use std::time::Instant;

use exit::{ErrorKind, Outcome};
use model::diagnostic::Diagnostic;
use model::events;
use model::output::Envelope;
use model::versions::VersionInfo;

fn run(parsed: Result<args::Parsed, args::UsageError>) -> Outcome {
    let result = match parsed {
        Ok(p) if p.help => {
            tracing::debug!(command = "help", "{}", events::COMMAND_STARTED);
            output::write_text(&args::usage_text()).map(|()| Outcome::Pass)
        }
        Ok(p) if p.version => {
            tracing::debug!(command = "version", "{}", events::COMMAND_STARTED);
            let mut e = Envelope::new(Some("version".to_string()), exit::status(&Outcome::Pass));
            e.result = Some(VersionInfo::current());
            output::write_envelope(&e).map(|()| Outcome::Pass)
        }
        Ok(_) => usage("no command given: use --version".to_string()),
        Err(u) => usage(u.message),
    };
    result.unwrap_or_else(|e| {
        tracing::error!(error = %e, "cannot write the output");
        Outcome::Error(ErrorKind::Tool)
    })
}

fn usage(message: String) -> Result<Outcome, error::CliError> {
    let outcome = Outcome::Error(ErrorKind::Usage);
    let mut e = Envelope::<()>::new(None, exit::status(&outcome));
    e.diagnostics.push(Diagnostic::usage(message));
    output::write_envelope(&e).map(|()| outcome)
}

fn status_name(outcome: &Outcome) -> String {
    match serde_json::to_value(exit::status(outcome)) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

fn main() -> ExitCode {
    let start = Instant::now();
    let parsed = args::parse(std::env::args_os());
    logging::init(logging::level(parsed.as_ref().ok()));
    let outcome = run(parsed);
    let code = exit::exit_code(&outcome);
    tracing::info!(
        status = %status_name(&outcome),
        exit_code = code,
        duration_ms = start.elapsed().as_millis() as u64,
        "{}",
        events::COMMAND_FINISHED
    );
    ExitCode::from(code)
}
