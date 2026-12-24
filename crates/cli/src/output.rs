//! The only code that writes stdout: one JSON object and one newline per run.

use std::io::Write;

use model::output::Envelope;
use serde::Serialize;

use crate::error::CliError;

/// Write the envelope to stdout as one object followed by one newline.
pub fn write_envelope<T: Serialize>(envelope: &Envelope<T>) -> Result<(), CliError> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    write_to(&mut lock, envelope)
}

/// Write the text to stdout in one locked write. Only help uses it.
pub fn write_text(text: &str) -> Result<(), CliError> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(text.as_bytes())?;
    lock.flush()?;
    Ok(())
}

fn write_to<T: Serialize>(out: &mut impl Write, envelope: &Envelope<T>) -> Result<(), CliError> {
    let mut bytes = serde_json::to_vec(envelope)?;
    bytes.push(b'\n');
    out.write_all(&bytes)?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::status::Status;

    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn writes_one_object_and_one_newline() {
        let e = Envelope::<()>::new(Some("version".into()), Status::Pass);
        let mut buf: Vec<u8> = Vec::new();
        assert!(write_to(&mut buf, &e).is_ok());
        assert_eq!(buf.last(), Some(&b'\n'));
        assert_eq!(buf.iter().filter(|b| **b == b'\n').count(), 1);
        let v: Result<serde_json::Value, _> = serde_json::from_slice(&buf);
        assert!(v.is_ok());
    }

    #[test]
    fn a_failing_writer_gives_an_error() {
        let e = Envelope::<()>::new(None, Status::Error);
        assert!(matches!(write_to(&mut Broken, &e), Err(CliError::Write(_))));
    }
}
