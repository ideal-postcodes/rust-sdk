// Generated from the OpenAPI spec. Do not edit.

/// ECAD is the Eircode Address Database. It carries every ECAF postal address element plus GeoDirectory identifiers, building and organisation attributes, administrative area references and An Post sorting information. English and Irish language versions of each address are indexed separately and distinguished by `language`.
///
/// Unavailable elements are returned as an empty string, never `null`.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct EcadAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// 3 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// Language represented by 2 letter ISO Code (639-1)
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
    /// Secondary thoroughfare are generally used to assist locating a primary thoroughfare.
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
    /// The post town is a significant element of the Postal Address, however it is not always populated in an address. The official post office guide, Eolaí an Phoist, describes post towns in the following manner:
    ///
    /// "A provincial postal address may include the name of a town or village several miles distant, with which the addressee has little or no connection, and, in some places, especially if this residence happens to be near a county boundary, the name of the neighbouring county instead of the county in which he actually resides. The explanation is that the main mail despatches have to be sent for more detailed sub division to certain centres known as POST TOWNS, chosen because of their accessibility and convenience."
    ///
    /// Always sent by the API.
    pub tertiary_locality: Option<String>,
    /// One of the 26 Counties in the Republic of Ireland. These counties are sub-national divisions used for the purposes of administrative, geographical and political demarcation. Post County is the County associated with the Post Town, not the geographic county in which the building is located. The Post County is normally used as part of the Postal Address with some exceptions e.g. Dublin Postal Districts where the Post County is not used and some Post Towns (e.g. Tipperary, Kildare, etc.) that have the same name as the Post County.
    ///
    /// Always sent by the API.
    pub post_county: Option<String>,
    /// The seven character Eircode has an A65 F4E2 format. The Eircode is a mandatory address element. The last line of a Postal Address will contain the Eircode, displayed with a space. e.g. `A65 F4E2`.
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
    /// Unique ECAD identifier for the postal address. Up to 10 digits.
    pub ecad_id: Option<String>,
    /// GeoDirectory identifier for the organisation. Empty string if the address has no organisation.
    pub organisation_id: Option<String>,
    /// GeoDirectory identifier for the address point.
    pub address_point_id: Option<String>,
    /// GeoDirectory identifier for the building.
    pub building_id: Option<String>,
    /// GeoDirectory identifier for the building group. Empty string if the address has no building group.
    pub building_group_id: Option<String>,
    /// GeoDirectory identifier for the primary thoroughfare.
    pub primary_thoroughfare_id: Option<String>,
    /// GeoDirectory identifier for the secondary thoroughfare. Empty string if the address has no secondary thoroughfare.
    pub secondary_thoroughfare_id: Option<String>,
    /// GeoDirectory identifier for the primary locality. Empty string if the address has no primary locality.
    pub primary_locality_id: Option<String>,
    /// GeoDirectory identifier for the secondary locality. Empty string if the address has no secondary locality.
    pub secondary_locality_id: Option<String>,
    /// The name of the post town associated with the premises for postal delivery purposes. Returned in the language given by `language`, and mirrors `tertiary_locality` for this dataset.
    ///
    /// The post town is a significant element of the Postal Address, however it is not always populated in an address. The official post office guide, Eolaí an Phoist, describes post towns in the following manner:
    ///
    /// "A provincial postal address may include the name of a town or village several miles distant, with which the addressee has little or no connection, and, in some places, especially if this residence happens to be near a county boundary, the name of the neighbouring county instead of the county in which he actually resides. The explanation is that the main mail despatches have to be sent for more detailed sub division to certain centres known as post towns, chosen because of their accessibility and convenience."
    pub post_town: Option<String>,
    /// GeoDirectory identifier for the post town.
    pub post_town_id: Option<String>,
    /// GeoDirectory identifier for the post county. Empty string if the address has no post county.
    pub post_county_id: Option<String>,
    /// NUA means "non-unique address".
    ///
    /// The NUA field contains `true` when the address is a non-unique address, and `false` when it is a unique address.
    ///
    /// Ireland has a very high level of non-unique addresses (NUA), i.e. the address does not contain a unique building number or name. Approximately 35% of all Irish addresses are non-unique which equates to 600,000 addresses.
    ///
    /// The typical example of NUA addressing is where every address in a townland is the same. The way that post is delivered is by local knowledge of postal delivery personnel of which addressee lives in which house.
    ///
    /// N.B. For a NUA address, it is impossible to match to a unique record in the ECAD and assign an Eircode.
    pub nua: Option<bool>,
    /// Gaeltacht refers to a district where the Irish government recognises that the Irish language is the predominant language.
    ///
    /// Returns `true` if address is in a Gaeltacht area and `false` if not.
    pub gaeltacht: Option<bool>,
    /// Addresses points can assume one of the following values:
    ///
    /// - Residential Address Point. This type of address point has one residential addresses associated with it.
    /// - Non-Residential Address Point. This type of address point has one or more non-residential address (business, club or other organisation) associated with it.
    /// - Mixed Address Point. This is a special case where the residential and non residential addresses in the building are essentially the same address. The typical example is a farm house on an active farm. It is important to note that this is a special case. In general a building with both residential and non-residential addresses (e.g. an apartment over a shop) will receive two address points, one commercial and one residential, and hence two Eircodes.
    ///
    /// Buildings can contain multiple address points of type Residential and/or Non-Residential.
    pub address_type: Option<String>,
    /// The building type can assume one of the following values:
    ///
    /// - Single Occupancy Residential Building. This type of building contains one residential address.
    /// - Multi Occupancy Residential Building. This type of building contains multiple residential addresses.
    /// - Single Occupancy Non-Residential Building. This type of building contains one non-residential address (business, club or other organisation).
    /// - Multi Occupancy Non-Residential Building. This type of building contains multiple non-residential addresses (business, club or other organisation).
    /// - Multi Occupancy Mixed Use Building. This type of building contains multiple residential and non- residential addresses.
    ///
    /// Buildings can also have a more specific address types such as a Hospital, School, Shopping Centre, etc.
    pub building_address_type: Option<String>,
    /// The building group type can be:
    ///
    /// - Residential Building Group. This type of building group contains buildings with residential addresses only.
    /// - Non-Residential Building Group This type of building group contains buildings with non-residential addresses (business, club or other organisation) only.
    /// - Mixed Building Group. This type of building group contains buildings with residential and non-residential addresses. Can also have a more specific address type such as a Hospital, School, Shopping Centre, etc.
    ///
    /// Building groups can also have a more specific address type such as a Hospital, School, Shopping Centre, etc.
    pub building_group_address_type: Option<String>,
    /// The locality type can be:
    ///   - Rural Locality. This is generally a townland.
    ///   - Industrial Estate. Industrial Estate, Industrial Park, Business Campus, etc.
    ///   - Shopping District. Shopping Centre.
    ///   - Housing Estate. Residential Housing Estate.
    ///   - Village. Based on Census 2011 population \< 1,500.
    ///   - Town. Based on Census 2011 population > 1,500.
    ///   - Urban Area. Wholly within a village/town/city e.g. Rathmines.
    ///   - Suburban Locality. This is an area that is both rural and urban, as it is both a townland, and also an area name applied to houses in a town, as the town has extended partially into the townland.
    ///
    /// Where the locality is also the post town, the type can be:
    ///   - Village. Based on Census 2011 population \< 1,500
    ///   - Town. Based on Census 2011 population > 1,500
    ///   - Postal District. Dublin 1 to 24
    ///   - City. Dublin, Cork, Limerick, Galway or Waterford
    pub primary_locality_address_type: Option<String>,
    /// The locality type can be:
    ///   - Rural Locality. This is generally a townland.
    ///   - Industrial Estate. Industrial Estate, Industrial Park, Business Campus, etc.
    ///   - Shopping District. Shopping Centre.
    ///   - Housing Estate. Residential Housing Estate.
    ///   - Village. Based on Census 2011 population \< 1,500.
    ///   - Town. Based on Census 2011 population > 1,500.
    ///   - Urban Area. Wholly within a village/town/city e.g. Rathmines.
    ///   - Suburban Locality. This is an area that is both rural and urban, as it is both a townland, and also an area name applied to houses in a town, as the town has extended partially into the townland.
    ///
    /// Where the locality is also the post town, the type can be:
    ///   - Village. Based on Census 2011 population \< 1,500
    ///   - Town. Based on Census 2011 population > 1,500
    ///   - Postal District. Dublin 1 to 24
    ///   - City. Dublin, Cork, Limerick, Galway or Waterford
    pub secondary_locality_address_type: Option<String>,
    /// Describes the type of building, e.g. detached, semi-detached, bungalow.
    pub building_type: Option<String>,
    /// A Yes/No field, indicating whether or not the building is a holiday home. Empty string if unknown.
    pub holiday_home: Option<super::HolidayHome>,
    /// A Yes/No field, indicating whether or not the building is under construction. Empty string if unknown.
    pub under_construction: Option<super::UnderConstruction>,
    /// Can be one of:
    ///
    /// - `R` Residential
    /// - `C` Commercial
    /// - `B` Both
    /// - `U` Unknown
    ///
    /// Empty string if the building carries no use information.
    pub building_use: Option<super::BuildingUse>,
    /// A Yes/No field, indicating whether the building is vacant. Empty string if unknown.
    pub vacant: Option<super::Vacant>,
    /// A Yes/No field, indicating whether the organisation is vacant. Empty string if unknown or the address has no organisation.
    pub org_vacant: Option<super::OrgVacant>,
    /// The NACE Code for the Category.
    pub nace_code: Option<String>,
    /// Name of the NACE Category
    pub nace_category: Option<String>,
    /// Name of local authority
    pub local_authority: Option<String>,
    /// Unique Identifier for the Electoral Division, from the 2017 data.
    ///
    /// Electoral Divisions are legally defined administrative areas in Ireland. There are 3,441 Electoral Divisions, each a sub-division of a County.
    ///
    /// Note that this field is subject to breaking changes if a new generation of government data IDs is released. Currently this uses 2017 IDs. Contact us to be notified ahead of this change.
    pub ded_id: Option<String>,
    /// Unique Identifier for the Small Area, from the 2017 data.
    ///
    /// Small Area boundaries are sub-divisions of Electoral Divisions. A normal Small Area comprises approximately 80-120 dwellings, created by the National Institute of Regional and Spatial Analysis (NIRSA) on behalf of Ordnance Survey Ireland (OSi) in consultation with the Central Statistics Office (CSO).
    ///
    /// Note that this field is subject to breaking changes if a new generation of government data IDs is released. Currently this uses 2017 IDs. Contact us to be notified ahead of this change.
    pub small_area_id: Option<String>,
    /// Unique Identifier for the townland, from the 2017 data.
    ///
    /// A townland is a small geographical division of land commonly used in Ireland, and the building block for higher-level Electoral Divisions. Townland names may not be unique within a County.
    ///
    /// Note that this field is subject to breaking changes if a new generation of government data IDs is released. Currently this uses 2017 IDs. Contact us to be notified ahead of this change.
    pub townland_id: Option<String>,
    /// Unique Identifier for the Gaeltacht area, from the 2017 data. There are 7 Gaeltacht areas. Empty string if the address is not in a Gaeltacht.
    ///
    /// Note that this field is subject to breaking changes if a new generation of government data IDs is released. Currently this uses 2017 IDs. Contact us to be notified ahead of this change.
    pub gaeltacht_id: Option<String>,
    /// An Post sorting information.
    pub postaim_presort_61: Option<String>,
    /// An Post sorting information.
    pub postaim_presort_152: Option<String>,
    /// An Post publicity post zone information.
    pub publicity_post_zone: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for EcadAddress {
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
            ecad_id: crate::runtime::take(&mut m, "ecad_id"),
            organisation_id: crate::runtime::take(&mut m, "organisation_id"),
            address_point_id: crate::runtime::take(&mut m, "address_point_id"),
            building_id: crate::runtime::take(&mut m, "building_id"),
            building_group_id: crate::runtime::take(&mut m, "building_group_id"),
            primary_thoroughfare_id: crate::runtime::take(&mut m, "primary_thoroughfare_id"),
            secondary_thoroughfare_id: crate::runtime::take(&mut m, "secondary_thoroughfare_id"),
            primary_locality_id: crate::runtime::take(&mut m, "primary_locality_id"),
            secondary_locality_id: crate::runtime::take(&mut m, "secondary_locality_id"),
            post_town: crate::runtime::take(&mut m, "post_town"),
            post_town_id: crate::runtime::take(&mut m, "post_town_id"),
            post_county_id: crate::runtime::take(&mut m, "post_county_id"),
            nua: crate::runtime::take(&mut m, "nua"),
            gaeltacht: crate::runtime::take(&mut m, "gaeltacht"),
            address_type: crate::runtime::take(&mut m, "address_type"),
            building_address_type: crate::runtime::take(&mut m, "building_address_type"),
            building_group_address_type: crate::runtime::take(
                &mut m,
                "building_group_address_type",
            ),
            primary_locality_address_type: crate::runtime::take(
                &mut m,
                "primary_locality_address_type",
            ),
            secondary_locality_address_type: crate::runtime::take(
                &mut m,
                "secondary_locality_address_type",
            ),
            building_type: crate::runtime::take(&mut m, "building_type"),
            holiday_home: crate::runtime::take(&mut m, "holiday_home"),
            under_construction: crate::runtime::take(&mut m, "under_construction"),
            building_use: crate::runtime::take(&mut m, "building_use"),
            vacant: crate::runtime::take(&mut m, "vacant"),
            org_vacant: crate::runtime::take(&mut m, "org_vacant"),
            nace_code: crate::runtime::take(&mut m, "nace_code"),
            nace_category: crate::runtime::take(&mut m, "nace_category"),
            local_authority: crate::runtime::take(&mut m, "local_authority"),
            ded_id: crate::runtime::take(&mut m, "ded_id"),
            small_area_id: crate::runtime::take(&mut m, "small_area_id"),
            townland_id: crate::runtime::take(&mut m, "townland_id"),
            gaeltacht_id: crate::runtime::take(&mut m, "gaeltacht_id"),
            postaim_presort_61: crate::runtime::take(&mut m, "postaim_presort_61"),
            postaim_presort_152: crate::runtime::take(&mut m, "postaim_presort_152"),
            publicity_post_zone: crate::runtime::take(&mut m, "publicity_post_zone"),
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
        crate::runtime::put(&mut m, "ecad_id", &self.ecad_id);
        crate::runtime::put(&mut m, "organisation_id", &self.organisation_id);
        crate::runtime::put(&mut m, "address_point_id", &self.address_point_id);
        crate::runtime::put(&mut m, "building_id", &self.building_id);
        crate::runtime::put(&mut m, "building_group_id", &self.building_group_id);
        crate::runtime::put(
            &mut m,
            "primary_thoroughfare_id",
            &self.primary_thoroughfare_id,
        );
        crate::runtime::put(
            &mut m,
            "secondary_thoroughfare_id",
            &self.secondary_thoroughfare_id,
        );
        crate::runtime::put(&mut m, "primary_locality_id", &self.primary_locality_id);
        crate::runtime::put(&mut m, "secondary_locality_id", &self.secondary_locality_id);
        crate::runtime::put(&mut m, "post_town", &self.post_town);
        crate::runtime::put(&mut m, "post_town_id", &self.post_town_id);
        crate::runtime::put(&mut m, "post_county_id", &self.post_county_id);
        crate::runtime::put(&mut m, "nua", &self.nua);
        crate::runtime::put(&mut m, "gaeltacht", &self.gaeltacht);
        crate::runtime::put(&mut m, "address_type", &self.address_type);
        crate::runtime::put(&mut m, "building_address_type", &self.building_address_type);
        crate::runtime::put(
            &mut m,
            "building_group_address_type",
            &self.building_group_address_type,
        );
        crate::runtime::put(
            &mut m,
            "primary_locality_address_type",
            &self.primary_locality_address_type,
        );
        crate::runtime::put(
            &mut m,
            "secondary_locality_address_type",
            &self.secondary_locality_address_type,
        );
        crate::runtime::put(&mut m, "building_type", &self.building_type);
        crate::runtime::put(&mut m, "holiday_home", &self.holiday_home);
        crate::runtime::put(&mut m, "under_construction", &self.under_construction);
        crate::runtime::put(&mut m, "building_use", &self.building_use);
        crate::runtime::put(&mut m, "vacant", &self.vacant);
        crate::runtime::put(&mut m, "org_vacant", &self.org_vacant);
        crate::runtime::put(&mut m, "nace_code", &self.nace_code);
        crate::runtime::put(&mut m, "nace_category", &self.nace_category);
        crate::runtime::put(&mut m, "local_authority", &self.local_authority);
        crate::runtime::put(&mut m, "ded_id", &self.ded_id);
        crate::runtime::put(&mut m, "small_area_id", &self.small_area_id);
        crate::runtime::put(&mut m, "townland_id", &self.townland_id);
        crate::runtime::put(&mut m, "gaeltacht_id", &self.gaeltacht_id);
        crate::runtime::put(&mut m, "postaim_presort_61", &self.postaim_presort_61);
        crate::runtime::put(&mut m, "postaim_presort_152", &self.postaim_presort_152);
        crate::runtime::put(&mut m, "publicity_post_zone", &self.publicity_post_zone);
        m
    }
}

crate::runtime::object_serde!(EcadAddress);
