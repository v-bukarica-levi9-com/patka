//! The log subscriber of the binary: text lines on stderr, one line per event.

use tracing::level_filters::LevelFilter;

/// The level of the flags: `-q` error, none info, `-v` debug, `-vv` or more trace (A-09).
pub fn level(verbose: u8, quiet: bool) -> LevelFilter {
    match (quiet, verbose) {
        (true, _) => LevelFilter::ERROR,
        (_, 0) => LevelFilter::INFO,
        (_, 1) => LevelFilter::DEBUG,
        _ => LevelFilter::TRACE,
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

    #[test]
    fn levels_follow_the_flags() {
        assert_eq!(level(0, true), LevelFilter::ERROR);
        assert_eq!(level(0, false), LevelFilter::INFO);
        assert_eq!(level(1, false), LevelFilter::DEBUG);
        assert_eq!(level(2, false), LevelFilter::TRACE);
        assert_eq!(level(5, false), LevelFilter::TRACE);
        assert_eq!(level(0, false), LevelFilter::INFO);
    }
}
