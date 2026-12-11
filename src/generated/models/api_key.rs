// Generated from the OpenAPI spec. Do not edit.

/// Key
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKey {
    /// A list of available contexts for a key
    ///
    /// Always sent by the API.
    pub contexts: Option<Vec<super::AvailableContext>>,
    /// Returns current context if it is in the list of available contexts for this key.
    ///
    ///
    /// Always sent by the API.
    pub context: Option<String>,
    /// Determines whether the key can be used by the requesting agent.
    ///
    /// Returns false if one of the following conditions is met:
    ///   - Key has no lookups remaining
    ///   - Daily limit has been reached on the key
    ///   - Daily individual limit has been reached
    ///   - Key is not being used via an authorised URL
    ///   - (Sublicensed key only) Key has no valid licensee attached
    ///   - (Sublicensed key only) Key is not being used via an authorised URL specified by licensee
    ///
    ///
    /// Always sent by the API.
    pub available: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKey {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            contexts: crate::runtime::take(&mut m, "contexts"),
            context: crate::runtime::take(&mut m, "context"),
            available: crate::runtime::take(&mut m, "available"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "contexts", &self.contexts);
        crate::runtime::put(&mut m, "context", &self.context);
        crate::runtime::put(&mut m, "available", &self.available);
        m
    }
}

crate::runtime::object_serde!(ApiKey);
