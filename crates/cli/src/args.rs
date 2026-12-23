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
                .action(ArgAction::SetTrue),
        )
        .arg(Arg::new("v").short('v').action(ArgAction::Count))
        .arg(
            Arg::new("q")
                .short('q')
                .action(ArgAction::SetTrue)
                .conflicts_with("v"),
        )
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::SetTrue),
        )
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
            message: e.to_string(),
        })?;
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
    fn unknown_flag_is_usage_error() {
        assert!(parse(["alg", "--bogus"]).is_err());
    }

    #[test]
    fn v_and_q_conflict() {
        assert!(parse(["alg", "-v", "-q"]).is_err());
    }
}
