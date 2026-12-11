// Generated from the OpenAPI spec. Do not edit.

/// API Key Daily Limit
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyDailyLimit {
    /// `number` or `null`. The daily lookup limit currently set on your key.
    /// `null` means the limit is currently disabled.
    pub limit: Option<i64>,
    /// Number of lookups performed today which count towards your daily limit.
    ///
    /// Always sent by the API.
    pub consumed: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyDailyLimit {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            limit: crate::runtime::take(&mut m, "limit"),
            consumed: crate::runtime::take(&mut m, "consumed"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "limit", &self.limit);
        crate::runtime::put(&mut m, "consumed", &self.consumed);
        m
    }
}

crate::runtime::object_serde!(ApiKeyDailyLimit);
