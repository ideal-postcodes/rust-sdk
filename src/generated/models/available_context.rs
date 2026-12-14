// Generated from the OpenAPI spec. Do not edit.

/// AvailableContext
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AvailableContext {
    /// 3-letter ISO code
    ///
    /// Always sent by the API.
    pub iso_3: Option<String>,
    /// 2-letter ISO code
    ///
    /// Always sent by the API.
    pub iso_2: Option<String>,
    /// Country descriptor to show in an address autocomplete widget
    ///
    ///
    /// Always sent by the API.
    pub description: Option<String>,
    /// Emoji text icon
    ///
    /// Always sent by the API.
    pub emoji: Option<String>,
    /// Indicates availability of reverse geolocation search
    ///
    ///
    /// Always sent by the API.
    pub rgeo: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AvailableContext {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            iso_3: crate::runtime::take(&mut m, "iso_3"),
            iso_2: crate::runtime::take(&mut m, "iso_2"),
            description: crate::runtime::take(&mut m, "description"),
            emoji: crate::runtime::take(&mut m, "emoji"),
            rgeo: crate::runtime::take(&mut m, "rgeo"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "iso_3", &self.iso_3);
        crate::runtime::put(&mut m, "iso_2", &self.iso_2);
        crate::runtime::put(&mut m, "description", &self.description);
        crate::runtime::put(&mut m, "emoji", &self.emoji);
        crate::runtime::put(&mut m, "rgeo", &self.rgeo);
        m
    }
}

crate::runtime::object_serde!(AvailableContext);
