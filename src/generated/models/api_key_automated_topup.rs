// Generated from the OpenAPI spec. Do not edit.

/// Automated top-up status
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyAutomatedTopup {
    /// Indicates whether automated top-ups are enabled
    ///
    /// Always sent by the API.
    pub enabled: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyAutomatedTopup {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            enabled: crate::runtime::take(&mut m, "enabled"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "enabled", &self.enabled);
        m
    }
}

crate::runtime::object_serde!(ApiKeyAutomatedTopup);
