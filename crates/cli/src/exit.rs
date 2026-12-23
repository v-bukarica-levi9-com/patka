//! The mapping from the outcome of a command to its exit code (system spec 5.3).

use model::status::Status;

/// The outcome of a command.
// Later rows use the variants that main does not build yet.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
    Unknown,
    NotRun,
    Error(ErrorKind),
}

/// The kind of an `ERROR` outcome.
// Later rows use the variants that main does not build yet.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Usage,
    InputRejected,
    Tool,
    Interrupted,
}

pub fn exit_code(outcome: &Outcome) -> u8 {
    match outcome {
        Outcome::Pass => 0,
        Outcome::Fail | Outcome::Unknown | Outcome::NotRun => 1,
        Outcome::Error(ErrorKind::Usage) => 2,
        Outcome::Error(ErrorKind::InputRejected) => 3,
        Outcome::Error(ErrorKind::Tool) => 4,
        Outcome::Error(ErrorKind::Interrupted) => 130,
    }
}

// Later rows call this for the other commands.
#[allow(dead_code)]
pub fn status(outcome: &Outcome) -> Status {
    match outcome {
        Outcome::Pass => Status::Pass,
        Outcome::Fail => Status::Fail,
        Outcome::Unknown => Status::Unknown,
        Outcome::NotRun => Status::NotRun,
        Outcome::Error(_) => Status::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // AC-13: one test per row of the Examples table.
    #[test]
    fn pass_is_0() {
        assert_eq!(exit_code(&Outcome::Pass), 0);
        assert_eq!(status(&Outcome::Pass), Status::Pass);
    }

    #[test]
    fn fail_is_1() {
        assert_eq!(exit_code(&Outcome::Fail), 1);
        assert_eq!(status(&Outcome::Fail), Status::Fail);
    }

    #[test]
    fn unknown_is_1() {
        assert_eq!(exit_code(&Outcome::Unknown), 1);
        assert_eq!(status(&Outcome::Unknown), Status::Unknown);
    }

    #[test]
    fn not_run_is_1() {
        assert_eq!(exit_code(&Outcome::NotRun), 1);
        assert_eq!(status(&Outcome::NotRun), Status::NotRun);
    }

    #[test]
    fn error_usage_is_2() {
        let o = Outcome::Error(ErrorKind::Usage);
        assert_eq!(exit_code(&o), 2);
        assert_eq!(status(&o), Status::Error);
    }

    #[test]
    fn error_input_rejected_is_3() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::InputRejected)), 3);
    }

    #[test]
    fn error_tool_is_4() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::Tool)), 4);
    }

    #[test]
    fn error_interrupted_is_130() {
        assert_eq!(exit_code(&Outcome::Error(ErrorKind::Interrupted)), 130);
    }
}
