// Generated from the OpenAPI spec. Do not edit.

/// Config Object
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// Timestamp for when the config was last updated
    ///
    /// Always sent by the API.
    pub updated_at: Option<String>,
    /// Timestamp for when the config was created
    ///
    /// Always sent by the API.
    pub created_at: Option<String>,
    /// A unique name to identify the configuration payload
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// A serialised payload of up to `65536` characters
    ///
    /// Always sent by the API.
    pub payload: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Config {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            updated_at: crate::runtime::take(&mut m, "updatedAt"),
            created_at: crate::runtime::take(&mut m, "createdAt"),
            name: crate::runtime::take(&mut m, "name"),
            payload: crate::runtime::take(&mut m, "payload"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "updatedAt", &self.updated_at);
        crate::runtime::put(&mut m, "createdAt", &self.created_at);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "payload", &self.payload);
        m
    }
}

crate::runtime::object_serde!(Config);
