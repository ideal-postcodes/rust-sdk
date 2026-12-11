// Generated from the OpenAPI spec. Do not edit.

/// API Key Batch Purchase
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyCurrentPurchase {
    /// `string` or `null` The date when this purchase will expire in simplified
    /// extended ISO format (ISO 8601). This is typically 365 days from the time
    /// of first use. This field will be `null` if the purchase has not yet been
    /// used.
    pub expires: Option<String>,
    /// Number of procured lookups from this purchase.
    ///
    /// Always sent by the API.
    pub purchased: Option<i64>,
    /// Number of consumed lookups off this purchase.
    ///
    /// Always sent by the API.
    pub consumed: Option<i64>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyCurrentPurchase {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            expires: crate::runtime::take(&mut m, "expires"),
            purchased: crate::runtime::take(&mut m, "purchased"),
            consumed: crate::runtime::take(&mut m, "consumed"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "expires", &self.expires);
        crate::runtime::put(&mut m, "purchased", &self.purchased);
        crate::runtime::put(&mut m, "consumed", &self.consumed);
        m
    }
}

crate::runtime::object_serde!(ApiKeyCurrentPurchase);
