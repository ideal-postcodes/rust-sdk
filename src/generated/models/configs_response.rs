// Generated from the OpenAPI spec. Do not edit.

/// Config List Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ConfigsResponse {
    /// List of configurations
    ///
    /// Always sent by the API.
    pub result: Option<super::ConfigsResult>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ConfigsResponse {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            result: crate::runtime::take(&mut m, "result"),
            message: crate::runtime::take(&mut m, "message"),
            code: crate::runtime::take(&mut m, "code"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "result", &self.result);
        crate::runtime::put(&mut m, "message", &self.message);
        crate::runtime::put(&mut m, "code", &self.code);
        m
    }
}

crate::runtime::object_serde!(ConfigsResponse);
