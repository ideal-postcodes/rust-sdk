// Generated from the OpenAPI spec. Do not edit.

/// Represents a possible address given an autocomplete query.
///
/// UK Address Suggestions will return a UDPRN attribute if it references a deliverable endpoint found on Royal Mail's Postcode Address File dataset.
///
/// UK Address Suggestions will return a UMPRN if it references a multiple occupancy premise found on Royal Mail's Multiple Residence dataset.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct UkAddressSuggestion {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Address suggestion for a given query.
    ///
    /// Always sent by the API.
    pub suggestion: Option<String>,
    /// UDPRN stands for 'Unique Delivery Point Reference Number'. Royal Mail assigns a unique UDPRN code for each premise on PAF. Simple, unique reference number for each Delivery Point. Unlikely to be reused when an address expires.
    ///
    /// Up to 8-digit numeric code.
    ///
    /// A new UDPRN is automatically assigned to each new Delivery Point added to PAF.
    ///
    /// Always sent by the API.
    pub udprn: Option<i64>,
    /// Optionally returned field, representing the UMPRN of a Multiple Residence household
    pub umprn: Option<i64>,
    /// URLs
    ///
    /// Always sent by the API.
    pub urls: Option<super::UkAddressSuggestionUrls>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for UkAddressSuggestion {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            suggestion: crate::runtime::take(&mut m, "suggestion"),
            udprn: crate::runtime::take(&mut m, "udprn"),
            umprn: crate::runtime::take(&mut m, "umprn"),
            urls: crate::runtime::take(&mut m, "urls"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "suggestion", &self.suggestion);
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "umprn", &self.umprn);
        crate::runtime::put(&mut m, "urls", &self.urls);
        m
    }
}

crate::runtime::object_serde!(UkAddressSuggestion);
