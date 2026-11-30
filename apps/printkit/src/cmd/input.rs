//! One reader for the `-`/file convention shared by CLI subcommands.
//!
//! `-` means standard input; anything else is a file. The caller keeps the
//! failure classification (`E_CONFIG`, `E_SCHEMA` or `E_JOB_FAILED`) and the
//! noun it wants in the message; this module owns only the IO shape.

use std::io::Read as _;
use std::path::Path;

/// Read `path`, or standard input when `path` is `-`.
///
/// `subject` names the path in the error message, for example
/// `"the input document /tmp/a.json"`. Standard input always uses `stdin`.
pub(crate) fn read(path: &Path, subject: &str) -> Result<Vec<u8>, String> {
    if path == Path::new("-") {
        let mut buffer = Vec::new();
        std::io::stdin()
            .read_to_end(&mut buffer)
            .map_err(|error| format!("cannot read stdin: {error}"))?;
        return Ok(buffer);
    }
    std::fs::read(path).map_err(|error| format!("cannot read {subject}: {error}"))
}
