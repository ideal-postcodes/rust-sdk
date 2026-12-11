// Generated from the OpenAPI spec. Do not edit.

/// Place Search Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PlaceResponse {
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub result: Option<super::PlaceResult>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PlaceResponse {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            code: crate::runtime::take(&mut m, "code"),
            message: crate::runtime::take(&mut m, "message"),
            result: crate::runtime::take(&mut m, "result"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "code", &self.code);
        crate::runtime::put(&mut m, "message", &self.message);
        crate::runtime::put(&mut m, "result", &self.result);
        m
    }
}

crate::runtime::object_serde!(PlaceResponse);
