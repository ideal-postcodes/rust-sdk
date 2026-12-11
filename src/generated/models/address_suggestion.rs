// Generated from the OpenAPI spec. Do not edit.

/// Represents an address suggestion for any address in the world
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AddressSuggestion {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Address Suggestion to be displayed to the user
    ///
    /// Always sent by the API.
    pub suggestion: Option<String>,
    /// Always an empty object (`{}`). Retrieve the full address with `id`
    ///
    /// Always sent by the API.
    pub urls: Option<serde_json::Map<String, serde_json::Value>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AddressSuggestion {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            suggestion: crate::runtime::take(&mut m, "suggestion"),
            urls: crate::runtime::take(&mut m, "urls"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "suggestion", &self.suggestion);
        crate::runtime::put(&mut m, "urls", &self.urls);
        m
    }
}

crate::runtime::object_serde!(AddressSuggestion);
