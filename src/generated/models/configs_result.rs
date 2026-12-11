// Generated from the OpenAPI spec. Do not edit.

/// List of configurations
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ConfigsResult {
    /// Always sent by the API.
    pub configs: Option<Vec<super::Config>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ConfigsResult {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            configs: crate::runtime::take(&mut m, "configs"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "configs", &self.configs);
        m
    }
}

crate::runtime::object_serde!(ConfigsResult);
