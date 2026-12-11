// Generated from the OpenAPI spec. Do not edit.

/// URLs
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct UkAddressSuggestionUrls {
    /// URL to retrieve the entire details for a given address suggestion by the UDPRN
    ///
    /// Always sent by the API.
    pub udprn: Option<String>,
    /// Optionally returned field, to retrieve the entire details for a suggested Multiple Residence household
    pub umprn: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for UkAddressSuggestionUrls {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            udprn: crate::runtime::take(&mut m, "udprn"),
            umprn: crate::runtime::take(&mut m, "umprn"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "umprn", &self.umprn);
        m
    }
}

crate::runtime::object_serde!(UkAddressSuggestionUrls);
