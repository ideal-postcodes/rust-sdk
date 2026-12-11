// Generated from the OpenAPI spec. Do not edit.

/// An Australian address from the Geocoded National Address File (G-NAF), published by Geoscape. Covers Australia and the external territories of Cocos (Keeling) Islands, Christmas Island and Norfolk Island.
///
/// Every attribute is always present. The API returns fields with no value as an empty string `""`.
///
/// The API returns attributes sourced from a one-to-many table (address aliases, site geocodes, locality aliases, street locality aliases) as a single comma separated string, with one element per related record. Related lists share an ordering, so the nth element of each describes the same record.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GnafAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Sent values: `"Australia"`, `"Cocos (Keeling) Islands"`, `"Christmas Island"`, `"Norfolk Island"`.
    ///
    /// Always sent by the API.
    pub country: Option<super::Country>,
    /// 3 letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"AUS"`, `"CCK"`, `"CXR"`, `"NFK"`.
    ///
    /// Always sent by the API.
    pub country_iso: Option<super::CountryIso>,
    /// 2 letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"AU"`, `"CC"`, `"CX"`, `"NF"`.
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<super::CountryIso2>,
    /// First address line. The building name where one is recorded, otherwise the street line.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. The street line where `line_1` carries a building name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Language represented by 2 letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// Address / House Number uniquely identifying the address along the specified street. For a ranged address this is the number matched from the query, not the whole range.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// The latitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. `51.5083983`.
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub latitude: Option<crate::StringOrNumber>,
    /// The longitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. -0.1283983
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub longitude: Option<crate::StringOrNumber>,
    /// The Persistent Identifier is unique to the real world feature this record represents.
    ///
    ///
    /// Always sent by the API.
    pub address_detail_pid: Option<String>,
    /// ISO 8601 date-time this record was created.
    ///
    ///
    /// Always sent by the API.
    pub date_created: Option<String>,
    /// ISO 8601 date-time this record was last modified (not retired/recreated in line with ICSM standard).
    ///
    /// Empty string `""` if the record has never been modified.
    ///
    ///
    /// Always sent by the API.
    pub date_last_modified: Option<String>,
    /// ISO 8601 date-time this record was retired.
    ///
    /// Empty string `""` if the record is current.
    ///
    ///
    /// Always sent by the API.
    pub date_retired: Option<String>,
    /// Combines both building/property name fields. Field length: up to 200 alphanumeric characters (AS4590:2006 5.7).
    ///
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// Lot number prefix. Field length: up to two alphanumeric characters (AS4590:2006 5.8.1).
    ///
    ///
    /// Always sent by the API.
    pub lot_number_prefix: Option<String>,
    /// Lot number. Field length: up to five alphanumeric characters (AS4590:2006 5.8.1).
    ///
    ///
    /// Always sent by the API.
    pub lot_number: Option<String>,
    /// Lot number suffix. Field length: up to two alphanumeric characters (AS4590:2006 5.8.1).
    ///
    ///
    /// Always sent by the API.
    pub lot_number_suffix: Option<String>,
    /// Specification of the type of a separately identifiable portion within a building/complex. Field Length: up to seven upper case alpha characters (AS4590:2006 5.5.1.1).
    ///
    ///
    /// Always sent by the API.
    pub flat_type_code: Option<String>,
    /// Flat/unit number prefix. Field length: up to two alphanumeric characters (AS4590:2006 5.5.1.2).
    ///
    ///
    /// Always sent by the API.
    pub flat_number_prefix: Option<String>,
    /// Always sent by the API.
    pub flat_number: Option<crate::StringOrNumber>,
    /// Flat/unit number suffix. Field length: up to two alphanumeric characters (AS4590:2006 5.5.1.2).
    ///
    ///
    /// Always sent by the API.
    pub flat_number_suffix: Option<String>,
    /// Level type. Field length: up to four alphanumeric characters (AS4590:2006 5.5.2.1).
    ///
    ///
    /// Always sent by the API.
    pub level_type_code: Option<String>,
    /// Level number prefix. Field length: up to two alphanumeric characters (AS4590:2006 5.5.2.2).
    ///
    ///
    /// Always sent by the API.
    pub level_number_prefix: Option<String>,
    /// Always sent by the API.
    pub level_number: Option<crate::StringOrNumber>,
    /// Level number suffix. Field length: up to two alphanumeric characters (AS4590:2006 5.5.2.2).
    ///
    ///
    /// Always sent by the API.
    pub level_number_suffix: Option<String>,
    /// Prefix for the first (or only) number in range. Field length: up to three uppercase alphanumeric characters (AS4590:2006 5.5.3.1).
    ///
    ///
    /// Always sent by the API.
    pub number_first_prefix: Option<String>,
    /// Always sent by the API.
    pub number_first: Option<crate::StringOrNumber>,
    /// Suffix for the first (or only) number in range. Field length: up to two uppercase alphanumeric characters (AS4590:2006 5.5.3.1).
    ///
    ///
    /// Always sent by the API.
    pub number_first_suffix: Option<String>,
    /// Prefix for the last number in range. Field length: up to three uppercase alphanumeric characters (AS4590:2006 5.5.3.2).
    ///
    ///
    /// Always sent by the API.
    pub number_last_prefix: Option<String>,
    /// Always sent by the API.
    pub number_last: Option<crate::StringOrNumber>,
    /// Suffix for the last number in range. Field length: up to two uppercase alphanumeric characters (AS4590:2006 5.5.3.2).
    ///
    ///
    /// Always sent by the API.
    pub number_last_suffix: Option<String>,
    /// Identifier of the street locality this address sits on. Not mandatory - some G-NAF records do not require a street (e.g. a remote rural property).
    ///
    ///
    /// Always sent by the API.
    pub street_locality_pid: Option<String>,
    /// A = Alias record, P = Principal record.
    ///
    ///
    /// Always sent by the API.
    pub alias_principal: Option<String>,
    /// Postcodes are optional as prescribed by AS4819 and AS4590:2006 5.13.
    ///
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Private street information. This is not broken up into name/type/suffix. Field length: up to 75 alphanumeric characters. This is not currently populated.
    ///
    ///
    /// Always sent by the API.
    pub private_street: Option<String>,
    /// Generic parcel id field derived from the Geoscape Australia's Cadastre parcel where available.
    ///
    ///
    /// Always sent by the API.
    pub legal_parcel_id: Option<String>,
    /// Always sent by the API.
    pub confidence: Option<crate::StringOrNumber>,
    /// Binary indicator of the level of geocoding this address has. e.g. 0 = 000 = (No geocode), 1 = 001 = (No Locality geocode, No Street geocode, Address geocode), etc.
    ///
    ///
    /// Always sent by the API.
    pub level_geocoded_code: Option<i64>,
    /// Indicator that identifies if the address is P (Primary) or S (secondary).
    ///
    ///
    /// Always sent by the API.
    pub primary_secondary: Option<String>,
    /// Comma separated alias types for this address (e.g. "Synonym"), one per alias record.
    ///
    ///
    /// Always sent by the API.
    pub alias_type_code: Option<String>,
    /// Unique abbreviation for the geocode type of the default geocode.
    ///
    ///
    /// Always sent by the API.
    pub geocode_type_code: Option<String>,
    /// Always sent by the API.
    pub default_latitude: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub default_longitude: Option<crate::StringOrNumber>,
    /// The code indicating the type of change, for example, LOC-STN for locality name and street name change.
    ///
    ///
    /// Always sent by the API.
    pub address_change_type_code: Option<String>,
    /// Code for the 2016 mesh block match e.g. 1.
    ///
    ///
    /// Always sent by the API.
    pub mb_2016_match_code: Option<String>,
    /// Code for the 2021 mesh block match e.g. 1.
    ///
    ///
    /// Always sent by the API.
    pub mb_2021_match_code: Option<String>,
    /// Address type (e.g. "Postal", "Physical").
    ///
    ///
    /// Always sent by the API.
    pub address_type: Option<String>,
    /// Address site name. Field length: 200 alphanumeric characters.
    ///
    ///
    /// Always sent by the API.
    pub address_site_name: Option<String>,
    /// Comma separated identifiers relating to each geocoded site (e.g. "Transformer 75658"), one per site geocode record.
    ///
    ///
    /// Always sent by the API.
    pub geocode_site_name: Option<String>,
    /// Comma separated abbreviations for each site geocode feature (e.g. "PRCL") (SAWG 7.4.1), one per site geocode record.
    ///
    ///
    /// Always sent by the API.
    pub site_geocode_type_code: Option<String>,
    /// Comma separated spatial precision of each site geocode, expressed as a number in the range 1 (unique identification of feature) to 6 (feature associated to region i.e. postcode).
    ///
    ///
    /// Always sent by the API.
    pub reliability_code: Option<String>,
    /// Comma separated measurements (metres) of each site geocode from other geocodes associated with the same address persistent identifier.
    ///
    ///
    /// Always sent by the API.
    pub site_boundary_extent: Option<String>,
    /// Comma separated planimetric accuracy of each site geocode.
    ///
    ///
    /// Always sent by the API.
    pub site_planimetric_accuracy: Option<String>,
    /// Comma separated elevation of each site geocode. This field is not currently populated.
    ///
    ///
    /// Always sent by the API.
    pub elevation: Option<String>,
    /// Comma separated longitude of each site geocode (GDA2020).
    ///
    ///
    /// Always sent by the API.
    pub site_longitude: Option<String>,
    /// Comma separated latitude of each site geocode (GDA2020).
    ///
    ///
    /// Always sent by the API.
    pub site_latitude: Option<String>,
    /// Always sent by the API.
    pub geocode_type_priority_order: Option<crate::StringOrNumber>,
    /// Comma separated priority order of each site geocode type, 1 (most precise) to 29 (least precise), one per site geocode record.
    ///
    ///
    /// Always sent by the API.
    pub site_geocode_priority_order: Option<String>,
    /// The name of the locality or suburb.
    ///
    ///
    /// Always sent by the API.
    pub locality_name: Option<String>,
    /// Required to differentiate localities of the same name within a state.
    ///
    ///
    /// Always sent by the API.
    pub primary_postcode: Option<String>,
    /// Describes the class of locality (e.g. Gazetted, topographic feature etc.). Lookup to locality class.
    ///
    ///
    /// Always sent by the API.
    pub locality_class_code: Option<String>,
    /// Always sent by the API.
    pub locality_gnaf_reliability_code: Option<crate::StringOrNumber>,
    /// Comma separated alias names for the locality or suburb.
    ///
    ///
    /// Always sent by the API.
    pub locality_alias_name: Option<String>,
    /// Comma separated postcodes, one per locality alias.
    ///
    ///
    /// Always sent by the API.
    pub locality_alias_postcode: Option<String>,
    /// Comma separated alias type codes, one per locality alias.
    ///
    ///
    /// Always sent by the API.
    pub locality_alias_type_code: Option<String>,
    /// Always sent by the API.
    pub locality_planimetric_accuracy: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub locality_latitude: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub locality_longitude: Option<crate::StringOrNumber>,
    /// The 2016 mesh block code.
    ///
    ///
    /// Always sent by the API.
    pub mb_2016_code: Option<String>,
    /// The 2021 mesh block code.
    ///
    ///
    /// Always sent by the API.
    pub mb_2021_code: Option<String>,
    /// Comma separated join type codes, one per primary/secondary link on this address. Each is 1 OR 2 when the root address:-
    ///
    /// Code 1: Automatically generated when the primary and secondary addresses share the same street number, street name (and type) and locality name components.
    ///
    /// Code 2: Manually generated where the primary and secondary addresses MAY or MAY NOT share the same street number, street name (and type) and locality name components
    ///
    ///
    /// Always sent by the API.
    pub ps_join_type_code: Option<String>,
    /// The state or territory name, title cased. E.g. Tasmania.
    ///
    ///
    /// Always sent by the API.
    pub state_name: Option<String>,
    /// The state or territory abbreviation.
    ///
    ///
    /// Always sent by the API.
    pub state_abbreviation: Option<String>,
    /// Defines whether this street represents a confirmed or unconfirmed street.
    ///
    ///
    /// Always sent by the API.
    pub street_class_code: Option<String>,
    /// Street name. e.g. "Barney".
    ///
    ///
    /// Always sent by the API.
    pub street_name: Option<String>,
    /// The street type code. e.g. "Street".
    ///
    ///
    /// Always sent by the API.
    pub street_type_code: Option<String>,
    /// The street suffix code. e.g. "West".
    ///
    ///
    /// Always sent by the API.
    pub street_suffix_code: Option<String>,
    /// Always sent by the API.
    pub gnaf_street_confidence: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub street_locality_gnaf_reliability_code: Option<crate::StringOrNumber>,
    /// Comma separated street alias names. e.g. "Poplar".
    ///
    ///
    /// Always sent by the API.
    pub street_locality_alias_street_name: Option<String>,
    /// Comma separated street type codes, one per street alias. e.g. "Place".
    ///
    ///
    /// Always sent by the API.
    pub street_locality_alias_street_type_code: Option<String>,
    /// Comma separated street suffix codes, one per street alias. e.g. "West".
    ///
    ///
    /// Always sent by the API.
    pub street_locality_alias_street_suffix_code: Option<String>,
    /// Comma separated alias type codes, one per street alias.
    ///
    ///
    /// Always sent by the API.
    pub street_locality_alias_type_code: Option<String>,
    /// Always sent by the API.
    pub street_locality_boundary_extent: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub street_locality_planimetric_accuracy: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub street_locality_latitude: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub street_locality_longitude: Option<crate::StringOrNumber>,
    /// Abbreviation of the street type. e.g. "St".
    ///
    ///
    /// Always sent by the API.
    pub street_type_name: Option<String>,
    /// Comma separated abbreviations of the street type, one per street alias. e.g. "St".
    ///
    ///
    /// Always sent by the API.
    pub street_locality_alias_street_type_name: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for GnafAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            language: crate::runtime::take(&mut m, "language"),
            address: crate::runtime::take(&mut m, "address"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            address_detail_pid: crate::runtime::take(&mut m, "address_detail_pid"),
            date_created: crate::runtime::take(&mut m, "date_created"),
            date_last_modified: crate::runtime::take(&mut m, "date_last_modified"),
            date_retired: crate::runtime::take(&mut m, "date_retired"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            lot_number_prefix: crate::runtime::take(&mut m, "lot_number_prefix"),
            lot_number: crate::runtime::take(&mut m, "lot_number"),
            lot_number_suffix: crate::runtime::take(&mut m, "lot_number_suffix"),
            flat_type_code: crate::runtime::take(&mut m, "flat_type_code"),
            flat_number_prefix: crate::runtime::take(&mut m, "flat_number_prefix"),
            flat_number: crate::runtime::take(&mut m, "flat_number"),
            flat_number_suffix: crate::runtime::take(&mut m, "flat_number_suffix"),
            level_type_code: crate::runtime::take(&mut m, "level_type_code"),
            level_number_prefix: crate::runtime::take(&mut m, "level_number_prefix"),
            level_number: crate::runtime::take(&mut m, "level_number"),
            level_number_suffix: crate::runtime::take(&mut m, "level_number_suffix"),
            number_first_prefix: crate::runtime::take(&mut m, "number_first_prefix"),
            number_first: crate::runtime::take(&mut m, "number_first"),
            number_first_suffix: crate::runtime::take(&mut m, "number_first_suffix"),
            number_last_prefix: crate::runtime::take(&mut m, "number_last_prefix"),
            number_last: crate::runtime::take(&mut m, "number_last"),
            number_last_suffix: crate::runtime::take(&mut m, "number_last_suffix"),
            street_locality_pid: crate::runtime::take(&mut m, "street_locality_pid"),
            alias_principal: crate::runtime::take(&mut m, "alias_principal"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            private_street: crate::runtime::take(&mut m, "private_street"),
            legal_parcel_id: crate::runtime::take(&mut m, "legal_parcel_id"),
            confidence: crate::runtime::take(&mut m, "confidence"),
            level_geocoded_code: crate::runtime::take(&mut m, "level_geocoded_code"),
            primary_secondary: crate::runtime::take(&mut m, "primary_secondary"),
            alias_type_code: crate::runtime::take(&mut m, "alias_type_code"),
            geocode_type_code: crate::runtime::take(&mut m, "geocode_type_code"),
            default_latitude: crate::runtime::take(&mut m, "default_latitude"),
            default_longitude: crate::runtime::take(&mut m, "default_longitude"),
            address_change_type_code: crate::runtime::take(&mut m, "address_change_type_code"),
            mb_2016_match_code: crate::runtime::take(&mut m, "mb_2016_match_code"),
            mb_2021_match_code: crate::runtime::take(&mut m, "mb_2021_match_code"),
            address_type: crate::runtime::take(&mut m, "address_type"),
            address_site_name: crate::runtime::take(&mut m, "address_site_name"),
            geocode_site_name: crate::runtime::take(&mut m, "geocode_site_name"),
            site_geocode_type_code: crate::runtime::take(&mut m, "site_geocode_type_code"),
            reliability_code: crate::runtime::take(&mut m, "reliability_code"),
            site_boundary_extent: crate::runtime::take(&mut m, "site_boundary_extent"),
            site_planimetric_accuracy: crate::runtime::take(&mut m, "site_planimetric_accuracy"),
            elevation: crate::runtime::take(&mut m, "elevation"),
            site_longitude: crate::runtime::take(&mut m, "site_longitude"),
            site_latitude: crate::runtime::take(&mut m, "site_latitude"),
            geocode_type_priority_order: crate::runtime::take(
                &mut m,
                "geocode_type_priority_order",
            ),
            site_geocode_priority_order: crate::runtime::take(
                &mut m,
                "site_geocode_priority_order",
            ),
            locality_name: crate::runtime::take(&mut m, "locality_name"),
            primary_postcode: crate::runtime::take(&mut m, "primary_postcode"),
            locality_class_code: crate::runtime::take(&mut m, "locality_class_code"),
            locality_gnaf_reliability_code: crate::runtime::take(
                &mut m,
                "locality_gnaf_reliability_code",
            ),
            locality_alias_name: crate::runtime::take(&mut m, "locality_alias_name"),
            locality_alias_postcode: crate::runtime::take(&mut m, "locality_alias_postcode"),
            locality_alias_type_code: crate::runtime::take(&mut m, "locality_alias_type_code"),
            locality_planimetric_accuracy: crate::runtime::take(
                &mut m,
                "locality_planimetric_accuracy",
            ),
            locality_latitude: crate::runtime::take(&mut m, "locality_latitude"),
            locality_longitude: crate::runtime::take(&mut m, "locality_longitude"),
            mb_2016_code: crate::runtime::take(&mut m, "mb_2016_code"),
            mb_2021_code: crate::runtime::take(&mut m, "mb_2021_code"),
            ps_join_type_code: crate::runtime::take(&mut m, "ps_join_type_code"),
            state_name: crate::runtime::take(&mut m, "state_name"),
            state_abbreviation: crate::runtime::take(&mut m, "state_abbreviation"),
            street_class_code: crate::runtime::take(&mut m, "street_class_code"),
            street_name: crate::runtime::take(&mut m, "street_name"),
            street_type_code: crate::runtime::take(&mut m, "street_type_code"),
            street_suffix_code: crate::runtime::take(&mut m, "street_suffix_code"),
            gnaf_street_confidence: crate::runtime::take(&mut m, "gnaf_street_confidence"),
            street_locality_gnaf_reliability_code: crate::runtime::take(
                &mut m,
                "street_locality_gnaf_reliability_code",
            ),
            street_locality_alias_street_name: crate::runtime::take(
                &mut m,
                "street_locality_alias_street_name",
            ),
            street_locality_alias_street_type_code: crate::runtime::take(
                &mut m,
                "street_locality_alias_street_type_code",
            ),
            street_locality_alias_street_suffix_code: crate::runtime::take(
                &mut m,
                "street_locality_alias_street_suffix_code",
            ),
            street_locality_alias_type_code: crate::runtime::take(
                &mut m,
                "street_locality_alias_type_code",
            ),
            street_locality_boundary_extent: crate::runtime::take(
                &mut m,
                "street_locality_boundary_extent",
            ),
            street_locality_planimetric_accuracy: crate::runtime::take(
                &mut m,
                "street_locality_planimetric_accuracy",
            ),
            street_locality_latitude: crate::runtime::take(&mut m, "street_locality_latitude"),
            street_locality_longitude: crate::runtime::take(&mut m, "street_locality_longitude"),
            street_type_name: crate::runtime::take(&mut m, "street_type_name"),
            street_locality_alias_street_type_name: crate::runtime::take(
                &mut m,
                "street_locality_alias_street_type_name",
            ),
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
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "address_detail_pid", &self.address_detail_pid);
        crate::runtime::put(&mut m, "date_created", &self.date_created);
        crate::runtime::put(&mut m, "date_last_modified", &self.date_last_modified);
        crate::runtime::put(&mut m, "date_retired", &self.date_retired);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "lot_number_prefix", &self.lot_number_prefix);
        crate::runtime::put(&mut m, "lot_number", &self.lot_number);
        crate::runtime::put(&mut m, "lot_number_suffix", &self.lot_number_suffix);
        crate::runtime::put(&mut m, "flat_type_code", &self.flat_type_code);
        crate::runtime::put(&mut m, "flat_number_prefix", &self.flat_number_prefix);
        crate::runtime::put(&mut m, "flat_number", &self.flat_number);
        crate::runtime::put(&mut m, "flat_number_suffix", &self.flat_number_suffix);
        crate::runtime::put(&mut m, "level_type_code", &self.level_type_code);
        crate::runtime::put(&mut m, "level_number_prefix", &self.level_number_prefix);
        crate::runtime::put(&mut m, "level_number", &self.level_number);
        crate::runtime::put(&mut m, "level_number_suffix", &self.level_number_suffix);
        crate::runtime::put(&mut m, "number_first_prefix", &self.number_first_prefix);
        crate::runtime::put(&mut m, "number_first", &self.number_first);
        crate::runtime::put(&mut m, "number_first_suffix", &self.number_first_suffix);
        crate::runtime::put(&mut m, "number_last_prefix", &self.number_last_prefix);
        crate::runtime::put(&mut m, "number_last", &self.number_last);
        crate::runtime::put(&mut m, "number_last_suffix", &self.number_last_suffix);
        crate::runtime::put(&mut m, "street_locality_pid", &self.street_locality_pid);
        crate::runtime::put(&mut m, "alias_principal", &self.alias_principal);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "private_street", &self.private_street);
        crate::runtime::put(&mut m, "legal_parcel_id", &self.legal_parcel_id);
        crate::runtime::put(&mut m, "confidence", &self.confidence);
        crate::runtime::put(&mut m, "level_geocoded_code", &self.level_geocoded_code);
        crate::runtime::put(&mut m, "primary_secondary", &self.primary_secondary);
        crate::runtime::put(&mut m, "alias_type_code", &self.alias_type_code);
        crate::runtime::put(&mut m, "geocode_type_code", &self.geocode_type_code);
        crate::runtime::put(&mut m, "default_latitude", &self.default_latitude);
        crate::runtime::put(&mut m, "default_longitude", &self.default_longitude);
        crate::runtime::put(
            &mut m,
            "address_change_type_code",
            &self.address_change_type_code,
        );
        crate::runtime::put(&mut m, "mb_2016_match_code", &self.mb_2016_match_code);
        crate::runtime::put(&mut m, "mb_2021_match_code", &self.mb_2021_match_code);
        crate::runtime::put(&mut m, "address_type", &self.address_type);
        crate::runtime::put(&mut m, "address_site_name", &self.address_site_name);
        crate::runtime::put(&mut m, "geocode_site_name", &self.geocode_site_name);
        crate::runtime::put(
            &mut m,
            "site_geocode_type_code",
            &self.site_geocode_type_code,
        );
        crate::runtime::put(&mut m, "reliability_code", &self.reliability_code);
        crate::runtime::put(&mut m, "site_boundary_extent", &self.site_boundary_extent);
        crate::runtime::put(
            &mut m,
            "site_planimetric_accuracy",
            &self.site_planimetric_accuracy,
        );
        crate::runtime::put(&mut m, "elevation", &self.elevation);
        crate::runtime::put(&mut m, "site_longitude", &self.site_longitude);
        crate::runtime::put(&mut m, "site_latitude", &self.site_latitude);
        crate::runtime::put(
            &mut m,
            "geocode_type_priority_order",
            &self.geocode_type_priority_order,
        );
        crate::runtime::put(
            &mut m,
            "site_geocode_priority_order",
            &self.site_geocode_priority_order,
        );
        crate::runtime::put(&mut m, "locality_name", &self.locality_name);
        crate::runtime::put(&mut m, "primary_postcode", &self.primary_postcode);
        crate::runtime::put(&mut m, "locality_class_code", &self.locality_class_code);
        crate::runtime::put(
            &mut m,
            "locality_gnaf_reliability_code",
            &self.locality_gnaf_reliability_code,
        );
        crate::runtime::put(&mut m, "locality_alias_name", &self.locality_alias_name);
        crate::runtime::put(
            &mut m,
            "locality_alias_postcode",
            &self.locality_alias_postcode,
        );
        crate::runtime::put(
            &mut m,
            "locality_alias_type_code",
            &self.locality_alias_type_code,
        );
        crate::runtime::put(
            &mut m,
            "locality_planimetric_accuracy",
            &self.locality_planimetric_accuracy,
        );
        crate::runtime::put(&mut m, "locality_latitude", &self.locality_latitude);
        crate::runtime::put(&mut m, "locality_longitude", &self.locality_longitude);
        crate::runtime::put(&mut m, "mb_2016_code", &self.mb_2016_code);
        crate::runtime::put(&mut m, "mb_2021_code", &self.mb_2021_code);
        crate::runtime::put(&mut m, "ps_join_type_code", &self.ps_join_type_code);
        crate::runtime::put(&mut m, "state_name", &self.state_name);
        crate::runtime::put(&mut m, "state_abbreviation", &self.state_abbreviation);
        crate::runtime::put(&mut m, "street_class_code", &self.street_class_code);
        crate::runtime::put(&mut m, "street_name", &self.street_name);
        crate::runtime::put(&mut m, "street_type_code", &self.street_type_code);
        crate::runtime::put(&mut m, "street_suffix_code", &self.street_suffix_code);
        crate::runtime::put(
            &mut m,
            "gnaf_street_confidence",
            &self.gnaf_street_confidence,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_gnaf_reliability_code",
            &self.street_locality_gnaf_reliability_code,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_alias_street_name",
            &self.street_locality_alias_street_name,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_alias_street_type_code",
            &self.street_locality_alias_street_type_code,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_alias_street_suffix_code",
            &self.street_locality_alias_street_suffix_code,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_alias_type_code",
            &self.street_locality_alias_type_code,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_boundary_extent",
            &self.street_locality_boundary_extent,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_planimetric_accuracy",
            &self.street_locality_planimetric_accuracy,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_latitude",
            &self.street_locality_latitude,
        );
        crate::runtime::put(
            &mut m,
            "street_locality_longitude",
            &self.street_locality_longitude,
        );
        crate::runtime::put(&mut m, "street_type_name", &self.street_type_name);
        crate::runtime::put(
            &mut m,
            "street_locality_alias_street_type_name",
            &self.street_locality_alias_street_type_name,
        );
        m
    }
}

crate::runtime::object_serde!(GnafAddress);
