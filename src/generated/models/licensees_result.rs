// Generated from the OpenAPI spec. Do not edit.

/// List of licensees
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct LicenseesResult {
    /// Always sent by the API.
    pub licensees: Option<Vec<super::Licensee>>,
    /// Returns true if there are more licensees listed after the maximum number of results as implied by `limit`
    ///
    /// Always sent by the API.
    pub has_more: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for LicenseesResult {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            licensees: crate::runtime::take(&mut m, "licensees"),
            has_more: crate::runtime::take(&mut m, "hasMore"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "licensees", &self.licensees);
        crate::runtime::put(&mut m, "hasMore", &self.has_more);
        m
    }
}

crate::runtime::object_serde!(LicenseesResult);
