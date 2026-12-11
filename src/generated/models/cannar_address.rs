// Generated from the OpenAPI spec. Do not edit.

/// A Canadian civic address from the National Address Register (NAR), published by Statistics Canada under the Statistics Canada Open Licence. Each address carries its civic number, street, municipality, province and postal code, a point coordinate, and its census subdivision, federal electoral district and economic region, in English and French. Statistics Canada publishes around 17.2 million addresses and refreshes them annually. 99.5% carry a full postal code and 95.7% carry a latitude and longitude.
///
/// Conventions:
///
/// - One record per address. `id` is `cannar_` followed by `addr_guid`, a pipe and the language code (`cannar_<addr_guid>|en`). The suffix selects the English or French form of the record, so preserve it verbatim when resolving an address.
/// - `language` is `en` or `fr`. The API derives it rather than reading it from the file: a French street type gives `fr`, and the types both languages share (`AV`, `PROM`, `ROUTE`, `RTE`) give `fr` in Quebec and New Brunswick and `en` elsewhere. An address appears under one language only. There is no paired English and French copy of the same record. The `csd_*`, `fed_*` and `er_*` name pairs are returned in both languages whatever the record's `language`.
/// - `line_1` is the number and street. A hyphen joins the apartment or suite number to the civic number (`306-1 Finch Bay`). A letter civic number suffix joins without a space (`5A`), a numeric one with a space (`1 1/2`). The street comes from the `mail_street_*` fields where `mail_street_name` is present and from the `official_street_*` fields otherwise. In English the street type follows the name (`Iron Horse Dr`), except `Route`, which precedes it. In French the type is lower cased and precedes the name (`rue d'Andermatt`).
/// - `line_2` carries the PO Box or Rural Route line from `bu_n_civic_add` (`PO Box 377`, `RR 4`). There is no third line. `address` is the number component of `line_1` on its own, apartment included (`5A`, `306-1`).
/// - The API title cases `mail_street_name`, `mail_street_type`, `mail_mun_name` and `official_street_type`. Every other text field is as Statistics Canada ships it, so `mail_prov_abvn`, `mail_postal_code`, `mail_street_dir` and `official_street_dir` stay upper case and the `csd_*`, `fed_*` and `er_*` names keep their supplied case.
/// - No field is null. A value absent upstream is an empty string `""`, including `latitude` and `longitude` where the location has no coordinate.
/// - `latitude` and `longitude` repeat `reppoint_latitude` and `reppoint_longitude`: the WGS84 representative point of the location record, shared by every address at the same `loc_guid`. `bg_x` and `bg_y` are the building's coordinates in EPSG:3347, returned as strings.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct CannarAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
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
    /// Language represented by 2 letter ISO Code (639-1)
    ///
    ///
    /// Sent values: `"en"`, `"fr"`.
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// House number, prefixed with the apartment or suite number and a hyphen where one is present. E.g. `1425` or `10-123 1/2`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line. House number and street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. Carries the PO Box or Rural Route delivery information where present.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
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
    /// Globally unique identifier for location.
    ///
    ///
    /// Always sent by the API.
    pub loc_guid: Option<String>,
    /// Globally unique identifier for address.
    ///
    ///
    /// Always sent by the API.
    pub addr_guid: Option<String>,
    /// Apartment or suite number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub apt_no_label: Option<String>,
    /// The building number assigned to the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub civic_no: Option<String>,
    /// A suffix attached to the civic number. E.g. `A` or `1/2`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub civic_no_suffix: Option<String>,
    /// Official street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub official_street_name: Option<String>,
    /// Official street designator. E.g. `St`, `Ave`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub official_street_type: Option<String>,
    /// Official street direction. E.g. `N`, `SE`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub official_street_dir: Option<String>,
    /// Province code. E.g. `59` for British Columbia.
    ///
    ///
    /// Always sent by the API.
    pub prov_code: Option<String>,
    /// Census subdivision English name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub csd_eng_name: Option<String>,
    /// Census subdivision French name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub csd_fre_name: Option<String>,
    /// English code indicating the type of Census Subdivision.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub csd_type_eng_code: Option<String>,
    /// French code indicating the type of Census Subdivision.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub csd_type_fre_code: Option<String>,
    /// Name of the street used in the mailing address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_street_name: Option<String>,
    /// Designator of the street used in the mailing address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_street_type: Option<String>,
    /// Direction of the street used in the mailing address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_street_dir: Option<String>,
    /// Municipality name used in the mailing address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_mun_name: Option<String>,
    /// Province abbreviation used in the mailing address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_prov_abvn: Option<String>,
    /// Postal code used in the mailing address. Returned as supplied by the provider, without a space between the forward sortation area and local delivery unit.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub mail_postal_code: Option<String>,
    /// Legal Subdivision number within the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_lsd: Option<String>,
    /// Quarter section within a section of the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_qtr: Option<String>,
    /// Section number within a township of the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_sctn: Option<String>,
    /// Township number within the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_twnshp: Option<String>,
    /// Range number within a meridian of the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_rng: Option<String>,
    /// Meridian number within the Dominion Land Survey system for the address location.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_dls_mrd: Option<String>,
    /// X coordinate of the building in the EPSG:3347 projected grid, in metres, returned as a string.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_x: Option<String>,
    /// Y coordinate of the building in the EPSG:3347 projected grid, in metres, returned as a string.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bg_y: Option<String>,
    /// Additional delivery information for the mailing address, such as a PO Box or Rural Route. Upper cased, with the first `BOX` token recased to `Box` (`PO Box 377`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bu_n_civic_add: Option<String>,
    /// Building usage code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bu_use: Option<String>,
    /// Unique identifier code for a Census Subdivision (CSD).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub csd_code: Option<String>,
    /// Unique identifier code for a federal electoral district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub fed_code: Option<String>,
    /// Name of the federal electoral district in English.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub fed_eng_name: Option<String>,
    /// Name of the federal electoral district in French.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub fed_fre_name: Option<String>,
    /// Unique identifier code for an economic region.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub er_code: Option<String>,
    /// Name of the economic region in English.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub er_eng_name: Option<String>,
    /// Name of the economic region in French.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub er_fre_name: Option<String>,
    /// The latitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. `51.5083983`.
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub reppoint_latitude: Option<crate::StringOrNumber>,
    /// The longitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. -0.1283983
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub reppoint_longitude: Option<crate::StringOrNumber>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for CannarAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            language: crate::runtime::take(&mut m, "language"),
            address: crate::runtime::take(&mut m, "address"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            loc_guid: crate::runtime::take(&mut m, "loc_guid"),
            addr_guid: crate::runtime::take(&mut m, "addr_guid"),
            apt_no_label: crate::runtime::take(&mut m, "apt_no_label"),
            civic_no: crate::runtime::take(&mut m, "civic_no"),
            civic_no_suffix: crate::runtime::take(&mut m, "civic_no_suffix"),
            official_street_name: crate::runtime::take(&mut m, "official_street_name"),
            official_street_type: crate::runtime::take(&mut m, "official_street_type"),
            official_street_dir: crate::runtime::take(&mut m, "official_street_dir"),
            prov_code: crate::runtime::take(&mut m, "prov_code"),
            csd_eng_name: crate::runtime::take(&mut m, "csd_eng_name"),
            csd_fre_name: crate::runtime::take(&mut m, "csd_fre_name"),
            csd_type_eng_code: crate::runtime::take(&mut m, "csd_type_eng_code"),
            csd_type_fre_code: crate::runtime::take(&mut m, "csd_type_fre_code"),
            mail_street_name: crate::runtime::take(&mut m, "mail_street_name"),
            mail_street_type: crate::runtime::take(&mut m, "mail_street_type"),
            mail_street_dir: crate::runtime::take(&mut m, "mail_street_dir"),
            mail_mun_name: crate::runtime::take(&mut m, "mail_mun_name"),
            mail_prov_abvn: crate::runtime::take(&mut m, "mail_prov_abvn"),
            mail_postal_code: crate::runtime::take(&mut m, "mail_postal_code"),
            bg_dls_lsd: crate::runtime::take(&mut m, "bg_dls_lsd"),
            bg_dls_qtr: crate::runtime::take(&mut m, "bg_dls_qtr"),
            bg_dls_sctn: crate::runtime::take(&mut m, "bg_dls_sctn"),
            bg_dls_twnshp: crate::runtime::take(&mut m, "bg_dls_twnshp"),
            bg_dls_rng: crate::runtime::take(&mut m, "bg_dls_rng"),
            bg_dls_mrd: crate::runtime::take(&mut m, "bg_dls_mrd"),
            bg_x: crate::runtime::take(&mut m, "bg_x"),
            bg_y: crate::runtime::take(&mut m, "bg_y"),
            bu_n_civic_add: crate::runtime::take(&mut m, "bu_n_civic_add"),
            bu_use: crate::runtime::take(&mut m, "bu_use"),
            csd_code: crate::runtime::take(&mut m, "csd_code"),
            fed_code: crate::runtime::take(&mut m, "fed_code"),
            fed_eng_name: crate::runtime::take(&mut m, "fed_eng_name"),
            fed_fre_name: crate::runtime::take(&mut m, "fed_fre_name"),
            er_code: crate::runtime::take(&mut m, "er_code"),
            er_eng_name: crate::runtime::take(&mut m, "er_eng_name"),
            er_fre_name: crate::runtime::take(&mut m, "er_fre_name"),
            reppoint_latitude: crate::runtime::take(&mut m, "reppoint_latitude"),
            reppoint_longitude: crate::runtime::take(&mut m, "reppoint_longitude"),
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
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "loc_guid", &self.loc_guid);
        crate::runtime::put(&mut m, "addr_guid", &self.addr_guid);
        crate::runtime::put(&mut m, "apt_no_label", &self.apt_no_label);
        crate::runtime::put(&mut m, "civic_no", &self.civic_no);
        crate::runtime::put(&mut m, "civic_no_suffix", &self.civic_no_suffix);
        crate::runtime::put(&mut m, "official_street_name", &self.official_street_name);
        crate::runtime::put(&mut m, "official_street_type", &self.official_street_type);
        crate::runtime::put(&mut m, "official_street_dir", &self.official_street_dir);
        crate::runtime::put(&mut m, "prov_code", &self.prov_code);
        crate::runtime::put(&mut m, "csd_eng_name", &self.csd_eng_name);
        crate::runtime::put(&mut m, "csd_fre_name", &self.csd_fre_name);
        crate::runtime::put(&mut m, "csd_type_eng_code", &self.csd_type_eng_code);
        crate::runtime::put(&mut m, "csd_type_fre_code", &self.csd_type_fre_code);
        crate::runtime::put(&mut m, "mail_street_name", &self.mail_street_name);
        crate::runtime::put(&mut m, "mail_street_type", &self.mail_street_type);
        crate::runtime::put(&mut m, "mail_street_dir", &self.mail_street_dir);
        crate::runtime::put(&mut m, "mail_mun_name", &self.mail_mun_name);
        crate::runtime::put(&mut m, "mail_prov_abvn", &self.mail_prov_abvn);
        crate::runtime::put(&mut m, "mail_postal_code", &self.mail_postal_code);
        crate::runtime::put(&mut m, "bg_dls_lsd", &self.bg_dls_lsd);
        crate::runtime::put(&mut m, "bg_dls_qtr", &self.bg_dls_qtr);
        crate::runtime::put(&mut m, "bg_dls_sctn", &self.bg_dls_sctn);
        crate::runtime::put(&mut m, "bg_dls_twnshp", &self.bg_dls_twnshp);
        crate::runtime::put(&mut m, "bg_dls_rng", &self.bg_dls_rng);
        crate::runtime::put(&mut m, "bg_dls_mrd", &self.bg_dls_mrd);
        crate::runtime::put(&mut m, "bg_x", &self.bg_x);
        crate::runtime::put(&mut m, "bg_y", &self.bg_y);
        crate::runtime::put(&mut m, "bu_n_civic_add", &self.bu_n_civic_add);
        crate::runtime::put(&mut m, "bu_use", &self.bu_use);
        crate::runtime::put(&mut m, "csd_code", &self.csd_code);
        crate::runtime::put(&mut m, "fed_code", &self.fed_code);
        crate::runtime::put(&mut m, "fed_eng_name", &self.fed_eng_name);
        crate::runtime::put(&mut m, "fed_fre_name", &self.fed_fre_name);
        crate::runtime::put(&mut m, "er_code", &self.er_code);
        crate::runtime::put(&mut m, "er_eng_name", &self.er_eng_name);
        crate::runtime::put(&mut m, "er_fre_name", &self.er_fre_name);
        crate::runtime::put(&mut m, "reppoint_latitude", &self.reppoint_latitude);
        crate::runtime::put(&mut m, "reppoint_longitude", &self.reppoint_longitude);
        m
    }
}

crate::runtime::object_serde!(CannarAddress);
