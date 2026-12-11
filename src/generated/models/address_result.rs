// Generated from the OpenAPI spec. Do not edit.

/// AddressResponseResult
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AddressResult {
    /// List of matching addresses
    ///
    ///
    /// Always sent by the API.
    pub hits: Option<Vec<super::AddressListItem>>,
    /// Always sent by the API.
    pub total: Option<i64>,
    /// Always sent by the API.
    pub limit: Option<i64>,
    /// Always sent by the API.
    pub page: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AddressResult {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            hits: crate::runtime::take(&mut m, "hits"),
            total: crate::runtime::take(&mut m, "total"),
            limit: crate::runtime::take(&mut m, "limit"),
            page: crate::runtime::take(&mut m, "page"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "hits", &self.hits);
        crate::runtime::put(&mut m, "total", &self.total);
        crate::runtime::put(&mut m, "limit", &self.limit);
        crate::runtime::put(&mut m, "page", &self.page);
        m
    }
}

crate::runtime::object_serde!(AddressResult);
