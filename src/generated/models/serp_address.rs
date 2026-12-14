// Generated from the OpenAPI spec. Do not edit.

/// A Canadian address matched against Canada Post address data, refreshed monthly.
///
/// Conventions:
///
/// - Returned only for a matched address. The record has no stable identifier.
/// - Values are upper case ASCII as Canada Post data spells them. Accents are not returned (`MONTREAL`), and French street types and directions come back in English form after the street name (`NOTRE-DAME ST E`).
/// - No field is null. A value not present is an empty string `""`.
/// - Validation corrects and assigns postal codes, but a matched address with a correct postal code can still carry the municipality as submitted.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SerpAddress {
    /// Identifies the address as validated against Canada Post data
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// Standardised delivery address line: civic number and street (`100 QUEEN ST W`). A unit number submitted on the first address line stays on this line.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address_line: Option<String>,
    /// Standardised last line: municipality, province code and postal code (`TORONTO ON M5H 2N2`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub last_line: Option<String>,
    /// Municipality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub municipality: Option<String>,
    /// Two letter province or territory code (`ON`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub province_code: Option<String>,
    /// Postal code, with a space between the forward sortation area and the local delivery unit (`M5H 2N2`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub postal_code: Option<String>,
    /// Civic number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub civic_number: Option<String>,
    /// Unit or suite number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub unit_number: Option<String>,
    /// Street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub street_name: Option<String>,
    /// Street type (`ST`, `AVE`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub street_type: Option<String>,
    /// Street direction following the street name (`W`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub street_direction: Option<String>,
    /// What validation changed or added. Empty array `[]` when nothing changed.
    ///
    ///
    /// Always sent by the API.
    pub codes: Option<Vec<super::Codes>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for SerpAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            address_line: crate::runtime::take(&mut m, "address_line"),
            last_line: crate::runtime::take(&mut m, "last_line"),
            municipality: crate::runtime::take(&mut m, "municipality"),
            province_code: crate::runtime::take(&mut m, "province_code"),
            postal_code: crate::runtime::take(&mut m, "postal_code"),
            civic_number: crate::runtime::take(&mut m, "civic_number"),
            unit_number: crate::runtime::take(&mut m, "unit_number"),
            street_name: crate::runtime::take(&mut m, "street_name"),
            street_type: crate::runtime::take(&mut m, "street_type"),
            street_direction: crate::runtime::take(&mut m, "street_direction"),
            codes: crate::runtime::take(&mut m, "codes"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "country_iso_2", &self.country_iso_2);
        crate::runtime::put(&mut m, "address_line", &self.address_line);
        crate::runtime::put(&mut m, "last_line", &self.last_line);
        crate::runtime::put(&mut m, "municipality", &self.municipality);
        crate::runtime::put(&mut m, "province_code", &self.province_code);
        crate::runtime::put(&mut m, "postal_code", &self.postal_code);
        crate::runtime::put(&mut m, "civic_number", &self.civic_number);
        crate::runtime::put(&mut m, "unit_number", &self.unit_number);
        crate::runtime::put(&mut m, "street_name", &self.street_name);
        crate::runtime::put(&mut m, "street_type", &self.street_type);
        crate::runtime::put(&mut m, "street_direction", &self.street_direction);
        crate::runtime::put(&mut m, "codes", &self.codes);
        m
    }
}

crate::runtime::object_serde!(SerpAddress);
