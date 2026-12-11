// Generated from the OpenAPI spec. Do not edit.

use std::fmt;

/// Every way a call can fail.
///
/// A response that does not match the documented shape is not an error: its
/// fields are `None` and unexpected values are kept in each type's `extra`.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with a 4xx or 5xx status.
    #[non_exhaustive]
    Api {
        /// HTTP status.
        status: u16,
        /// The API's own error code from the body, such as `4040`.
        code: Option<i64>,
        /// The body's `message`, else the HTTP reason phrase.
        message: String,
        /// The raw response body.
        body: String,
    },
    /// The request never completed: connection, TLS, timeout or a body read failure.
    Transport(reqwest::Error),
    /// The operation needs an API key and the client has none.
    MissingApiKey,
    /// The operation needs a Management Key and the client has none. Raised before any request.
    MissingManagementKey,
    /// A successful response whose body is not JSON of the expected kind.
    #[non_exhaustive]
    Decode {
        /// The raw response body.
        body: String,
    },
    /// The client configuration is invalid: a base URL, User-Agent or credential that cannot be sent.
    Config(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api {
                status,
                code: Some(code),
                message,
                ..
            } => write!(f, "API error {status} ({code}): {message}"),
            Self::Api {
                status, message, ..
            } => write!(f, "API error {status}: {message}"),
            Self::Transport(e) => write!(f, "request failed: {e}"),
            Self::MissingApiKey => f.write_str("this operation needs an API key"),
            Self::MissingManagementKey => f.write_str("this operation needs a Management Key"),
            Self::Decode { .. } => f.write_str("the response body is not the expected JSON"),
            Self::Config(reason) => write!(f, "invalid client configuration: {reason}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Self::Transport(e)
    }
}

/// The error for a 4xx or 5xx response.
pub(crate) fn api_error(status: u16, body: &[u8]) -> Error {
    let body = String::from_utf8_lossy(body).into_owned();
    let json = serde_json::from_str::<serde_json::Value>(&body).ok();
    let field = |key: &str| json.as_ref().and_then(|j| j.get(key));
    let message = field("message")
        .and_then(|m| m.as_str())
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            reqwest::StatusCode::from_u16(status)
                .ok()
                .and_then(|s| s.canonical_reason())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| format!("HTTP {status}"));
    Error::Api {
        status,
        code: field("code").and_then(|c| c.as_i64()),
        message,
        body,
    }
}
