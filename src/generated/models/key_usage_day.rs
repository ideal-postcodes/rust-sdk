// Generated from the OpenAPI spec. Do not edit.

/// KeyUsageResultDailyCountItem
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct KeyUsageDay {
    /// Always sent by the API.
    pub date: Option<String>,
    /// Always sent by the API.
    pub count: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for KeyUsageDay {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            date: crate::runtime::take(&mut m, "date"),
            count: crate::runtime::take(&mut m, "count"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "date", &self.date);
        crate::runtime::put(&mut m, "count", &self.count);
        m
    }
}

crate::runtime::object_serde!(KeyUsageDay);
