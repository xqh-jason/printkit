//! The one HTTP error envelope and the code ↔ status tables.
//!
//! Every JSON failure on `serve` is `{"ok": false, "error": {code, message,
//! detail?}}`. Handlers used to build that object in nine modules; one shape
//! here keeps `ok`, `detail` omission and the status/code pair from drifting.
//!
//! Domain errors keep their own status decision (409 for a plugin conflict,
//! for example). This module owns only the mapping that is independent of the
//! domain: a bare status becomes a code, and a code becomes the status a
//! transport may fall back to.

use printkit_protocol::ErrorCode;
use salvo::http::StatusCode;
use salvo::prelude::{Json, Response};
use serde_json::{Value, json};

/// Parse a wire code, falling back to the generic failure. A code this build
/// does not know must not silently become a success.
pub(crate) fn from_wire(code: &str) -> ErrorCode {
    ErrorCode::from_wire(code).unwrap_or(ErrorCode::JobFailed)
}

/// The code carried by a framework-generated response with no handler body.
pub(crate) fn code_for_status(status: StatusCode) -> ErrorCode {
    match status {
        StatusCode::NOT_FOUND => ErrorCode::NotFound,
        StatusCode::METHOD_NOT_ALLOWED => ErrorCode::Protocol,
        StatusCode::BAD_REQUEST => ErrorCode::Schema,
        StatusCode::PAYLOAD_TOO_LARGE => ErrorCode::TooLarge,
        StatusCode::TOO_MANY_REQUESTS => ErrorCode::Auth,
        StatusCode::FORBIDDEN => ErrorCode::Origin,
        StatusCode::UNAUTHORIZED => ErrorCode::Auth,
        _ => ErrorCode::JobFailed,
    }
}

/// The transport status for a code when the handler has no better domain
/// answer. Routes that distinguish a conflict pass their own status instead.
pub(crate) fn status_for(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::Auth | ErrorCode::Origin => StatusCode::UNAUTHORIZED,
        ErrorCode::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        ErrorCode::Schema => StatusCode::BAD_REQUEST,
        ErrorCode::PrinterNotFound | ErrorCode::NotFound => StatusCode::NOT_FOUND,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// The JSON envelope. `detail` is omitted, not written as `null`, unless the
/// caller has structured data to attach.
pub(crate) fn body(code: ErrorCode, message: impl Into<String>, detail: Option<Value>) -> Value {
    let message = message.into();
    match detail.filter(|value| !value.is_null()) {
        Some(detail) => json!({
            "ok": false,
            "error": { "code": code.as_str(), "message": message, "detail": detail }
        }),
        None => json!({
            "ok": false,
            "error": { "code": code.as_str(), "message": message }
        }),
    }
}

/// Write one error envelope. Every HTTP failure goes through here so the shape
/// exists once.
pub(crate) fn respond(
    res: &mut Response,
    status: StatusCode,
    code: ErrorCode,
    message: impl Into<String>,
    detail: Option<Value>,
) {
    res.status_code(status);
    res.render(Json(body(code, message, detail)));
}

/// Write the envelope for a status whose handler body carries no code.
pub(crate) fn respond_status(res: &mut Response, status: StatusCode, message: &str) {
    respond(res, status, code_for_status(status), message, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_transport_status() {
        for code in ErrorCode::ALL {
            let status = status_for(code);
            assert!(
                status.is_client_error() || status.is_server_error(),
                "{code:?}"
            );
        }
    }

    #[test]
    fn framework_statuses_map_to_their_documented_codes() {
        assert_eq!(code_for_status(StatusCode::NOT_FOUND), ErrorCode::NotFound);
        assert_eq!(
            code_for_status(StatusCode::METHOD_NOT_ALLOWED),
            ErrorCode::Protocol
        );
        assert_eq!(
            code_for_status(StatusCode::PAYLOAD_TOO_LARGE),
            ErrorCode::TooLarge
        );
        assert_eq!(code_for_status(StatusCode::BAD_REQUEST), ErrorCode::Schema);
        assert_eq!(code_for_status(StatusCode::UNAUTHORIZED), ErrorCode::Auth);
        assert_eq!(code_for_status(StatusCode::FORBIDDEN), ErrorCode::Origin);
        assert_eq!(
            code_for_status(StatusCode::INTERNAL_SERVER_ERROR),
            ErrorCode::JobFailed
        );
    }

    #[test]
    fn detail_is_omitted_rather_than_null() {
        let without = body(ErrorCode::Schema, "bad", None);
        assert!(without["error"].get("detail").is_none());
        let with = body(ErrorCode::Schema, "bad", Some(json!({ "pointer": "/a" })));
        assert_eq!(with["error"]["detail"]["pointer"], "/a");
        let null = body(ErrorCode::Schema, "bad", Some(Value::Null));
        assert!(null["error"].get("detail").is_none());
    }

    #[test]
    fn unknown_wire_codes_fall_back_to_the_generic_failure() {
        assert_eq!(from_wire("E_SCHEMA"), ErrorCode::Schema);
        assert_eq!(from_wire("E_FROM_A_NEWER_BUILD"), ErrorCode::JobFailed);
    }
}
