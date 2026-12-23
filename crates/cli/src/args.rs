//! Command line parsing.

use clap::{Arg, ArgAction, Command};

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub version: bool,
    pub help: bool,
    pub verbose: u8,
    pub quiet: bool,
}

/// A command line that clap refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    pub message: String,
}

fn command() -> Command {
    Command::new("alg")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .help("Print the versions as JSON")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("v")
                .short('v')
                .help("Log more on stderr (-vv for the most)")
                .action(ArgAction::Count),
        )
        .arg(
            Arg::new("q")
                .short('q')
                .help("Log only errors on stderr")
                .action(ArgAction::SetTrue)
                .conflicts_with("v"),
        )
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .help("Print this help text")
                .action(ArgAction::SetTrue),
        )
}

/// The help text of `alg`, without ANSI.
pub fn usage_text() -> String {
    command().render_help().to_string()
}

/// The message of a usage error: it names the wrong token. The token comes from clap's error
/// context; where clap gives none, the rendered text without ANSI is the fallback.
fn usage_message(e: &clap::Error) -> String {
    use clap::error::{ContextKind, ContextValue, ErrorKind};
    let token = |kind| match e.get(kind) {
        Some(ContextValue::String(s)) => Some(s.clone()),
        Some(ContextValue::Strings(v)) => v.first().cloned(),
        _ => None,
    };
    match (e.kind(), token(ContextKind::InvalidArg)) {
        (ErrorKind::ArgumentConflict, Some(arg)) => {
            let other = token(ContextKind::PriorArg).unwrap_or_default();
            format!("the argument '{arg}' cannot be used together with '{other}'")
        }
        (ErrorKind::UnknownArgument, Some(arg)) => {
            format!("unknown argument or subcommand '{arg}'")
        }
        (_, Some(arg)) => format!("invalid argument '{arg}'"),
        (_, None) => e.render().to_string().trim().to_string(),
    }
}

/// Parse the arguments, the program name first.
pub fn parse<I, T>(argv: I) -> Result<Parsed, UsageError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let m = command()
        .try_get_matches_from(argv)
        .map_err(|e| UsageError {
            message: usage_message(&e),
        })?;
    if !m.get_flag("version") && !m.get_flag("help") {
        return Err(UsageError {
            message: "a subcommand is required".to_string(),
        });
    }
    Ok(Parsed {
        version: m.get_flag("version"),
        help: m.get_flag("help"),
        verbose: m.get_count("v"),
        quiet: m.get_flag("q"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_and_counts_v() {
        let p = parse(["alg", "-V", "-vv"]);
        assert_eq!(
            p,
            Ok(Parsed {
                version: true,
                help: false,
                verbose: 2,
                quiet: false
            })
        );
    }

    #[test]
    fn usage_text_names_the_options() {
        let t = usage_text();
        for w in ["alg", "-v", "-q", "--version"] {
            assert!(t.contains(w), "{w}");
        }
        assert!(!t.contains('\u{1b}'));
    }

    #[test]
    fn help_with_a_bad_argument_is_an_error() {
        assert!(parse(["alg", "-h", "--bogus"]).is_err());
        assert!(parse(["alg", "-h", "validate"]).is_err());
        assert!(parse(["alg", "-h", "-v", "-q"]).is_err());
    }

    #[test]
    fn unknown_flag_is_usage_error() {
        assert!(parse(["alg", "--bogus"]).is_err());
    }

    #[test]
    fn v_and_q_conflict() {
        assert!(parse(["alg", "-v", "-q"]).is_err());
    }

    fn msg(argv: &[&str]) -> String {
        parse(argv.iter().copied()).unwrap_err().message
    }

    #[test]
    fn messages_name_the_wrong_token() {
        assert!(msg(&["alg"]).contains("a subcommand is required"));
        assert!(msg(&["alg", "validate"]).contains("validate"));
        assert!(msg(&["alg", "--bogus"]).contains("--bogus"));
        let both = msg(&["alg", "-v", "-q"]);
        assert!(both.contains("cannot be used together"), "{both}");
        assert!(both.contains("-q") || both.contains("-v"), "{both}");
        assert!(!both.contains('\u{1b}'));
    }
}
