// Generated from the OpenAPI spec. Do not edit.

use std::fmt;
use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT};
use reqwest::{Method, Url};
use serde_json::Value;

use super::error::{Error, api_error};
use super::hydrate::Hydrate;

/// The credential an operation sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Auth {
    ApiKey,
    ManagementKey,
    None,
}

/// One call, as a generated method describes it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Request {
    pub method: Method,
    /// Path segments after the base URL, unencoded.
    pub path: Vec<String>,
    pub query: Vec<(&'static str, String)>,
    pub body: Option<Value>,
    pub auth: Auth,
    /// `application/json`, or `text/csv` for a CSV operation.
    pub accept: &'static str,
}

/// A request ready for either HTTP client. Built without I/O, so tests can read it.
#[derive(Debug)]
pub(crate) struct Prepared {
    pub method: Method,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Option<Vec<u8>>,
    pub timeout: Option<Duration>,
}

/// What every request shares: credentials, base URL, User-Agent and timeout.
#[derive(Clone)]
pub(crate) struct Config {
    pub api_key: Option<String>,
    pub management_key: Option<String>,
    pub base_url: Url,
    pub user_agent: HeaderValue,
    pub timeout: Option<Duration>,
}

// Never print a credential.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let set = |k: &Option<String>| if k.is_some() { "<set>" } else { "<unset>" };
        f.debug_struct("Config")
            .field("api_key", &set(&self.api_key))
            .field("management_key", &set(&self.management_key))
            .field("base_url", &self.base_url.as_str())
            .field("user_agent", &self.user_agent)
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl Config {
    /// The URL, headers and body for `request`. Fails before any I/O when the credential it needs is missing.
    pub(crate) fn prepare(&self, request: Request) -> Result<Prepared, Error> {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, self.user_agent.clone());
        headers.insert(ACCEPT, HeaderValue::from_static(request.accept));
        let key = match request.auth {
            Auth::ApiKey => Some(self.api_key.as_ref().ok_or(Error::MissingApiKey)?),
            Auth::ManagementKey => Some(
                self.management_key
                    .as_ref()
                    .ok_or(Error::MissingManagementKey)?,
            ),
            Auth::None => None,
        };
        if let Some(key) = key {
            let mut value = HeaderValue::try_from(format!("Bearer {key}")).map_err(|_| {
                Error::Config("a credential holds characters a header cannot carry".into())
            })?;
            value.set_sensitive(true);
            headers.insert(AUTHORIZATION, value);
        }
        let mut url = self.base_url.clone();
        if url.cannot_be_a_base() {
            return Err(Error::Config("the base URL cannot take a path".into()));
        }
        let mut path = url.path().trim_end_matches('/').to_owned();
        for segment in &request.path {
            // URL parsing resolves these, sending the request to another endpoint.
            if matches!(segment.as_str(), "" | "." | "..") {
                return Err(Error::Config(format!(
                    "a path parameter cannot be {segment:?}"
                )));
            }
            path.push('/');
            path.push_str(&encode_segment(segment));
        }
        url.set_path(&path);
        if !request.query.is_empty() {
            url.query_pairs_mut().extend_pairs(&request.query);
        }
        let body = request.body.map(|b| {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            b.to_string().into_bytes()
        });
        Ok(Prepared {
            method: request.method,
            url,
            headers,
            body,
            timeout: self.timeout,
        })
    }
}

// Percent-encodes all but RFC 3986 unreserved characters, as the other SDKs do: the
// URL standard leaves `|` and others raw. `Url::set_path` keeps the escapes as given.
fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for b in segment.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A JSON response body as `T`, or the API's error for a 4xx or 5xx status.
pub(crate) fn decode_json<T: Hydrate>(status: u16, body: &[u8]) -> Result<T, Error> {
    if status >= 400 {
        return Err(api_error(status, body));
    }
    let raw = || String::from_utf8_lossy(body).into_owned();
    let value: Value = serde_json::from_slice(body).map_err(|_| Error::Decode { body: raw() })?;
    T::hydrate(value).map_err(|_| Error::Decode { body: raw() })
}

/// A text response body, such as CSV, or the API's error for a 4xx or 5xx status.
pub(crate) fn decode_text(status: u16, body: &[u8]) -> Result<String, Error> {
    if status >= 400 {
        return Err(api_error(status, body));
    }
    String::from_utf8(body.to_vec()).map_err(|_| Error::Decode {
        body: String::from_utf8_lossy(body).into_owned(),
    })
}
