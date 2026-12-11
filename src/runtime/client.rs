// Generated from the OpenAPI spec. Do not edit.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Url;
use reqwest::header::HeaderValue;

use super::error::Error;
use super::hydrate::Hydrate;
use super::request::{Config, Prepared, Request, decode_json, decode_text};

/// The API's base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.ideal-postcodes.co.uk/v1";

/// The default limit on each request, from connecting to reading the body.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// The SDK's own User-Agent token: crate version, then the compiler that built it.
const SDK_USER_AGENT: &str = concat!(
    "ideal-postcodes-rust-sdk/",
    env!("CARGO_PKG_VERSION"),
    " rust/",
    env!("SDK_RUSTC_VERSION")
);

/// The async API client. Cheap to clone: clones share one connection pool.
///
/// ```no_run
/// let client = ideal_postcodes::Client::new("ak_test");
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    config: Arc<Config>,
}

impl Client {
    /// A client for operations that take an API key, with the default settings.
    ///
    /// # Panics
    ///
    /// When the HTTP client cannot initialise its TLS backend, as [`reqwest::Client::new`] does.
    /// Use [`Client::builder`] to handle that as an error.
    pub fn new(api_key: impl Into<String>) -> Self {
        match Self::builder().api_key(api_key).build() {
            Ok(client) => client,
            Err(e) => panic!("{e}"),
        }
    }

    /// Configure a client: credentials, base URL, timeout, User-Agent or your own `reqwest::Client`.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    pub(crate) async fn send<T: Hydrate>(&self, request: Request) -> Result<T, Error> {
        let (status, body) = self.execute(request).await?;
        decode_json(status, &body)
    }

    pub(crate) async fn send_text(&self, request: Request) -> Result<String, Error> {
        let (status, body) = self.execute(request).await?;
        decode_text(status, &body)
    }

    async fn execute(&self, request: Request) -> Result<(u16, Vec<u8>), Error> {
        let Prepared {
            method,
            url,
            headers,
            body,
            timeout,
        } = self.config.prepare(request)?;
        let mut builder = self.http.request(method, url).headers(headers);
        if let Some(body) = body {
            builder = builder.body(body);
        }
        if let Some(timeout) = timeout {
            builder = builder.timeout(timeout);
        }
        let response = builder.send().await?;
        let status = response.status().as_u16();
        Ok((status, response.bytes().await?.to_vec()))
    }
}

/// Settings for a [`Client`], or a blocking client with the `blocking` feature.
#[derive(Default, Clone)]
#[must_use]
pub struct ClientBuilder {
    api_key: Option<String>,
    management_key: Option<String>,
    base_url: Option<String>,
    timeout: Option<Option<Duration>>,
    user_agent: Option<String>,
    http: Option<reqwest::Client>,
    #[cfg(feature = "blocking")]
    blocking_http: Option<reqwest::blocking::Client>,
}

// Never print a credential.
impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let set = |k: &Option<String>| if k.is_some() { "<set>" } else { "<unset>" };
        f.debug_struct("ClientBuilder")
            .field("api_key", &set(&self.api_key))
            .field("management_key", &set(&self.management_key))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("user_agent", &self.user_agent)
            .finish_non_exhaustive()
    }
}

impl ClientBuilder {
    /// The API key, sent with lookup, autocomplete, cleanse and validation calls. An empty key counts as none.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// The Management Key, sent with key, usage, log and licensee calls. An empty key counts as none.
    pub fn management_key(mut self, key: impl Into<String>) -> Self {
        self.management_key = Some(key.into());
        self
    }

    /// Send requests here instead of the API, for a proxy or a test server.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// The limit on each request. `None` waits indefinitely. Defaults to 30 seconds.
    pub fn timeout(mut self, timeout: impl Into<Option<Duration>>) -> Self {
        self.timeout = Some(timeout.into());
        self
    }

    /// Your application's User-Agent token, such as `my-app/1.2`. Sent before the SDK's own.
    pub fn user_agent(mut self, token: impl Into<String>) -> Self {
        self.user_agent = Some(token.into());
        self
    }

    /// Send requests through your own client, with its proxy, pool and TLS settings.
    /// The timeout above still applies to each request.
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http = Some(client);
        self
    }

    /// The `reqwest::blocking::Client` for [`ClientBuilder::build_blocking`].
    #[cfg(feature = "blocking")]
    pub fn blocking_http_client(mut self, client: reqwest::blocking::Client) -> Self {
        self.blocking_http = Some(client);
        self
    }

    /// The async client.
    pub fn build(self) -> Result<Client, Error> {
        let http = match self.http.clone() {
            Some(http) => http,
            None => reqwest::Client::builder().build()?,
        };
        Ok(Client {
            http,
            config: Arc::new(self.config()?),
        })
    }

    /// The blocking client. Build and use it outside an async runtime.
    #[cfg(feature = "blocking")]
    pub fn build_blocking(self) -> Result<super::blocking::Client, Error> {
        let http = match self.blocking_http.clone() {
            Some(http) => http,
            None => reqwest::blocking::Client::builder().build()?,
        };
        Ok(super::blocking::Client::from_parts(
            http,
            Arc::new(self.config()?),
        ))
    }

    fn config(self) -> Result<Config, Error> {
        let base = self
            .base_url
            .or_else(test_base_url)
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        let base = base.as_str();
        let base_url =
            Url::parse(base).map_err(|e| Error::Config(format!("base URL {base}: {e}")))?;
        if base_url.cannot_be_a_base() || !matches!(base_url.scheme(), "http" | "https") {
            return Err(Error::Config(format!(
                "base URL {base} is not an http(s) URL"
            )));
        }
        let user_agent = match &self.user_agent {
            Some(app) => format!("{app} {SDK_USER_AGENT}"),
            None => SDK_USER_AGENT.to_owned(),
        };
        let user_agent = HeaderValue::try_from(user_agent).map_err(|_| {
            Error::Config("the User-Agent holds characters a header cannot carry".into())
        })?;
        Ok(Config {
            // An empty key, as from an unset environment variable, is no key.
            api_key: self.api_key.filter(|k| !k.is_empty()),
            management_key: self.management_key.filter(|k| !k.is_empty()),
            base_url,
            user_agent,
            timeout: self.timeout.unwrap_or(Some(DEFAULT_TIMEOUT)),
        })
    }
}

// The crate's own tests run the examples against a local mock. Users never enable `__test`.
#[cfg(feature = "__test")]
fn test_base_url() -> Option<String> {
    std::env::var("SDK_TEST_BASE_URL").ok()
}

#[cfg(not(feature = "__test"))]
fn test_base_url() -> Option<String> {
    None
}
