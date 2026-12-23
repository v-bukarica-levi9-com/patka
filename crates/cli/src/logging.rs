//! The log subscriber of the binary: text lines on stderr, one line per event.

use tracing::level_filters::LevelFilter;

use crate::args::Parsed;

/// The level of the flags: `-q` error, none info, `-v` debug, `-vv` or more trace (A-09).
pub fn level(parsed: Option<&Parsed>) -> LevelFilter {
    match parsed {
        Some(p) if p.quiet => LevelFilter::ERROR,
        Some(p) if p.verbose == 1 => LevelFilter::DEBUG,
        Some(p) if p.verbose >= 2 => LevelFilter::TRACE,
        _ => LevelFilter::INFO,
    }
}

/// Install the subscriber. Logs go to stderr only; stdout holds the one JSON object.
///
/// ANSI colours stay off: the `ansi` feature of `tracing-subscriber` is not enabled in this
/// workspace, so a terminal gets the same plain text as a pipe.
pub fn init(level: LevelFilter) {
    // A second install fails; the first one stays.
    let _ = tracing_subscriber::fmt()
        .with_max_level(level)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(verbose: u8, quiet: bool) -> Parsed {
        Parsed {
            version: false,
            help: false,
            verbose,
            quiet,
        }
    }

    #[test]
    fn levels_follow_the_flags() {
        assert_eq!(level(Some(&flags(0, true))), LevelFilter::ERROR);
        assert_eq!(level(Some(&flags(0, false))), LevelFilter::INFO);
        assert_eq!(level(Some(&flags(1, false))), LevelFilter::DEBUG);
        assert_eq!(level(Some(&flags(2, false))), LevelFilter::TRACE);
        assert_eq!(level(Some(&flags(5, false))), LevelFilter::TRACE);
        assert_eq!(level(None), LevelFilter::INFO);
    }
}
