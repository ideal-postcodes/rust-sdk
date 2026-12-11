//! Ideal Postcodes API client: UK postcode and address lookup, address
//! autocomplete, address cleansing, and email and phone number validation.
//!
//! ```no_run
//! use ideal_postcodes::{Client, requests::Postcodes};
//!
//! # async fn run() -> Result<(), ideal_postcodes::Error> {
//! let client = Client::new("ak_test");
//! let response = client.postcodes(Postcodes::new("BR8 7RE")).await?;
//! for address in response.result.unwrap_or_default() {
//!     println!("{}", address.line_1.unwrap_or_default());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Every operation is one method on [`Client`], which takes the operation's
//! request type from [`requests`] and returns its response type from
//! [`models`]. Every response field is an `Option`, and values the SDK does not
//! expect are kept in each type's `extra` map, so a change in the API never fails
//! a call.
//!
//! Operations that manage keys, licensees and configs need a Management Key:
//! build the client with [`Client::builder`].
//!
//! # Features
//!
//! - `rustls` (default): TLS through rustls.
//! - `native-tls`: TLS through the platform's library (OpenSSL on Linux).
//! - `rustls-no-provider`: rustls without a crypto provider, for applications that install their own.
//! - `blocking`: [`blocking::Client`], with the same methods, for code without an async runtime.
//!
//! Guides and every endpoint: <https://docs.ideal-postcodes.co.uk/docs/sdks/rust>.

mod generated;
mod lookup;
mod runtime;

pub use generated::{models, requests};
pub use lookup::PostcodeLookup;
pub use runtime::{
    Client, ClientBuilder, DEFAULT_BASE_URL, DEFAULT_TIMEOUT, Error, StringOrNumber,
};

/// The blocking client, behind the `blocking` feature.
#[cfg(feature = "blocking")]
pub mod blocking {
    pub use crate::runtime::blocking::Client;
}
