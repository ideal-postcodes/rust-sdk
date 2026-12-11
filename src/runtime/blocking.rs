// Generated from the OpenAPI spec. Do not edit.

use std::sync::Arc;

use super::error::Error;
use super::hydrate::Hydrate;
use super::request::{Config, Prepared, Request, decode_json, decode_text};

/// The blocking API client, with the same methods as the async one.
/// Build it with [`ClientBuilder::build_blocking`](crate::ClientBuilder::build_blocking),
/// outside an async runtime.
///
/// ```no_run
/// let client = ideal_postcodes::Client::builder().api_key("ak_test").build_blocking()?;
/// # Ok::<(), ideal_postcodes::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::blocking::Client,
    config: Arc<Config>,
}

impl Client {
    pub(crate) fn from_parts(http: reqwest::blocking::Client, config: Arc<Config>) -> Self {
        Self { http, config }
    }

    pub(crate) fn send<T: Hydrate>(&self, request: Request) -> Result<T, Error> {
        let (status, body) = self.execute(request)?;
        decode_json(status, &body)
    }

    pub(crate) fn send_text(&self, request: Request) -> Result<String, Error> {
        let (status, body) = self.execute(request)?;
        decode_text(status, &body)
    }

    fn execute(&self, request: Request) -> Result<(u16, Vec<u8>), Error> {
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
        let response = builder.send()?;
        let status = response.status().as_u16();
        Ok((status, response.bytes()?.to_vec()))
    }
}
