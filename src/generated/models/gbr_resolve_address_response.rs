// Generated from the OpenAPI spec. Do not edit.

/// Address Resolution Response (GBR)
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GbrResolveAddressResponse {
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// The standard Ideal Postcodes address, which maps both UK and International addresses.
    ///
    /// Its fields follow the layout UK address databases typically use, and much of it reflects Royal Mail's Postcode Address File, the UK's primary address database.
    ///
    /// The API converts non-UK addresses into the same UK layout so international addresses will also seamlessly insert into a standard address database. Fidelity to the local details is retained with the `native` address field.
    ///
    /// Pay attention to the address lines (`line_1`, `line_2` and `line_3`), post town, postcode, county and country. Together they are all you need to identify an address uniquely, in the UK or as an international address.
    ///
    /// For international addresses, cities map to `post_town` and states map to `county`.
    ///
    /// Every address carries a `native` object: the raw record from its source dataset, exactly as the dataset supplies it, with local detail the standard fields cannot hold. E.g.
    ///
    /// - ECAD records say whether an address sits in a Gaeltacht (Irish-speaking) district and whether the building is residential or commercial
    /// - USPS records carry the carrier route and congressional district
    /// - Kadaster records carry the floor area, year of completion and use (residential, office, retail)
    ///
    /// The postcode and address list endpoints return the older `AddressListItem` shape instead, where `native` is absent for the Royal Mail PAF family.
    ///
    /// Always sent by the API.
    pub result: Option<super::Address>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for GbrResolveAddressResponse {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            code: crate::runtime::take(&mut m, "code"),
            message: crate::runtime::take(&mut m, "message"),
            result: crate::runtime::take(&mut m, "result"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "code", &self.code);
        crate::runtime::put(&mut m, "message", &self.message);
        crate::runtime::put(&mut m, "result", &self.result);
        m
    }
}

crate::runtime::object_serde!(GbrResolveAddressResponse);
