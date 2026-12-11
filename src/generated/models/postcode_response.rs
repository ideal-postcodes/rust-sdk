// Generated from the OpenAPI spec. Do not edit.

/// Postcode Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PostcodeResponse {
    /// All addresses listed at the postcode.
    ///
    /// If Eircode is enabled, addresses for the Republic of Ireland will be returned in the English format.
    ///
    ///
    /// Always sent by the API.
    pub result: Option<Vec<super::AddressListItem>>,
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub page: Option<i64>,
    /// Always sent by the API.
    pub limit: Option<i64>,
    /// Always sent by the API.
    pub total: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PostcodeResponse {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            result: crate::runtime::take(&mut m, "result"),
            code: crate::runtime::take(&mut m, "code"),
            message: crate::runtime::take(&mut m, "message"),
            page: crate::runtime::take(&mut m, "page"),
            limit: crate::runtime::take(&mut m, "limit"),
            total: crate::runtime::take(&mut m, "total"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "result", &self.result);
        crate::runtime::put(&mut m, "code", &self.code);
        crate::runtime::put(&mut m, "message", &self.message);
        crate::runtime::put(&mut m, "page", &self.page);
        crate::runtime::put(&mut m, "limit", &self.limit);
        crate::runtime::put(&mut m, "total", &self.total);
        m
    }
}

crate::runtime::object_serde!(PostcodeResponse);
