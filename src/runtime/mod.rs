// Generated from the OpenAPI spec. Do not edit.

//! Transport, credentials, errors and helper types every operation shares.

#[cfg(feature = "blocking")]
pub(crate) mod blocking;
mod client;
mod error;
mod hydrate;
mod request;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, DEFAULT_TIMEOUT};
pub use error::Error;
pub use hydrate::StringOrNumber;
pub(crate) use hydrate::{
    Hydrate, Object, hydrate_serde, matches, object_serde, open_enum, put, take,
};
pub(crate) use request::{Auth, Request};
