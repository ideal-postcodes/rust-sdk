// Generated from the OpenAPI spec. Do not edit.

/// DeleteLicenseeResponseResult
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct DeletedLicensee {
    /// Always sent by the API.
    pub deleted: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for DeletedLicensee {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            deleted: crate::runtime::take(&mut m, "deleted"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "deleted", &self.deleted);
        m
    }
}

crate::runtime::object_serde!(DeletedLicensee);
