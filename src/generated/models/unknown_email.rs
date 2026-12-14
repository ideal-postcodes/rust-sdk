// Generated from the OpenAPI spec. Do not edit.

/// Unknown Email Object
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct UnknownEmail {
    /// `unknown`: the address could not be checked. Every other field is null and `suggestions` is empty
    ///
    /// Always sent by the API.
    pub result: Option<String>,
    /// Deliverability is not known
    pub deliverable: Option<serde_json::Value>,
    /// Disposability is not known
    pub disposable: Option<serde_json::Value>,
    /// Free email provider is not known
    pub free: Option<serde_json::Value>,
    /// Role is not known
    pub role: Option<serde_json::Value>,
    /// Catch-all status is not known
    pub catchall: Option<serde_json::Value>,
    /// Suggestions will be empty
    ///
    /// Always sent by the API.
    pub suggestions: Option<Vec<String>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for UnknownEmail {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            result: crate::runtime::take(&mut m, "result"),
            deliverable: crate::runtime::take(&mut m, "deliverable"),
            disposable: crate::runtime::take(&mut m, "disposable"),
            free: crate::runtime::take(&mut m, "free"),
            role: crate::runtime::take(&mut m, "role"),
            catchall: crate::runtime::take(&mut m, "catchall"),
            suggestions: crate::runtime::take(&mut m, "suggestions"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "result", &self.result);
        crate::runtime::put(&mut m, "deliverable", &self.deliverable);
        crate::runtime::put(&mut m, "disposable", &self.disposable);
        crate::runtime::put(&mut m, "free", &self.free);
        crate::runtime::put(&mut m, "role", &self.role);
        crate::runtime::put(&mut m, "catchall", &self.catchall);
        crate::runtime::put(&mut m, "suggestions", &self.suggestions);
        m
    }
}

crate::runtime::object_serde!(UnknownEmail);
