// Generated from the OpenAPI spec. Do not edit.

/// API Key Details
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyDetails {
    /// A name for the key
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// A list of available contexts for a key
    ///
    /// Always sent by the API.
    pub contexts: Option<Vec<super::AvailableContext>>,
    /// Always sent by the API.
    pub lookups_remaining: Option<i64>,
    /// API Key Daily Limit
    ///
    /// Always sent by the API.
    pub daily_limit: Option<super::ApiKeyDailyLimit>,
    /// API Key Monthly Limit
    ///
    /// Always sent by the API.
    pub monthly_limit: Option<super::ApiKeyMonthlyLimit>,
    /// API Key Individual Limit
    ///
    /// Always sent by the API.
    pub individual_limit: Option<super::ApiKeyIndividualLimit>,
    /// A list of allowed URLs. An empty list disables the check.
    ///
    /// A request is allowed when its `Origin` or `Referer` header matches an entry. Use one of these formats:
    ///
    /// - `https://www.example.com` allows one site. Scheme and host must match
    /// - `*.example.com` allows the domain and all its subdomains
    ///
    /// See [Allowed URLs](https://docs.ideal-postcodes.co.uk/docs/guides/allowed-urls).
    ///
    /// Always sent by the API.
    pub allowed_urls: Option<Vec<String>>,
    /// Number of days to preserve personal data stored in your key usage history. Set to 0 to prevent personal data storage
    ///
    /// Always sent by the API.
    pub redact_days: Option<i64>,
    /// API Key Notifications
    ///
    /// Always sent by the API.
    pub notifications: Option<super::ApiKeyNotifications>,
    /// Indicates which datasets are available and added by default to the address responses
    ///
    /// Always sent by the API.
    pub datasets: Option<super::ApiKeyDatasets>,
    /// Automated top-up status
    ///
    /// Always sent by the API.
    pub automated_topups: Option<super::ApiKeyAutomatedTopup>,
    /// Current balance purchases attached to key.
    ///
    /// Always sent by the API.
    pub current_purchases: Option<Vec<super::ApiKeyCurrentPurchase>>,
    /// Accept IP addresses forwarded in the `IDPC-Source-IP` header
    ///
    /// Always sent by the API.
    pub ip_forwarding: Option<bool>,
    /// Whether the key is enrolled in the premier support programme and monitored closely by our devops team. Read-only; managed by our team.
    ///
    /// Always sent by the API.
    pub premier_support: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyDetails {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            name: crate::runtime::take(&mut m, "name"),
            contexts: crate::runtime::take(&mut m, "contexts"),
            lookups_remaining: crate::runtime::take(&mut m, "lookups_remaining"),
            daily_limit: crate::runtime::take(&mut m, "daily_limit"),
            monthly_limit: crate::runtime::take(&mut m, "monthly_limit"),
            individual_limit: crate::runtime::take(&mut m, "individual_limit"),
            allowed_urls: crate::runtime::take(&mut m, "allowed_urls"),
            redact_days: crate::runtime::take(&mut m, "redact_days"),
            notifications: crate::runtime::take(&mut m, "notifications"),
            datasets: crate::runtime::take(&mut m, "datasets"),
            automated_topups: crate::runtime::take(&mut m, "automated_topups"),
            current_purchases: crate::runtime::take(&mut m, "current_purchases"),
            ip_forwarding: crate::runtime::take(&mut m, "ip_forwarding"),
            premier_support: crate::runtime::take(&mut m, "premier_support"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "contexts", &self.contexts);
        crate::runtime::put(&mut m, "lookups_remaining", &self.lookups_remaining);
        crate::runtime::put(&mut m, "daily_limit", &self.daily_limit);
        crate::runtime::put(&mut m, "monthly_limit", &self.monthly_limit);
        crate::runtime::put(&mut m, "individual_limit", &self.individual_limit);
        crate::runtime::put(&mut m, "allowed_urls", &self.allowed_urls);
        crate::runtime::put(&mut m, "redact_days", &self.redact_days);
        crate::runtime::put(&mut m, "notifications", &self.notifications);
        crate::runtime::put(&mut m, "datasets", &self.datasets);
        crate::runtime::put(&mut m, "automated_topups", &self.automated_topups);
        crate::runtime::put(&mut m, "current_purchases", &self.current_purchases);
        crate::runtime::put(&mut m, "ip_forwarding", &self.ip_forwarding);
        crate::runtime::put(&mut m, "premier_support", &self.premier_support);
        m
    }
}

crate::runtime::object_serde!(ApiKeyDetails);
