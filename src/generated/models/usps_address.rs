// Generated from the OpenAPI spec. Do not edit.

/// The USPS ZIP + 4 record backing a `usps` address.
/// Carries the complete USPS field set for the delivery point, including elements the standard address format does not expose.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct UspsAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Identifies the address as sourced from USPS
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Sent values: `"American Samoa"`, `"Federated States of Micronesia"`, `"Guam"`, `"Marshall Islands"`, `"Northern Mariana Islands"`, `"Palau"`, `"Puerto Rico"`, `"United States"`, `"United States Virgin Islands"`.
    ///
    /// Always sent by the API.
    pub country: Option<super::Country>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"ASM"`, `"FSM"`, `"GUM"`, `"MHL"`, `"MNP"`, `"PLW"`, `"PRI"`, `"USA"`, `"VIR"`.
    ///
    /// Always sent by the API.
    pub country_iso: Option<super::CountryIso>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"AS"`, `"FM"`, `"GU"`, `"MH"`, `"MP"`, `"PR"`, `"PW"`, `"US"`, `"VI"`.
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<super::CountryIso2>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// A house, rural route, contract box or Post Office Box number. The numeric or alphanumeric component of an address preceding the street name. Often referred to as house number.
    ///
    /// Always sent by the API.
    pub primary_number: Option<String>,
    /// Number of the subunit, apartment, suite etc
    ///
    /// Always sent by the API.
    pub secondary_number: Option<String>,
    /// 4-digit ZIP add-on code.
    ///
    /// Always sent by the API.
    pub plus_4_code: Option<String>,
    /// The primary delivery line (usually the street address) of the address.
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Secondary delivery line of the address. Typically populated if the first line is the firm or building name.
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Last line of the address comprising city, state, ZIP Code and ZIP+4
    ///
    /// Always sent by the API.
    pub last_line: Option<String>,
    /// A 5-digit code that identifies a specific geographic delivery area. ZIP Codes can represent an area within a state, or a single building or company that has a very high mail volume.
    ///
    /// Always sent by the API.
    pub zip_code: Option<String>,
    /// Nine-digit code that identifies a small geographic delivery area that is serviceable by a single carrier; appears in the last line of the address on a mail piece.
    ///
    /// Always sent by the API.
    pub zip_plus_4_code: Option<String>,
    /// Field that contains a number that uniquely identifies a record; used to identify the base record to which an add or delete transaction is being directed. The Update Key Number field is used only when applying transactions to the base file; it is not used in address matching and remains fixed for the life of the record. The field is alphanumeric and consists of the database segment code (V1, V2, W1, W2, X1, X2, Y1, Y2, Z1 or Z2) and eight characters containing an alphanumeric value ranging from 00000001 to AAAAAAAA.
    ///
    /// Always sent by the API.
    pub update_key_number: Option<String>,
    /// An alphabetic value that identifies the type of data in the record. - G = General delivery (5-Digit ZIP, ZIP + 4 and Carrier Route products) - H = High-rise (ZIP + 4 only) - F = Firm (ZIP + 4 only) - S = Street (5-Digit ZIP, ZIP + 4 and Carrier Route products) - P = PO Box (5-Digit ZIP, ZIP + 4 and Carrier Route products) - R = Rural route/contract (5-Digit ZIP, ZIP + 4 and Carrier Route products) - M = Multi-carrier (Carrier Route product only)
    ///
    /// Always sent by the API.
    pub record_type_code: Option<super::RecordTypeCode>,
    /// A 4-character ID identifying the postal route for the address.
    /// The first character indicates the route type. Specifically:
    /// - "B" indicates PO Box
    /// - "H" indicates highway
    /// - "C" indicates city
    /// - "G" indicates general
    /// - "R" indicates rural
    ///
    /// Always sent by the API.
    pub carrier_route_id: Option<String>,
    /// A geographic direction that precedes the street name.
    ///
    /// Always sent by the API.
    pub street_pre_directional_abbreviation: Option<String>,
    /// The official name of a street as assigned by a local governing authority. The Street Name field contains only the street name and does not include directionals (EAST, WEST, etc.) or suffixes (ST, DR, BLVD, etc.). This element may also contain literals, such as PO BOX, GENERAL DELIVERY, USS, PSC or UNIT.
    ///
    /// Always sent by the API.
    pub street_name: Option<String>,
    /// Code that is the standard USPS abbreviation for the trailing designator in a street address.
    ///
    /// Always sent by the API.
    pub street_suffix_abbreviation: Option<String>,
    /// A geographic direction that follows the street name.
    ///
    /// Always sent by the API.
    pub street_post_directional_abbreviation: Option<String>,
    /// The name of a company, building, apartment complex, shopping center or other distinguishing secondary address information.
    /// This field is normally used with firm and highrise records but may also contain literals such as “Postmaster” or “United States Postal Service.”
    ///
    /// Always sent by the API.
    pub building_or_firm_name: Option<String>,
    /// A descriptive code used to identify the type of address secondary range information in the Address Secondary Range field.
    /// This code may be useful in address matching, e.g., the secondary address numbers may indicate apartment, suite or trailer numbers.
    ///
    /// Always sent by the API.
    pub address_secondary_abbreviation: Option<String>,
    /// Code that specifies whether a record is a base (preferred) or alternate record.
    /// Base records (represented as "B") can represent a range of addresses or an individual address, such as a firm record, while alternate records (represented as "A") are individual delivery points. Base records are generally preferred over alternate records.
    /// Government deliveries will only be listed on alternate records with the appropriate government building indicator (federal, state or city) set.
    ///
    /// Always sent by the API.
    pub base_alternate_code: Option<super::BaseAlternateCode>,
    /// The Locatable Address Conversion Service (LACS) indicator describes records that have been converted to the LACS system (a product/system in a different USPS® product line that allows mailers to identify and convert a rural route address to a city-style address). Rural route and some city addresses are being modified to city-style addresses so that emergency services (e.g., ambulances, police) can find these addresses more efficiently.
    /// - L = LACS address: The old (usually rural-route) address that has been converted for the LACS system.
    /// - Blank = Not applicable
    ///
    /// Always sent by the API.
    pub lacs_status_indicator: Option<super::LacsStatusIndicator>,
    /// An alphabetic value that identifies the type of government agency at the delivery point and/or whether a firm is the only delivery at an address. For this purpose, "address" is defined as the complete delivery line (e.g., complete street address and, if included as part of the firm record, the secondary abbreviation and/or address secondary number).
    /// - A = City government building - alternates only
    /// - B = Federal government building - alternates only
    /// - C = State government building - alternates only
    /// - D = Firm only - base and alternates
    /// - E = City government building and firm only - alternates only
    /// - F = Federal government building and firm only - alternates only
    /// - G = State government building and firm only - alternates only
    ///
    /// Always sent by the API.
    pub government_building_indicator: Option<super::GovernmentBuildingIndicator>,
    /// A 2-character abbreviation for the name of a state, U.S. territory or armed forces ZIP Code designation. If APO/FPO/DPO, then the state abbreviation will be “AA,” “AE” or “AP.”
    ///
    /// Always sent by the API.
    pub state_abbreviation: Option<String>,
    /// Full name of a state, U.S. territory or armed forces ZIP Code designation.
    ///
    /// Always sent by the API.
    pub state: Option<String>,
    /// Municipality City State Key. Currently blank.
    ///
    /// Always sent by the API.
    pub municipality_city_state_key: Option<String>,
    /// An index to the City State file that provides the urbanization name for this delivery range.
    ///
    /// Always sent by the API.
    pub urbanization_city_state_key: Option<String>,
    /// In the Carrier Route, Five-Digit ZIP Code, Delivery Statistics and ZIP + 4 products, an index to the City State product record that provides the preferred last-line name for this address range. In the City State product, the preferred last line city/state key contains the key value of a City State product record that has the default preferred or alternate preferred last-line key for a given ZIP Code.
    ///
    /// Always sent by the API.
    pub preferred_last_line_city_state_key: Option<String>,
    /// The name of the county or parish in which the 5-digit ZIP Code resides. If APO/FPO/DPO, then the county name will be blank.
    ///
    /// Always sent by the API.
    pub county: Option<String>,
    /// A valid city name for mailing purposes; appears in the last line of an address on a mail piece.
    ///
    /// Always sent by the API.
    pub city: Option<String>,
    /// A standard 13-character abbreviation for a city/state name. This field is only used for names that are greater than 13 characters in length and have a city/state mailing name indicator of "Y." If the field is longer than 13 characters and the city/state mailing name indicator is "N," the field will be blank.
    ///
    /// Always sent by the API.
    pub city_abbreviation: Option<String>,
    /// Field that contains the default preferred or alternate preferred last-line name for a ZIP Code.
    ///
    /// Always sent by the API.
    pub preferred_city: Option<String>,
    /// The type of locale identified in the city/state name. The facility may be a USPS facility, such as a post office, station or branch, or it may be a non-postal place name. City/state name facility codes include the following:
    /// - B = Branch
    /// - C = Community post office (CPO)
    /// - N = Non-postal community name, former USPS facility or place name
    /// - P = Post Office
    /// - S = Station
    /// - U = Urbanization
    ///
    /// Always sent by the API.
    pub city_state_name_facility_code: Option<super::CityStateNameFacilityCode>,
    /// A field that describes the type of ZIP area that a 5-digit ZIP Code serves, e.g., a single educational institution, post office boxes only or a single address that has unusually high mail volume or many different addresses. - M = Military ZIP Code - P = ZIP Code having only Post Office Boxes - U = Unique ZIP Code (ZIP assigned to a single organization) - Blank = Standard ZIP with many addresses assigned to it
    ///
    /// Always sent by the API.
    pub zip_classification_code: Option<super::ZipClassificationCode>,
    /// Specifies whether or not the city state name can be used as a last line of address on a mail piece.
    /// - "Y = City/state name is a USPS-approved mailing name."
    /// - "N = City/state name is not approved for mailing purposes."
    ///
    /// Always sent by the API.
    pub city_state_mailing_name_indicator: Option<String>,
    /// Identifies where automation Carrier Route rates are available and where the commingling of automation and non-automation mail, including Enhanced Carrier Routes and 5-digit presort, on the same pallet or in the same container is allowed.
    ///
    /// Always sent by the API.
    pub carrier_route_rate_sortation: Option<String>,
    /// A code assigned to Postal Service facilities (primarily Post Offices) to collect cost and statistical data and compile revenue and expense data. Returned as an integer, so leading zeros are dropped: pad to 6 digits to recover the code. An empty string if not available.
    ///
    /// Always sent by the API.
    pub finance_number: Option<crate::StringOrNumber>,
    /// A standard value identifying a geographic area within the United States served by a member of the U.S. House of Representatives, returned as an integer, e.g. `12`. An empty string for APO/FPO/DPO addresses and for states with a single at-large member.
    ///
    /// Always sent by the API.
    pub congressional_district_number: Option<crate::StringOrNumber>,
    /// The 3-digit Federal Information Processing Standard (FIPS) code of the county or parish within its state. In Alaska it identifies a region within the state. Returned as an integer, so leading zeros are dropped: `61` is FIPS code `061`. Pad to 3 digits to recover the code. An empty string for APO/FPO/DPO addresses whose record type is "S", "H" or "F".
    ///
    /// Always sent by the API.
    pub county_number: Option<crate::StringOrNumber>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for UspsAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            language: crate::runtime::take(&mut m, "language"),
            primary_number: crate::runtime::take(&mut m, "primary_number"),
            secondary_number: crate::runtime::take(&mut m, "secondary_number"),
            plus_4_code: crate::runtime::take(&mut m, "plus_4_code"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            last_line: crate::runtime::take(&mut m, "last_line"),
            zip_code: crate::runtime::take(&mut m, "zip_code"),
            zip_plus_4_code: crate::runtime::take(&mut m, "zip_plus_4_code"),
            update_key_number: crate::runtime::take(&mut m, "update_key_number"),
            record_type_code: crate::runtime::take(&mut m, "record_type_code"),
            carrier_route_id: crate::runtime::take(&mut m, "carrier_route_id"),
            street_pre_directional_abbreviation: crate::runtime::take(
                &mut m,
                "street_pre_directional_abbreviation",
            ),
            street_name: crate::runtime::take(&mut m, "street_name"),
            street_suffix_abbreviation: crate::runtime::take(&mut m, "street_suffix_abbreviation"),
            street_post_directional_abbreviation: crate::runtime::take(
                &mut m,
                "street_post_directional_abbreviation",
            ),
            building_or_firm_name: crate::runtime::take(&mut m, "building_or_firm_name"),
            address_secondary_abbreviation: crate::runtime::take(
                &mut m,
                "address_secondary_abbreviation",
            ),
            base_alternate_code: crate::runtime::take(&mut m, "base_alternate_code"),
            lacs_status_indicator: crate::runtime::take(&mut m, "lacs_status_indicator"),
            government_building_indicator: crate::runtime::take(
                &mut m,
                "government_building_indicator",
            ),
            state_abbreviation: crate::runtime::take(&mut m, "state_abbreviation"),
            state: crate::runtime::take(&mut m, "state"),
            municipality_city_state_key: crate::runtime::take(
                &mut m,
                "municipality_city_state_key",
            ),
            urbanization_city_state_key: crate::runtime::take(
                &mut m,
                "urbanization_city_state_key",
            ),
            preferred_last_line_city_state_key: crate::runtime::take(
                &mut m,
                "preferred_last_line_city_state_key",
            ),
            county: crate::runtime::take(&mut m, "county"),
            city: crate::runtime::take(&mut m, "city"),
            city_abbreviation: crate::runtime::take(&mut m, "city_abbreviation"),
            preferred_city: crate::runtime::take(&mut m, "preferred_city"),
            city_state_name_facility_code: crate::runtime::take(
                &mut m,
                "city_state_name_facility_code",
            ),
            zip_classification_code: crate::runtime::take(&mut m, "zip_classification_code"),
            city_state_mailing_name_indicator: crate::runtime::take(
                &mut m,
                "city_state_mailing_name_indicator",
            ),
            carrier_route_rate_sortation: crate::runtime::take(
                &mut m,
                "carrier_route_rate_sortation",
            ),
            finance_number: crate::runtime::take(&mut m, "finance_number"),
            congressional_district_number: crate::runtime::take(
                &mut m,
                "congressional_district_number",
            ),
            county_number: crate::runtime::take(&mut m, "county_number"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "country_iso_2", &self.country_iso_2);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "primary_number", &self.primary_number);
        crate::runtime::put(&mut m, "secondary_number", &self.secondary_number);
        crate::runtime::put(&mut m, "plus_4_code", &self.plus_4_code);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "last_line", &self.last_line);
        crate::runtime::put(&mut m, "zip_code", &self.zip_code);
        crate::runtime::put(&mut m, "zip_plus_4_code", &self.zip_plus_4_code);
        crate::runtime::put(&mut m, "update_key_number", &self.update_key_number);
        crate::runtime::put(&mut m, "record_type_code", &self.record_type_code);
        crate::runtime::put(&mut m, "carrier_route_id", &self.carrier_route_id);
        crate::runtime::put(
            &mut m,
            "street_pre_directional_abbreviation",
            &self.street_pre_directional_abbreviation,
        );
        crate::runtime::put(&mut m, "street_name", &self.street_name);
        crate::runtime::put(
            &mut m,
            "street_suffix_abbreviation",
            &self.street_suffix_abbreviation,
        );
        crate::runtime::put(
            &mut m,
            "street_post_directional_abbreviation",
            &self.street_post_directional_abbreviation,
        );
        crate::runtime::put(&mut m, "building_or_firm_name", &self.building_or_firm_name);
        crate::runtime::put(
            &mut m,
            "address_secondary_abbreviation",
            &self.address_secondary_abbreviation,
        );
        crate::runtime::put(&mut m, "base_alternate_code", &self.base_alternate_code);
        crate::runtime::put(&mut m, "lacs_status_indicator", &self.lacs_status_indicator);
        crate::runtime::put(
            &mut m,
            "government_building_indicator",
            &self.government_building_indicator,
        );
        crate::runtime::put(&mut m, "state_abbreviation", &self.state_abbreviation);
        crate::runtime::put(&mut m, "state", &self.state);
        crate::runtime::put(
            &mut m,
            "municipality_city_state_key",
            &self.municipality_city_state_key,
        );
        crate::runtime::put(
            &mut m,
            "urbanization_city_state_key",
            &self.urbanization_city_state_key,
        );
        crate::runtime::put(
            &mut m,
            "preferred_last_line_city_state_key",
            &self.preferred_last_line_city_state_key,
        );
        crate::runtime::put(&mut m, "county", &self.county);
        crate::runtime::put(&mut m, "city", &self.city);
        crate::runtime::put(&mut m, "city_abbreviation", &self.city_abbreviation);
        crate::runtime::put(&mut m, "preferred_city", &self.preferred_city);
        crate::runtime::put(
            &mut m,
            "city_state_name_facility_code",
            &self.city_state_name_facility_code,
        );
        crate::runtime::put(
            &mut m,
            "zip_classification_code",
            &self.zip_classification_code,
        );
        crate::runtime::put(
            &mut m,
            "city_state_mailing_name_indicator",
            &self.city_state_mailing_name_indicator,
        );
        crate::runtime::put(
            &mut m,
            "carrier_route_rate_sortation",
            &self.carrier_route_rate_sortation,
        );
        crate::runtime::put(&mut m, "finance_number", &self.finance_number);
        crate::runtime::put(
            &mut m,
            "congressional_district_number",
            &self.congressional_district_number,
        );
        crate::runtime::put(&mut m, "county_number", &self.county_number);
        m
    }
}

crate::runtime::object_serde!(UspsAddress);
