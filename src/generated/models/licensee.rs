// Generated from the OpenAPI spec. Do not edit.

/// Licensee
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Licensee {
    /// An immutable ID provided for every licensee. Primarily used for paginated list requests.
    ///
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Uniquely identifies a licensee for a key.
    ///
    /// Required to perform paid lookups for a specific licensee. Typically begins `sl_`.
    ///
    ///
    /// Always sent by the API.
    pub key: Option<String>,
    /// Timestamp for when the licensee was created
    ///
    /// Always sent by the API.
    pub created_at: Option<String>,
    /// Licensee individual or organisation name
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// Licensee's first, second and third line address as well as post town concatenated by commas
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// Licensee's postcode
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// A list of allowed URLs. An empty list disables the check.
    ///
    /// A request is allowed when its `Origin` or `Referer` header matches an entry. Use one of these formats:
    ///
    /// - `https://www.example.com` allows one site. Scheme and host must match
    /// - `*.example.com` allows the domain and all its subdomains
    ///
    /// Always sent by the API.
    pub whitelist: Option<Vec<String>>,
    /// Always sent by the API.
    pub daily: Option<super::LicenseeDailyUsage>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Licensee {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            key: crate::runtime::take(&mut m, "key"),
            created_at: crate::runtime::take(&mut m, "createdAt"),
            name: crate::runtime::take(&mut m, "name"),
            address: crate::runtime::take(&mut m, "address"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            whitelist: crate::runtime::take(&mut m, "whitelist"),
            daily: crate::runtime::take(&mut m, "daily"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "key", &self.key);
        crate::runtime::put(&mut m, "createdAt", &self.created_at);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "whitelist", &self.whitelist);
        crate::runtime::put(&mut m, "daily", &self.daily);
        m
    }
}

crate::runtime::object_serde!(Licensee);
