// Generated from the OpenAPI spec. Do not edit.

/// API Key Individual Limit
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyIndividualLimit {
    /// `number` or `null` Limit set on the number of lookups that can be
    /// performed from a single IP address. `null` means the limit is currently
    /// disabled.
    pub limit: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyIndividualLimit {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            limit: crate::runtime::take(&mut m, "limit"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "limit", &self.limit);
        m
    }
}

crate::runtime::object_serde!(ApiKeyIndividualLimit);
