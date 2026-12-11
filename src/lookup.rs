//! `lookup_postcode`: a postcode lookup that treats "not found" as a result, not an error.

use crate::models::PostcodeResponse;
use crate::requests::Postcodes;
use crate::{Client, Error};

/// The outcome of [`Client::lookup_postcode`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PostcodeLookup {
    /// The postcode exists: its addresses are in `result`.
    Found(PostcodeResponse),
    /// The postcode does not exist. `suggestions` holds the API's closest postcodes, possibly none.
    NotFound {
        /// Postcodes close to the one searched for.
        suggestions: Vec<String>,
    },
}

impl PostcodeLookup {
    /// The addresses found, or none.
    pub fn addresses(&self) -> &[crate::models::AddressListItem] {
        match self {
            Self::Found(response) => response.result.as_deref().unwrap_or_default(),
            Self::NotFound { .. } => &[],
        }
    }
}

// The API answers an unknown postcode with HTTP 404 and code 4040.
fn not_found(result: Result<PostcodeResponse, Error>) -> Result<PostcodeLookup, Error> {
    match result {
        Ok(response) => Ok(PostcodeLookup::Found(response)),
        Err(Error::Api {
            status: 404,
            code: Some(4040),
            body,
            ..
        }) => {
            let suggestions = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|b| b.get("suggestions").cloned())
                .and_then(|s| serde_json::from_value::<Vec<String>>(s).ok())
                .unwrap_or_default();
            Ok(PostcodeLookup::NotFound { suggestions })
        }
        Err(e) => Err(e),
    }
}

impl Client {
    /// The addresses at a postcode. An unknown postcode returns
    /// [`PostcodeLookup::NotFound`] with the API's closest postcodes instead of an error.
    /// Other errors are returned as they are.
    ///
    /// ```no_run
    /// # async fn run() -> Result<(), ideal_postcodes::Error> {
    /// use ideal_postcodes::{Client, requests::Postcodes};
    ///
    /// let client = Client::new("ak_test");
    /// let lookup = client.lookup_postcode(Postcodes::new("BR8 7RE")).await?;
    /// println!("{} addresses", lookup.addresses().len());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn lookup_postcode(&self, request: Postcodes) -> Result<PostcodeLookup, Error> {
        not_found(self.postcodes(request).await)
    }
}

#[cfg(feature = "blocking")]
impl crate::blocking::Client {
    /// The addresses at a postcode, as [`Client::lookup_postcode`] does.
    pub fn lookup_postcode(&self, request: Postcodes) -> Result<PostcodeLookup, Error> {
        not_found(self.postcodes(request))
    }
}
