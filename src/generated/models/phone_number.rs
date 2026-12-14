// Generated from the OpenAPI spec. Do not edit.

/// Phone Number Object
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PhoneNumber {
    /// `true`: the number is a valid phone number, described by the other fields
    ///
    /// Always sent by the API.
    pub valid: Option<bool>,
    /// Phone number formatted to local standard
    ///
    /// Always sent by the API.
    pub national_format: Option<String>,
    /// Phone number formatted to international standard
    ///
    /// Always sent by the API.
    pub international_format: Option<String>,
    /// Country code in 3-letter ISO format
    ///
    /// Always sent by the API.
    pub iso_country: Option<String>,
    /// Country code in 2-letter ISO format
    ///
    /// Always sent by the API.
    pub iso_country_2: Option<String>,
    /// Full country name
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// Representation of current phone carrier information like network code, name, country, network type
    pub current_carrier: Option<super::Carrier>,
    /// Representation of original phone carrier information like network code, name, country, network type
    pub original_carrier: Option<super::Carrier>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PhoneNumber {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            valid: crate::runtime::take(&mut m, "valid"),
            national_format: crate::runtime::take(&mut m, "national_format"),
            international_format: crate::runtime::take(&mut m, "international_format"),
            iso_country: crate::runtime::take(&mut m, "iso_country"),
            iso_country_2: crate::runtime::take(&mut m, "iso_country_2"),
            country: crate::runtime::take(&mut m, "country"),
            current_carrier: crate::runtime::take(&mut m, "current_carrier"),
            original_carrier: crate::runtime::take(&mut m, "original_carrier"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "valid", &self.valid);
        crate::runtime::put(&mut m, "national_format", &self.national_format);
        crate::runtime::put(&mut m, "international_format", &self.international_format);
        crate::runtime::put(&mut m, "iso_country", &self.iso_country);
        crate::runtime::put(&mut m, "iso_country_2", &self.iso_country_2);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "current_carrier", &self.current_carrier);
        crate::runtime::put(&mut m, "original_carrier", &self.original_carrier);
        m
    }
}

crate::runtime::object_serde!(PhoneNumber);
