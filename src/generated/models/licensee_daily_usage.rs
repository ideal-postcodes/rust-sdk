// Generated from the OpenAPI spec. Do not edit.

/// LicenseeDaily
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct LicenseeDailyUsage {
    /// The maximum number of lookups this licensee can perform in a day. `null` indicates the limit is not active
    pub limit: Option<i64>,
    /// The number of lookups performed by the licensee on the day represented by `licensees.daily.updatedAt`
    ///
    /// Always sent by the API.
    pub count: Option<i64>,
    /// The timestamp when the limit was last used.
    ///
    /// Always sent by the API.
    pub updated_at: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for LicenseeDailyUsage {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            limit: crate::runtime::take(&mut m, "limit"),
            count: crate::runtime::take(&mut m, "count"),
            updated_at: crate::runtime::take(&mut m, "updatedAt"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "limit", &self.limit);
        crate::runtime::put(&mut m, "count", &self.count);
        crate::runtime::put(&mut m, "updatedAt", &self.updated_at);
        m
    }
}

crate::runtime::object_serde!(LicenseeDailyUsage);
