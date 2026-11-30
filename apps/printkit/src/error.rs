//! CLI failure reporting. Errors are English, as everything inside the repo.

use printkit_facade::{EngineError, PlatformError};
use printkit_protocol::ErrorCode;
use serde_json::json;

use crate::config::ConfigError;

/// A user-facing failure with an error code and the process exit status.
#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub detail: Option<serde_json::Value>,
    pub exit_code: u8,
}

/// Shell exit status for a wire code. 1 is a configuration mistake, 2 a
/// document/input failure, 4 a host that cannot render at all; anything else
/// is a job failure (3). Unknown codes are job failures too, never successes.
pub fn exit_code_for(code: ErrorCode) -> u8 {
    match code {
        ErrorCode::Config => 1,
        ErrorCode::Schema => 2,
        ErrorCode::Unsupported => 4,
        _ => 3,
    }
}

impl Failure {
    pub fn from_config(error: ConfigError) -> Self {
        Self {
            code: ErrorCode::Config.as_str(),
            detail: Some(json!({ "key": error.key, "message": error.message })),
            message: error.to_string(),
            exit_code: 1,
        }
    }

    /// Usage or configuration mistake on the command line.
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Config.as_str(),
            message: message.into(),
            detail: None,
            exit_code: 1,
        }
    }

    /// Input cannot be used as requested: missing file, invalid PDF, bad
    /// document structure.
    pub fn schema(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Schema.as_str(),
            message: message.into(),
            detail: None,
            exit_code: 2,
        }
    }

    pub fn from_engine(error: EngineError) -> Self {
        let exit_code =
            exit_code_for(ErrorCode::from_wire(error.code()).unwrap_or(ErrorCode::JobFailed));
        // Schema failures carry the JSON Pointer; an unsupported PDF object
        // carries its object number. The engine decides which detail applies.
        let detail = error.detail();
        Self {
            code: error.code(),
            message: error.to_string(),
            detail,
            exit_code,
        }
    }

    /// A print-system failure, for commands that never render a document.
    pub fn from_platform(error: PlatformError) -> Self {
        let (code, exit_code) = match &error {
            PlatformError::Unsupported(_) | PlatformError::Unavailable(_) => {
                (ErrorCode::Unsupported, 4)
            }
            PlatformError::Timeout(_) => (ErrorCode::Timeout, 3),
            PlatformError::PrinterNotFound(_) | PlatformError::NoDefaultPrinter => {
                (ErrorCode::PrinterNotFound, 3)
            }
            PlatformError::CancelUnsupported => (ErrorCode::CancelUnsupported, 3),
            PlatformError::RawUnsupported(_) => (ErrorCode::RawUnsupported, 3),
            PlatformError::WindowNotFound(_) | PlatformError::JobNotFound { .. } => {
                (ErrorCode::NotFound, 3)
            }
            PlatformError::Print(_) | PlatformError::Render(_) => (ErrorCode::JobFailed, 3),
        };
        Self {
            code: code.as_str(),
            message: error.to_string(),
            detail: None,
            exit_code,
        }
    }

    /// A known failure code from a long-running command.
    #[cfg(feature = "serve")]
    pub fn runtime(code: &'static str, message: impl Into<String>, exit_code: u8) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
            exit_code,
        }
    }

    /// Local IO failure, for example an unwritable output path.
    pub fn io(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::JobFailed.as_str(),
            message: message.into(),
            detail: None,
            exit_code: 3,
        }
    }

    /// The host cannot satisfy the request at all (renderer unavailable).
    pub fn environment(message: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::Unsupported.as_str(),
            message: message.into(),
            detail: None,
            exit_code: 4,
        }
    }

    /// `--json` writes one structured object to stderr; otherwise a readable
    /// line. stdout stays reserved for the command's own output.
    pub fn report(&self, json: bool) {
        if json {
            let payload = json!({
                "code": self.code,
                "message": self.message,
                "detail": self.detail,
            });
            eprintln!("{payload}");
        } else {
            eprintln!("printkit: {} [{}]", self.message, self.code);
        }
    }
}
