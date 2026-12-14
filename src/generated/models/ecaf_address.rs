// Generated from the OpenAPI spec. Do not edit.

/// ECAF is the Eircode Address File, which holds one record per Irish postal address. English and Irish language versions of each address are indexed separately and distinguished by `language`.
///
/// Unavailable elements are returned as an empty string, never `null`. ECAF carries no coordinates, so `longitude` and `latitude` are always empty strings - use `EcadAddress` for geolocated Irish addresses.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct EcafAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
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
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Sent values: `"en"`, `"ga"`.
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// Address Line 1
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Address Line 2
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Address Line 3
    ///
    /// Always sent by the API.
    pub line_3: Option<String>,
    /// Address Line 4
    ///
    /// Always sent by the API.
    pub line_4: Option<String>,
    /// Address Line 5
    ///
    /// Always sent by the API.
    pub line_5: Option<String>,
    /// Address Line 6
    ///
    /// Always sent by the API.
    pub line_6: Option<String>,
    /// Address Line 7
    ///
    /// Always sent by the API.
    pub line_7: Option<String>,
    /// Address Line 8
    ///
    /// Always sent by the API.
    pub line_8: Option<String>,
    /// Address Line 9
    ///
    /// Always sent by the API.
    pub line_9: Option<String>,
    /// The department or division within an organisation, e.g. `Accounts Department`. If the department element exists, then the organisation must also exist.
    ///
    /// Always sent by the API.
    pub department: Option<String>,
    /// Organisation name, e.g. `Oak Tree Limited`.
    ///
    /// Always sent by the API.
    pub organisation: Option<String>,
    /// The sub-building refers to an apartment, flat or unit within a building, e.g. `Flat 1`.
    ///
    /// Always sent by the API.
    pub sub_building_name: Option<String>,
    /// The name given to the building, e.g. `Rose Cottage`. Prepended by sub building, if any, when the sub building does not appear on a line to itself. The building name is omitted if it is the same as either the Organisation or Building Group.
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// A number associated with the whole building. The building number may have a numeric and an alphanumeric component, which are concatenated e.g. 2A, or alternatively will have a simple building number or a complex building number. The building number always relates to the whole building and not a sub-unit within it.
    /// A complex building number may be one of the following:
    ///   - Dual. Two numbers separated by '/' e.g. 63/64 = 63, 64
    ///   - Sequence. An odd or even sequence of numbers with lower and upper bound separated by an underscore '_' e.g. `1_5` = 1,3,5 and `2_6` = 2,4,6
    ///   - Range. A range of consecutive numbers with lower and upper bound separated by a dash '-' e.g. `63-66` = 63, 64, 65, 66
    ///
    /// The building number never appears on a line by itself and can prepend Building Group, Primary Thoroughfare or Primary Locality.
    ///
    /// Always sent by the API.
    pub building_number: Option<String>,
    /// A building group is a collection of buildings with a collective name, located on or near the same thoroughfare, e.g. `Marrian Terrace`.
    ///
    /// Always sent by the API.
    pub building_group: Option<String>,
    /// The name of the thoroughfare on which premises are located, e.g. `Griffith Road`. It may appear on a line by itself or be appended to either a sub building or building number.
    ///
    /// Addresses with thoroughfares can sometimes have the thoroughfare excluded where a Building Group exists, such as a Retail Centre or Business Park, and the thoroughfare is not part of the Postal Address.
    ///
    /// Always sent by the API.
    pub primary_thoroughfare: Option<String>,
    /// It is never present without a primary thoroughfare. The primary thoroughfare is dependent on the secondary thoroughfare and appears before the secondary thoroughfare in any address.
    ///
    /// Secondary thoroughfares are generally used to assist locating a primary thoroughfare.
    ///
    /// Always sent by the API.
    pub secondary_thoroughfare: Option<String>,
    /// First locality elements which can refer to areas, districts, industrial estates, towns, etc.
    ///
    /// The primary locality refers to the specific place the address is.
    ///
    /// In urban areas, the primary locality can be required to distinguish between two thoroughfares of the same name in the same district or town. Industrial estates with named thoroughfares are also held as localities. In rural areas the primary locality is generally a townland name.
    ///
    /// Always sent by the API.
    pub primary_locality: Option<String>,
    /// Never present without a primary locality. The secondary locality has a wider geographic scope than the primary locality.
    ///
    /// It is the secondary locality therefore which differentiates addresses with the same primary locality name within the same county.
    ///
    /// Secondary localities are more likely to be required for rural addresses.
    ///
    /// Second locality elements which can refer to areas, districts, industrial estates, towns, etc
    ///
    /// The secondary locality helps identify where the primary locality is located.
    ///
    /// Always sent by the API.
    pub secondary_locality: Option<String>,
    /// Also known as the Post Town.
    ///
    /// The name of the post town associated with the premises for postal delivery purposes. This includes Dublin Postal Districts "Dublin 1" to "Dublin 24".
    ///
    /// The post town is a significant element of the Postal Address, but it is not always populated in an address. The official post office guide, Eolaí an Phoist, describes post towns in the following manner:
    ///
    /// "A provincial postal address may include the name of a town or village several miles distant, with which the addressee has little or no connection, and, in some places, especially if this residence happens to be near a county boundary, the name of the neighbouring county instead of the county in which he actually resides. The explanation is that the main mail despatches have to be sent for more detailed sub division to certain centres known as POST TOWNS, chosen because of their accessibility and convenience."
    ///
    /// Always sent by the API.
    pub tertiary_locality: Option<String>,
    /// One of the 26 Counties in the Republic of Ireland. These counties are sub-national divisions used for the purposes of administrative, geographical and political demarcation. Post County is the County associated with the Post Town, not the geographic county in which the building is located. The Post County is normally used as part of the Postal Address with some exceptions e.g. Dublin Postal Districts where the Post County is not used and some Post Towns (e.g. Tipperary, Kildare, etc.) that have the same name as the Post County.
    ///
    /// Always sent by the API.
    pub post_county: Option<String>,
    /// The seven-character Eircode has an A65 F4E2 format. The Eircode is a mandatory address element. The last line of a Postal Address will contain the Eircode, displayed with a space. e.g. `A65 F4E2`.
    ///
    /// The Eircode is always the last line of a Postal Address generated within the state, e.g. if an address has four lines then the Eircode will be on its own on Address Line 5. For inbound international mail the country name IRELAND should be appended as the last line of the Postal Address.
    ///
    /// Always sent by the API.
    pub eircode: Option<String>,
    /// The address reference is the An Post GeoDirectory address reference identifier used by the Universal Service Provider.
    ///
    /// Always sent by the API.
    pub address_reference: Option<String>,
    /// The longitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. -0.1283983
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub longitude: Option<crate::StringOrNumber>,
    /// The latitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. `51.5083983`.
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub latitude: Option<crate::StringOrNumber>,
    /// The unique identifier in the ECAF is the `ecaf_id`. This unique identifier allows each address in the ECAF to be uniquely identified. It can also be used as an index once the data has been imported into a relational database. This is a numeric field that can store values from 0 to 2,147,483,647. It is represented as a number up to 10 digits long. All other fields in ECAF are alphanumeric.
    pub ecaf_id: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for EcafAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            country: crate::runtime::take(&mut m, "country"),
            language: crate::runtime::take(&mut m, "language"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            line_3: crate::runtime::take(&mut m, "line_3"),
            line_4: crate::runtime::take(&mut m, "line_4"),
            line_5: crate::runtime::take(&mut m, "line_5"),
            line_6: crate::runtime::take(&mut m, "line_6"),
            line_7: crate::runtime::take(&mut m, "line_7"),
            line_8: crate::runtime::take(&mut m, "line_8"),
            line_9: crate::runtime::take(&mut m, "line_9"),
            department: crate::runtime::take(&mut m, "department"),
            organisation: crate::runtime::take(&mut m, "organisation"),
            sub_building_name: crate::runtime::take(&mut m, "sub_building_name"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            building_number: crate::runtime::take(&mut m, "building_number"),
            building_group: crate::runtime::take(&mut m, "building_group"),
            primary_thoroughfare: crate::runtime::take(&mut m, "primary_thoroughfare"),
            secondary_thoroughfare: crate::runtime::take(&mut m, "secondary_thoroughfare"),
            primary_locality: crate::runtime::take(&mut m, "primary_locality"),
            secondary_locality: crate::runtime::take(&mut m, "secondary_locality"),
            tertiary_locality: crate::runtime::take(&mut m, "tertiary_locality"),
            post_county: crate::runtime::take(&mut m, "post_county"),
            eircode: crate::runtime::take(&mut m, "eircode"),
            address_reference: crate::runtime::take(&mut m, "address_reference"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            ecaf_id: crate::runtime::take(&mut m, "ecaf_id"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "country_iso_2", &self.country_iso_2);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "line_3", &self.line_3);
        crate::runtime::put(&mut m, "line_4", &self.line_4);
        crate::runtime::put(&mut m, "line_5", &self.line_5);
        crate::runtime::put(&mut m, "line_6", &self.line_6);
        crate::runtime::put(&mut m, "line_7", &self.line_7);
        crate::runtime::put(&mut m, "line_8", &self.line_8);
        crate::runtime::put(&mut m, "line_9", &self.line_9);
        crate::runtime::put(&mut m, "department", &self.department);
        crate::runtime::put(&mut m, "organisation", &self.organisation);
        crate::runtime::put(&mut m, "sub_building_name", &self.sub_building_name);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "building_number", &self.building_number);
        crate::runtime::put(&mut m, "building_group", &self.building_group);
        crate::runtime::put(&mut m, "primary_thoroughfare", &self.primary_thoroughfare);
        crate::runtime::put(
            &mut m,
            "secondary_thoroughfare",
            &self.secondary_thoroughfare,
        );
        crate::runtime::put(&mut m, "primary_locality", &self.primary_locality);
        crate::runtime::put(&mut m, "secondary_locality", &self.secondary_locality);
        crate::runtime::put(&mut m, "tertiary_locality", &self.tertiary_locality);
        crate::runtime::put(&mut m, "post_county", &self.post_county);
        crate::runtime::put(&mut m, "eircode", &self.eircode);
        crate::runtime::put(&mut m, "address_reference", &self.address_reference);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "ecaf_id", &self.ecaf_id);
        m
    }
}

crate::runtime::object_serde!(EcafAddress);
