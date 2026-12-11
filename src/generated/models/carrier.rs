// Generated from the OpenAPI spec. Do not edit.

/// Carrier Object
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Carrier {
    /// The [Mobile Country Code](https://en.wikipedia.org/wiki/Mobile_country_code) for the carrier.
    pub network_code: Option<String>,
    /// The full name of the carrier that number is associated with.
    pub name: Option<String>,
    /// Country that number is associated with. In ISO 3166-1 alpha-2 format.
    pub country: Option<String>,
    /// Type of network that number is associated with.
    pub network_type: Option<super::NetworkType>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Carrier {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            network_code: crate::runtime::take(&mut m, "network_code"),
            name: crate::runtime::take(&mut m, "name"),
            country: crate::runtime::take(&mut m, "country"),
            network_type: crate::runtime::take(&mut m, "network_type"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "network_code", &self.network_code);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "network_type", &self.network_type);
        m
    }
}

crate::runtime::object_serde!(Carrier);
