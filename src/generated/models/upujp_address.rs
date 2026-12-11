// Generated from the OpenAPI spec. Do not edit.

/// A Japanese address from the Universal Postal Union's address file for Japan. Each address carries its postal code, prefecture, city, district and neighbourhood, a block or house number range and, where present, a building and an organisation name, in kanji, hiragana and Hepburn romanisation.
///
/// - Records are number ranges, not delivery points. One record covers `str_from_num` to `str_to_num` under the `str_evenodd` scheme, so a single record can stand for many premises. `address` is the one number selected from that range for the query, and `id` carries it after a `|`.
/// - There is no sub-premise detail. The finest elements are the block or house number and a building name. There is no unit, floor or sub-building field.
/// - The dataset carries no coordinates. `latitude` and `longitude` are always the empty string.
/// - The API indexes every address once per script, so the same address comes back as separate records with separate `id`s. `script` is `Hani` (kanji), `Hira` (hiragana) or `Latn` (Hepburn romanisation), and `language` is `ja` on all three. `en` is reserved for English building name synonyms and is not expected in practice.
///
/// Conventions:
///
/// - `line_1` is the block or house number alone and repeats `address`. There is no `line_2` or `line_3`. Build the rest of the address from `prefecture`, `city`, `district`, `neighbourhood` and `building_name`.
/// - A kanji or hiragana address is written as `〒`, the postcode, a space, then prefecture, city, district, neighbourhood, number and building name run together with no separators: `〒070-8006 北海道旭川市神楽六条十三丁目12-2`. A romanised address is the same elements comma separated after a bare postcode: `070-8006, Hokkaido, Asahikawa-shi, Kagura 6jo 13-Chome, 12-2`.
/// - On the romanised variant the API title cases the display fields and lower cases the Latin locality suffix before joining it on, giving `Asahikawa-shi` and `Nasu-machi`. The raw source fields are as supplied, so every `*_trans` field stays upper case.
/// - No field is null. A value the source does not carry is the empty string, and every field is present on every record.
/// - `id` is `upujp_` followed by a URL-safe base64 MD5 of the address line, suffixed `|` and the number when the record covers a range and one number has been resolved (`upujp_2ry6tOmv4gOAWU2v5CVxBw|12-2`).
/// - Alongside the resolved fields the record carries the source columns under their original names: `org_*` (organisation), `str_*` (street, number range and building), `sub_*` (district and neighbourhood) and `loc_*` (locality and administrative divisions 1 to 3). Most are empty for a typical residential address.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct UpujpAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Indicates the provenance of an address
    ///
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
    /// Sent values: `"ja"`, `"en"`.
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// ISO 15924 script of the address elements.
    ///
    /// `Hani` = Kanji, `Hira` = Hiragana, `Latn` = Latin.
    ///
    ///
    /// Always sent by the API.
    pub script: Option<super::Script>,
    /// Address / House Number uniquely identifying the address along the specified street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// The block or house number alone, identical to `address`. There is no `line_2` or `line_3`; build the rest of the address from `prefecture`, `city`, `district`, `neighbourhood` and `building_name`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Preferred building name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// Preferred neighbourhood name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub neighbourhood: Option<String>,
    /// Preferred district name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub district: Option<String>,
    /// Preferred city name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub city: Option<String>,
    /// Preferred prefecture name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub prefecture: Option<String>,
    /// Preferred postal code.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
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
    /// The unique identifier of an organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_id: Option<String>,
    /// Indicates the type of organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_type_ind: Option<crate::StringOrNumber>,
    /// Indicates the sub-type of the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_sub_type_ind: Option<crate::StringOrNumber>,
    /// Locality identifier for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_loc_id: Option<String>,
    /// District identifier for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_dis_id: Option<String>,
    /// Neighbourhood identifier for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_nei_id: Option<String>,
    /// Associated organisation identifier for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_org_id: Option<String>,
    /// Name of the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_name: Option<String>,
    /// Translated name of the organisation in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_name_trans: Option<String>,
    /// Suffix of the locality for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_loc_sfx: Option<String>,
    /// Translated suffix of the locality for the organisation in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_loc_sfx_trans: Option<String>,
    /// Address of the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_adr: Option<String>,
    /// Translated address of the organisation in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_adr_trans: Option<String>,
    /// Indicates whether the organisation has a post office box.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_po_ind: Option<crate::StringOrNumber>,
    /// Post office box number or start of the post office box range associated with the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_po_start: Option<String>,
    /// End of the post office box range associated with the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_po_end: Option<String>,
    /// Additional information about the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_dsc: Option<String>,
    /// Translated additional information about the organisation in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_dsc_trans: Option<String>,
    /// Postal code for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_pcode: Option<String>,
    /// Final postal code for the organisation.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_pcode_fin: Option<String>,
    /// Script used for the organisation name.
    ///
    /// `Hani` = Kanji, `Hira` = Hiragana, `Latn` = Latin.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_script: Option<String>,
    /// Language used for the organisation name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub org_language: Option<String>,
    /// Identifier of the street (not unique).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_id: Option<String>,
    /// Permanent identifier of the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_key: Option<String>,
    /// Locality identifier for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_loc_id: Option<String>,
    /// District identifier for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_dis_id: Option<String>,
    /// Neighbourhood identifier for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_nei_id: Option<String>,
    /// Associated organisation identifier for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_org_id: Option<String>,
    /// Prefix of the street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_pfx: Option<String>,
    /// Translated prefix of the street name in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_pfx_trans: Option<String>,
    /// Preceding qualifier of the street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_qlf_pre: Option<String>,
    /// Translated preceding qualifier of the street name in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_qlf_pre_trans: Option<String>,
    /// Succeeding qualifier of the street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_qlf_suc: Option<String>,
    /// Translated succeeding qualifier of the street name in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_qlf_suc_trans: Option<String>,
    /// Name of the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_name: Option<String>,
    /// Translated name of the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_name_trans: Option<String>,
    /// Suffix of the locality for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_loc_sfx: Option<String>,
    /// Translated suffix of the locality for the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_loc_sfx_trans: Option<String>,
    /// Type of the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_type: Option<String>,
    /// Translated type of the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_type_trans: Option<String>,
    /// Abbreviation of the street type.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_type_abv: Option<String>,
    /// Translated abbreviation of the street type in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_type_abv_trans: Option<String>,
    /// Permanent identifier of the address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_adr_num_key: Option<String>,
    /// Lowest address number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_from_num: Option<crate::StringOrNumber>,
    /// Lowest unit number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_from_unit: Option<String>,
    /// Extension of the lowest address number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_from_alph: Option<String>,
    /// Highest address number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_to_num: Option<crate::StringOrNumber>,
    /// Highest unit number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_to_unit: Option<String>,
    /// Extension of the highest address number on the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_to_alph: Option<String>,
    /// Indicates whether the address range for this street contains even numbers, odd numbers, or both.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_evenodd: Option<crate::StringOrNumber>,
    /// Additional information about the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_dsc: Option<String>,
    /// Translated additional information about the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_dsc_trans: Option<String>,
    /// Identifier of the building for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_id: Option<String>,
    /// Name of the building for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_name: Option<String>,
    /// Translated name of the building for the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_name_trans: Option<String>,
    /// Type of the building for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_type: Option<String>,
    /// Translated type of the building for the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_type_trans: Option<String>,
    /// Additional information about the building for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_dsc: Option<String>,
    /// Translated additional information about the building for the street in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_blg_dsc_trans: Option<String>,
    /// Identifier of the associated street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_ref_str_id: Option<String>,
    /// Postal code for the street.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_pcode: Option<String>,
    /// Script used for the street name.
    ///
    /// `Hani` = Kanji, `Hira` = Hiragana, `Latn` = Latin.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_script: Option<String>,
    /// Language used for the street name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub str_language: Option<String>,
    /// Unique identifier of the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_id: Option<String>,
    /// Permanent identifier of the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_key: Option<String>,
    /// Locality identifier for the subdivision.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_loc_id: Option<String>,
    /// Suffix of the locality for the subdivision.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_loc_sfx: Option<String>,
    /// Translated suffix of the locality for the subdivision in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_loc_sfx_trans: Option<String>,
    /// Name of the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_name: Option<String>,
    /// Translated name of the district in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_name_trans: Option<String>,
    /// Suffix of the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_sfx: Option<String>,
    /// Translated suffix of the district in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_sfx_trans: Option<String>,
    /// Additional information about the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_dsc: Option<String>,
    /// Translated additional information about the district in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_dsc_trans: Option<String>,
    /// Postal code for the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_pcode: Option<String>,
    /// Final postal code for the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_dis_pcode_fin: Option<String>,
    /// Identifier of the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_id: Option<String>,
    /// Permanent identifier of the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_key: Option<String>,
    /// Name of the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_name: Option<String>,
    /// Translated name of the neighbourhood in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_name_trans: Option<String>,
    /// Suffix of the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_sfx: Option<String>,
    /// Translated suffix of the neighbourhood in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_sfx_trans: Option<String>,
    /// Start of the range of zone numbers to which the neighbourhood postal code corresponds.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_zone_from: Option<String>,
    /// End of the range of zone numbers to which the neighbourhood postal code corresponds.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_zone_to: Option<String>,
    /// Additional information about the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_dsc: Option<String>,
    /// Translated additional information about the neighbourhood in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_dsc_trans: Option<String>,
    /// Postal code for the neighbourhood.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_nei_pcode: Option<String>,
    /// Script used for the subdivision names.
    ///
    /// `Hani` = Kanji, `Hira` = Hiragana, `Latn` = Latin.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_script: Option<String>,
    /// Language used for the subdivision names.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sub_language: Option<String>,
    /// Unique identifier of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_id: Option<String>,
    /// Permanent identifier of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_key: Option<String>,
    /// Identifier of administrative division 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_id: Option<String>,
    /// Permanent identifier of administrative division 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_key: Option<String>,
    /// Name of administrative division 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_name: Option<String>,
    /// Translated name of administrative division 1 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_name_trans: Option<String>,
    /// Suffix of administrative division 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_sfx: Option<String>,
    /// Translated suffix of administrative division 1 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_sfx_trans: Option<String>,
    /// Abbreviation of administrative division 1.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_abv: Option<String>,
    /// Translated abbreviation of administrative division 1 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm1_abv_trans: Option<String>,
    /// Identifier of administrative division 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_id: Option<String>,
    /// Permanent identifier of administrative division 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_key: Option<String>,
    /// Name of administrative division 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_name: Option<String>,
    /// Translated name of administrative division 2 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_name_trans: Option<String>,
    /// Suffix of administrative division 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_sfx: Option<String>,
    /// Translated suffix of administrative division 2 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_sfx_trans: Option<String>,
    /// Abbreviation of administrative division 2.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_abv: Option<String>,
    /// Translated abbreviation of administrative division 2 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm2_abv_trans: Option<String>,
    /// Identifier of administrative division 3.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_id: Option<String>,
    /// Permanent identifier of administrative division 3.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_key: Option<String>,
    /// Name of administrative division 3.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_name: Option<String>,
    /// Translated name of administrative division 3 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_name_trans: Option<String>,
    /// Suffix of administrative division 3.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_sfx: Option<String>,
    /// Translated suffix of administrative division 3 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_sfx_trans: Option<String>,
    /// Abbreviation of administrative division 3.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_abv: Option<String>,
    /// Translated abbreviation of administrative division 3 in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_adm3_abv_trans: Option<String>,
    /// Name of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_name: Option<String>,
    /// Translated name of the locality in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_name_trans: Option<String>,
    /// Suffix of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_sfx: Option<String>,
    /// Translated suffix of the locality in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_sfx_trans: Option<String>,
    /// Postal code of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_pcode: Option<String>,
    /// Final postal code of the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_pcode_fin: Option<String>,
    /// Additional information about the locality.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_dsc: Option<String>,
    /// Translated additional information about the locality in Latin script.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_dsc_trans: Option<String>,
    /// Script used for the locality names.
    ///
    /// `Hani` = Kanji, `Hira` = Hiragana, `Latn` = Latin.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_script: Option<String>,
    /// Language used for the locality names.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub loc_language: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for UpujpAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            language: crate::runtime::take(&mut m, "language"),
            script: crate::runtime::take(&mut m, "script"),
            address: crate::runtime::take(&mut m, "address"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            neighbourhood: crate::runtime::take(&mut m, "neighbourhood"),
            district: crate::runtime::take(&mut m, "district"),
            city: crate::runtime::take(&mut m, "city"),
            prefecture: crate::runtime::take(&mut m, "prefecture"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            org_id: crate::runtime::take(&mut m, "org_id"),
            org_type_ind: crate::runtime::take(&mut m, "org_type_ind"),
            org_sub_type_ind: crate::runtime::take(&mut m, "org_sub_type_ind"),
            org_loc_id: crate::runtime::take(&mut m, "org_loc_id"),
            org_dis_id: crate::runtime::take(&mut m, "org_dis_id"),
            org_nei_id: crate::runtime::take(&mut m, "org_nei_id"),
            org_org_id: crate::runtime::take(&mut m, "org_org_id"),
            org_name: crate::runtime::take(&mut m, "org_name"),
            org_name_trans: crate::runtime::take(&mut m, "org_name_trans"),
            org_loc_sfx: crate::runtime::take(&mut m, "org_loc_sfx"),
            org_loc_sfx_trans: crate::runtime::take(&mut m, "org_loc_sfx_trans"),
            org_adr: crate::runtime::take(&mut m, "org_adr"),
            org_adr_trans: crate::runtime::take(&mut m, "org_adr_trans"),
            org_po_ind: crate::runtime::take(&mut m, "org_po_ind"),
            org_po_start: crate::runtime::take(&mut m, "org_po_start"),
            org_po_end: crate::runtime::take(&mut m, "org_po_end"),
            org_dsc: crate::runtime::take(&mut m, "org_dsc"),
            org_dsc_trans: crate::runtime::take(&mut m, "org_dsc_trans"),
            org_pcode: crate::runtime::take(&mut m, "org_pcode"),
            org_pcode_fin: crate::runtime::take(&mut m, "org_pcode_fin"),
            org_script: crate::runtime::take(&mut m, "org_script"),
            org_language: crate::runtime::take(&mut m, "org_language"),
            str_id: crate::runtime::take(&mut m, "str_id"),
            str_key: crate::runtime::take(&mut m, "str_key"),
            str_loc_id: crate::runtime::take(&mut m, "str_loc_id"),
            str_dis_id: crate::runtime::take(&mut m, "str_dis_id"),
            str_nei_id: crate::runtime::take(&mut m, "str_nei_id"),
            str_org_id: crate::runtime::take(&mut m, "str_org_id"),
            str_pfx: crate::runtime::take(&mut m, "str_pfx"),
            str_pfx_trans: crate::runtime::take(&mut m, "str_pfx_trans"),
            str_qlf_pre: crate::runtime::take(&mut m, "str_qlf_pre"),
            str_qlf_pre_trans: crate::runtime::take(&mut m, "str_qlf_pre_trans"),
            str_qlf_suc: crate::runtime::take(&mut m, "str_qlf_suc"),
            str_qlf_suc_trans: crate::runtime::take(&mut m, "str_qlf_suc_trans"),
            str_name: crate::runtime::take(&mut m, "str_name"),
            str_name_trans: crate::runtime::take(&mut m, "str_name_trans"),
            str_loc_sfx: crate::runtime::take(&mut m, "str_loc_sfx"),
            str_loc_sfx_trans: crate::runtime::take(&mut m, "str_loc_sfx_trans"),
            str_type: crate::runtime::take(&mut m, "str_type"),
            str_type_trans: crate::runtime::take(&mut m, "str_type_trans"),
            str_type_abv: crate::runtime::take(&mut m, "str_type_abv"),
            str_type_abv_trans: crate::runtime::take(&mut m, "str_type_abv_trans"),
            str_adr_num_key: crate::runtime::take(&mut m, "str_adr_num_key"),
            str_from_num: crate::runtime::take(&mut m, "str_from_num"),
            str_from_unit: crate::runtime::take(&mut m, "str_from_unit"),
            str_from_alph: crate::runtime::take(&mut m, "str_from_alph"),
            str_to_num: crate::runtime::take(&mut m, "str_to_num"),
            str_to_unit: crate::runtime::take(&mut m, "str_to_unit"),
            str_to_alph: crate::runtime::take(&mut m, "str_to_alph"),
            str_evenodd: crate::runtime::take(&mut m, "str_evenodd"),
            str_dsc: crate::runtime::take(&mut m, "str_dsc"),
            str_dsc_trans: crate::runtime::take(&mut m, "str_dsc_trans"),
            str_blg_id: crate::runtime::take(&mut m, "str_blg_id"),
            str_blg_name: crate::runtime::take(&mut m, "str_blg_name"),
            str_blg_name_trans: crate::runtime::take(&mut m, "str_blg_name_trans"),
            str_blg_type: crate::runtime::take(&mut m, "str_blg_type"),
            str_blg_type_trans: crate::runtime::take(&mut m, "str_blg_type_trans"),
            str_blg_dsc: crate::runtime::take(&mut m, "str_blg_dsc"),
            str_blg_dsc_trans: crate::runtime::take(&mut m, "str_blg_dsc_trans"),
            str_ref_str_id: crate::runtime::take(&mut m, "str_ref_str_id"),
            str_pcode: crate::runtime::take(&mut m, "str_pcode"),
            str_script: crate::runtime::take(&mut m, "str_script"),
            str_language: crate::runtime::take(&mut m, "str_language"),
            sub_dis_id: crate::runtime::take(&mut m, "sub_dis_id"),
            sub_dis_key: crate::runtime::take(&mut m, "sub_dis_key"),
            sub_loc_id: crate::runtime::take(&mut m, "sub_loc_id"),
            sub_loc_sfx: crate::runtime::take(&mut m, "sub_loc_sfx"),
            sub_loc_sfx_trans: crate::runtime::take(&mut m, "sub_loc_sfx_trans"),
            sub_dis_name: crate::runtime::take(&mut m, "sub_dis_name"),
            sub_dis_name_trans: crate::runtime::take(&mut m, "sub_dis_name_trans"),
            sub_dis_sfx: crate::runtime::take(&mut m, "sub_dis_sfx"),
            sub_dis_sfx_trans: crate::runtime::take(&mut m, "sub_dis_sfx_trans"),
            sub_dis_dsc: crate::runtime::take(&mut m, "sub_dis_dsc"),
            sub_dis_dsc_trans: crate::runtime::take(&mut m, "sub_dis_dsc_trans"),
            sub_dis_pcode: crate::runtime::take(&mut m, "sub_dis_pcode"),
            sub_dis_pcode_fin: crate::runtime::take(&mut m, "sub_dis_pcode_fin"),
            sub_nei_id: crate::runtime::take(&mut m, "sub_nei_id"),
            sub_nei_key: crate::runtime::take(&mut m, "sub_nei_key"),
            sub_nei_name: crate::runtime::take(&mut m, "sub_nei_name"),
            sub_nei_name_trans: crate::runtime::take(&mut m, "sub_nei_name_trans"),
            sub_nei_sfx: crate::runtime::take(&mut m, "sub_nei_sfx"),
            sub_nei_sfx_trans: crate::runtime::take(&mut m, "sub_nei_sfx_trans"),
            sub_nei_zone_from: crate::runtime::take(&mut m, "sub_nei_zone_from"),
            sub_nei_zone_to: crate::runtime::take(&mut m, "sub_nei_zone_to"),
            sub_nei_dsc: crate::runtime::take(&mut m, "sub_nei_dsc"),
            sub_nei_dsc_trans: crate::runtime::take(&mut m, "sub_nei_dsc_trans"),
            sub_nei_pcode: crate::runtime::take(&mut m, "sub_nei_pcode"),
            sub_script: crate::runtime::take(&mut m, "sub_script"),
            sub_language: crate::runtime::take(&mut m, "sub_language"),
            loc_id: crate::runtime::take(&mut m, "loc_id"),
            loc_key: crate::runtime::take(&mut m, "loc_key"),
            loc_adm1_id: crate::runtime::take(&mut m, "loc_adm1_id"),
            loc_adm1_key: crate::runtime::take(&mut m, "loc_adm1_key"),
            loc_adm1_name: crate::runtime::take(&mut m, "loc_adm1_name"),
            loc_adm1_name_trans: crate::runtime::take(&mut m, "loc_adm1_name_trans"),
            loc_adm1_sfx: crate::runtime::take(&mut m, "loc_adm1_sfx"),
            loc_adm1_sfx_trans: crate::runtime::take(&mut m, "loc_adm1_sfx_trans"),
            loc_adm1_abv: crate::runtime::take(&mut m, "loc_adm1_abv"),
            loc_adm1_abv_trans: crate::runtime::take(&mut m, "loc_adm1_abv_trans"),
            loc_adm2_id: crate::runtime::take(&mut m, "loc_adm2_id"),
            loc_adm2_key: crate::runtime::take(&mut m, "loc_adm2_key"),
            loc_adm2_name: crate::runtime::take(&mut m, "loc_adm2_name"),
            loc_adm2_name_trans: crate::runtime::take(&mut m, "loc_adm2_name_trans"),
            loc_adm2_sfx: crate::runtime::take(&mut m, "loc_adm2_sfx"),
            loc_adm2_sfx_trans: crate::runtime::take(&mut m, "loc_adm2_sfx_trans"),
            loc_adm2_abv: crate::runtime::take(&mut m, "loc_adm2_abv"),
            loc_adm2_abv_trans: crate::runtime::take(&mut m, "loc_adm2_abv_trans"),
            loc_adm3_id: crate::runtime::take(&mut m, "loc_adm3_id"),
            loc_adm3_key: crate::runtime::take(&mut m, "loc_adm3_key"),
            loc_adm3_name: crate::runtime::take(&mut m, "loc_adm3_name"),
            loc_adm3_name_trans: crate::runtime::take(&mut m, "loc_adm3_name_trans"),
            loc_adm3_sfx: crate::runtime::take(&mut m, "loc_adm3_sfx"),
            loc_adm3_sfx_trans: crate::runtime::take(&mut m, "loc_adm3_sfx_trans"),
            loc_adm3_abv: crate::runtime::take(&mut m, "loc_adm3_abv"),
            loc_adm3_abv_trans: crate::runtime::take(&mut m, "loc_adm3_abv_trans"),
            loc_name: crate::runtime::take(&mut m, "loc_name"),
            loc_name_trans: crate::runtime::take(&mut m, "loc_name_trans"),
            loc_sfx: crate::runtime::take(&mut m, "loc_sfx"),
            loc_sfx_trans: crate::runtime::take(&mut m, "loc_sfx_trans"),
            loc_pcode: crate::runtime::take(&mut m, "loc_pcode"),
            loc_pcode_fin: crate::runtime::take(&mut m, "loc_pcode_fin"),
            loc_dsc: crate::runtime::take(&mut m, "loc_dsc"),
            loc_dsc_trans: crate::runtime::take(&mut m, "loc_dsc_trans"),
            loc_script: crate::runtime::take(&mut m, "loc_script"),
            loc_language: crate::runtime::take(&mut m, "loc_language"),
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
        crate::runtime::put(&mut m, "script", &self.script);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "neighbourhood", &self.neighbourhood);
        crate::runtime::put(&mut m, "district", &self.district);
        crate::runtime::put(&mut m, "city", &self.city);
        crate::runtime::put(&mut m, "prefecture", &self.prefecture);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "org_id", &self.org_id);
        crate::runtime::put(&mut m, "org_type_ind", &self.org_type_ind);
        crate::runtime::put(&mut m, "org_sub_type_ind", &self.org_sub_type_ind);
        crate::runtime::put(&mut m, "org_loc_id", &self.org_loc_id);
        crate::runtime::put(&mut m, "org_dis_id", &self.org_dis_id);
        crate::runtime::put(&mut m, "org_nei_id", &self.org_nei_id);
        crate::runtime::put(&mut m, "org_org_id", &self.org_org_id);
        crate::runtime::put(&mut m, "org_name", &self.org_name);
        crate::runtime::put(&mut m, "org_name_trans", &self.org_name_trans);
        crate::runtime::put(&mut m, "org_loc_sfx", &self.org_loc_sfx);
        crate::runtime::put(&mut m, "org_loc_sfx_trans", &self.org_loc_sfx_trans);
        crate::runtime::put(&mut m, "org_adr", &self.org_adr);
        crate::runtime::put(&mut m, "org_adr_trans", &self.org_adr_trans);
        crate::runtime::put(&mut m, "org_po_ind", &self.org_po_ind);
        crate::runtime::put(&mut m, "org_po_start", &self.org_po_start);
        crate::runtime::put(&mut m, "org_po_end", &self.org_po_end);
        crate::runtime::put(&mut m, "org_dsc", &self.org_dsc);
        crate::runtime::put(&mut m, "org_dsc_trans", &self.org_dsc_trans);
        crate::runtime::put(&mut m, "org_pcode", &self.org_pcode);
        crate::runtime::put(&mut m, "org_pcode_fin", &self.org_pcode_fin);
        crate::runtime::put(&mut m, "org_script", &self.org_script);
        crate::runtime::put(&mut m, "org_language", &self.org_language);
        crate::runtime::put(&mut m, "str_id", &self.str_id);
        crate::runtime::put(&mut m, "str_key", &self.str_key);
        crate::runtime::put(&mut m, "str_loc_id", &self.str_loc_id);
        crate::runtime::put(&mut m, "str_dis_id", &self.str_dis_id);
        crate::runtime::put(&mut m, "str_nei_id", &self.str_nei_id);
        crate::runtime::put(&mut m, "str_org_id", &self.str_org_id);
        crate::runtime::put(&mut m, "str_pfx", &self.str_pfx);
        crate::runtime::put(&mut m, "str_pfx_trans", &self.str_pfx_trans);
        crate::runtime::put(&mut m, "str_qlf_pre", &self.str_qlf_pre);
        crate::runtime::put(&mut m, "str_qlf_pre_trans", &self.str_qlf_pre_trans);
        crate::runtime::put(&mut m, "str_qlf_suc", &self.str_qlf_suc);
        crate::runtime::put(&mut m, "str_qlf_suc_trans", &self.str_qlf_suc_trans);
        crate::runtime::put(&mut m, "str_name", &self.str_name);
        crate::runtime::put(&mut m, "str_name_trans", &self.str_name_trans);
        crate::runtime::put(&mut m, "str_loc_sfx", &self.str_loc_sfx);
        crate::runtime::put(&mut m, "str_loc_sfx_trans", &self.str_loc_sfx_trans);
        crate::runtime::put(&mut m, "str_type", &self.str_type);
        crate::runtime::put(&mut m, "str_type_trans", &self.str_type_trans);
        crate::runtime::put(&mut m, "str_type_abv", &self.str_type_abv);
        crate::runtime::put(&mut m, "str_type_abv_trans", &self.str_type_abv_trans);
        crate::runtime::put(&mut m, "str_adr_num_key", &self.str_adr_num_key);
        crate::runtime::put(&mut m, "str_from_num", &self.str_from_num);
        crate::runtime::put(&mut m, "str_from_unit", &self.str_from_unit);
        crate::runtime::put(&mut m, "str_from_alph", &self.str_from_alph);
        crate::runtime::put(&mut m, "str_to_num", &self.str_to_num);
        crate::runtime::put(&mut m, "str_to_unit", &self.str_to_unit);
        crate::runtime::put(&mut m, "str_to_alph", &self.str_to_alph);
        crate::runtime::put(&mut m, "str_evenodd", &self.str_evenodd);
        crate::runtime::put(&mut m, "str_dsc", &self.str_dsc);
        crate::runtime::put(&mut m, "str_dsc_trans", &self.str_dsc_trans);
        crate::runtime::put(&mut m, "str_blg_id", &self.str_blg_id);
        crate::runtime::put(&mut m, "str_blg_name", &self.str_blg_name);
        crate::runtime::put(&mut m, "str_blg_name_trans", &self.str_blg_name_trans);
        crate::runtime::put(&mut m, "str_blg_type", &self.str_blg_type);
        crate::runtime::put(&mut m, "str_blg_type_trans", &self.str_blg_type_trans);
        crate::runtime::put(&mut m, "str_blg_dsc", &self.str_blg_dsc);
        crate::runtime::put(&mut m, "str_blg_dsc_trans", &self.str_blg_dsc_trans);
        crate::runtime::put(&mut m, "str_ref_str_id", &self.str_ref_str_id);
        crate::runtime::put(&mut m, "str_pcode", &self.str_pcode);
        crate::runtime::put(&mut m, "str_script", &self.str_script);
        crate::runtime::put(&mut m, "str_language", &self.str_language);
        crate::runtime::put(&mut m, "sub_dis_id", &self.sub_dis_id);
        crate::runtime::put(&mut m, "sub_dis_key", &self.sub_dis_key);
        crate::runtime::put(&mut m, "sub_loc_id", &self.sub_loc_id);
        crate::runtime::put(&mut m, "sub_loc_sfx", &self.sub_loc_sfx);
        crate::runtime::put(&mut m, "sub_loc_sfx_trans", &self.sub_loc_sfx_trans);
        crate::runtime::put(&mut m, "sub_dis_name", &self.sub_dis_name);
        crate::runtime::put(&mut m, "sub_dis_name_trans", &self.sub_dis_name_trans);
        crate::runtime::put(&mut m, "sub_dis_sfx", &self.sub_dis_sfx);
        crate::runtime::put(&mut m, "sub_dis_sfx_trans", &self.sub_dis_sfx_trans);
        crate::runtime::put(&mut m, "sub_dis_dsc", &self.sub_dis_dsc);
        crate::runtime::put(&mut m, "sub_dis_dsc_trans", &self.sub_dis_dsc_trans);
        crate::runtime::put(&mut m, "sub_dis_pcode", &self.sub_dis_pcode);
        crate::runtime::put(&mut m, "sub_dis_pcode_fin", &self.sub_dis_pcode_fin);
        crate::runtime::put(&mut m, "sub_nei_id", &self.sub_nei_id);
        crate::runtime::put(&mut m, "sub_nei_key", &self.sub_nei_key);
        crate::runtime::put(&mut m, "sub_nei_name", &self.sub_nei_name);
        crate::runtime::put(&mut m, "sub_nei_name_trans", &self.sub_nei_name_trans);
        crate::runtime::put(&mut m, "sub_nei_sfx", &self.sub_nei_sfx);
        crate::runtime::put(&mut m, "sub_nei_sfx_trans", &self.sub_nei_sfx_trans);
        crate::runtime::put(&mut m, "sub_nei_zone_from", &self.sub_nei_zone_from);
        crate::runtime::put(&mut m, "sub_nei_zone_to", &self.sub_nei_zone_to);
        crate::runtime::put(&mut m, "sub_nei_dsc", &self.sub_nei_dsc);
        crate::runtime::put(&mut m, "sub_nei_dsc_trans", &self.sub_nei_dsc_trans);
        crate::runtime::put(&mut m, "sub_nei_pcode", &self.sub_nei_pcode);
        crate::runtime::put(&mut m, "sub_script", &self.sub_script);
        crate::runtime::put(&mut m, "sub_language", &self.sub_language);
        crate::runtime::put(&mut m, "loc_id", &self.loc_id);
        crate::runtime::put(&mut m, "loc_key", &self.loc_key);
        crate::runtime::put(&mut m, "loc_adm1_id", &self.loc_adm1_id);
        crate::runtime::put(&mut m, "loc_adm1_key", &self.loc_adm1_key);
        crate::runtime::put(&mut m, "loc_adm1_name", &self.loc_adm1_name);
        crate::runtime::put(&mut m, "loc_adm1_name_trans", &self.loc_adm1_name_trans);
        crate::runtime::put(&mut m, "loc_adm1_sfx", &self.loc_adm1_sfx);
        crate::runtime::put(&mut m, "loc_adm1_sfx_trans", &self.loc_adm1_sfx_trans);
        crate::runtime::put(&mut m, "loc_adm1_abv", &self.loc_adm1_abv);
        crate::runtime::put(&mut m, "loc_adm1_abv_trans", &self.loc_adm1_abv_trans);
        crate::runtime::put(&mut m, "loc_adm2_id", &self.loc_adm2_id);
        crate::runtime::put(&mut m, "loc_adm2_key", &self.loc_adm2_key);
        crate::runtime::put(&mut m, "loc_adm2_name", &self.loc_adm2_name);
        crate::runtime::put(&mut m, "loc_adm2_name_trans", &self.loc_adm2_name_trans);
        crate::runtime::put(&mut m, "loc_adm2_sfx", &self.loc_adm2_sfx);
        crate::runtime::put(&mut m, "loc_adm2_sfx_trans", &self.loc_adm2_sfx_trans);
        crate::runtime::put(&mut m, "loc_adm2_abv", &self.loc_adm2_abv);
        crate::runtime::put(&mut m, "loc_adm2_abv_trans", &self.loc_adm2_abv_trans);
        crate::runtime::put(&mut m, "loc_adm3_id", &self.loc_adm3_id);
        crate::runtime::put(&mut m, "loc_adm3_key", &self.loc_adm3_key);
        crate::runtime::put(&mut m, "loc_adm3_name", &self.loc_adm3_name);
        crate::runtime::put(&mut m, "loc_adm3_name_trans", &self.loc_adm3_name_trans);
        crate::runtime::put(&mut m, "loc_adm3_sfx", &self.loc_adm3_sfx);
        crate::runtime::put(&mut m, "loc_adm3_sfx_trans", &self.loc_adm3_sfx_trans);
        crate::runtime::put(&mut m, "loc_adm3_abv", &self.loc_adm3_abv);
        crate::runtime::put(&mut m, "loc_adm3_abv_trans", &self.loc_adm3_abv_trans);
        crate::runtime::put(&mut m, "loc_name", &self.loc_name);
        crate::runtime::put(&mut m, "loc_name_trans", &self.loc_name_trans);
        crate::runtime::put(&mut m, "loc_sfx", &self.loc_sfx);
        crate::runtime::put(&mut m, "loc_sfx_trans", &self.loc_sfx_trans);
        crate::runtime::put(&mut m, "loc_pcode", &self.loc_pcode);
        crate::runtime::put(&mut m, "loc_pcode_fin", &self.loc_pcode_fin);
        crate::runtime::put(&mut m, "loc_dsc", &self.loc_dsc);
        crate::runtime::put(&mut m, "loc_dsc_trans", &self.loc_dsc_trans);
        crate::runtime::put(&mut m, "loc_script", &self.loc_script);
        crate::runtime::put(&mut m, "loc_language", &self.loc_language);
        m
    }
}

crate::runtime::object_serde!(UpujpAddress);
