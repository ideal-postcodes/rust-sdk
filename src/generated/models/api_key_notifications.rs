// Generated from the OpenAPI spec. Do not edit.

/// API Key Notifications
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyNotifications {
    /// A list of email addresses designated by you to receive notifications about this key.
    ///
    /// Always sent by the API.
    pub emails: Option<Vec<String>>,
    /// Indicates whether email notifications are enabled.
    ///
    /// Always sent by the API.
    pub enabled: Option<bool>,
    /// Balance threshold that triggers a reminder email. null means disabled.
    pub balance_threshold: Option<i64>,
    /// Send notice when balance hits zero.
    ///
    /// Always sent by the API.
    pub no_balance: Option<bool>,
    /// Send notice when rate limit is reached.
    ///
    /// Always sent by the API.
    pub limit_reached: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyNotifications {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            emails: crate::runtime::take(&mut m, "emails"),
            enabled: crate::runtime::take(&mut m, "enabled"),
            balance_threshold: crate::runtime::take(&mut m, "balance_threshold"),
            no_balance: crate::runtime::take(&mut m, "no_balance"),
            limit_reached: crate::runtime::take(&mut m, "limit_reached"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "emails", &self.emails);
        crate::runtime::put(&mut m, "enabled", &self.enabled);
        crate::runtime::put(&mut m, "balance_threshold", &self.balance_threshold);
        crate::runtime::put(&mut m, "no_balance", &self.no_balance);
        crate::runtime::put(&mut m, "limit_reached", &self.limit_reached);
        m
    }
}

crate::runtime::object_serde!(ApiKeyNotifications);
