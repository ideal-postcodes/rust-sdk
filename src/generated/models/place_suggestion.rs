// Generated from the OpenAPI spec. Do not edit.

/// Represents a possible place given an autocomplete query.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PlaceSuggestion {
    /// Unique identifier for place
    ///
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Place name
    ///
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// Longer form description of the place.
    ///
    ///
    /// Always sent by the API.
    pub descriptive_name: Option<String>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PlaceSuggestion {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            name: crate::runtime::take(&mut m, "name"),
            descriptive_name: crate::runtime::take(&mut m, "descriptive_name"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "descriptive_name", &self.descriptive_name);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        m
    }
}

crate::runtime::object_serde!(PlaceSuggestion);
