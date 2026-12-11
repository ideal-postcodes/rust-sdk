// Generated from the OpenAPI spec. Do not edit.

/// Key Usage
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct KeyUsageResult {
    /// Start date in ISO 8601 format.
    ///
    /// Always sent by the API.
    pub start: Option<String>,
    /// End date in ISO 8601 format.
    ///
    /// Always sent by the API.
    pub end: Option<String>,
    /// Total of paid lookups performed in specified period.
    ///
    /// Always sent by the API.
    pub total: Option<i64>,
    /// An array of objects representing number of paid lookups made on specific days, ordered by date. Each object contains a `date` attribute, which represents the day and a `count` attribute, which represents the number of paid lookups made on that day.
    ///
    ///
    /// Always sent by the API.
    pub daily_count: Option<Vec<super::KeyUsageDay>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for KeyUsageResult {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            start: crate::runtime::take(&mut m, "start"),
            end: crate::runtime::take(&mut m, "end"),
            total: crate::runtime::take(&mut m, "total"),
            daily_count: crate::runtime::take(&mut m, "dailyCount"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "start", &self.start);
        crate::runtime::put(&mut m, "end", &self.end);
        crate::runtime::put(&mut m, "total", &self.total);
        crate::runtime::put(&mut m, "dailyCount", &self.daily_count);
        m
    }
}

crate::runtime::object_serde!(KeyUsageResult);
