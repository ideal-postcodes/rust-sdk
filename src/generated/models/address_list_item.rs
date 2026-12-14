// Generated from the OpenAPI spec. Do not edit.

/// A single address, as returned by the postcode and address list endpoints. Every other endpoint returns `Address`, the same set of fields with `native` on every record.
///
/// The standard Ideal Postcodes address. Its fields follow the layout UK address databases typically use, and much of it reflects Royal Mail's Postcode Address File, the UK's primary address database.
///
/// The API converts non-UK addresses into the same UK layout so they insert into a standard address database.
///
/// Pay attention to the address lines (`line_1`, `line_2` and `line_3`), post town, postcode, county and country. Together they are all you need to identify an address uniquely, in the UK or as an international address.
///
/// For international addresses, cities map to `post_town` and states map to `county`.
///
/// Addresses from AddressBase (`ab`, `abp`) and non-UK datasets also carry a `native` object: the raw record from its source dataset, with local detail the standard fields cannot hold. It is never returned for the Royal Mail PAF family (`paf`, `mr`, `nyb`, `pafa`, `pafw`) on these two endpoints. E.g.
///
/// - ECAD records say whether an address sits in a Gaeltacht (Irish-speaking) district and whether the building is residential or commercial
/// - USPS records carry the carrier route and congressional district
/// - Kadaster records carry the floor area, year of completion and use (residential, office, retail)
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AddressListItem {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Indicates the provenance of an address.
    ///
    /// Always sent by the API.
    pub dataset: Option<super::Dataset>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<super::CountryIso>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<super::CountryIso2>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<super::Country>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// First address line. Often contains premise and thoroughfare information. For a commercial premise the first line is the full name of the registered organisation. Never empty.
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. Often contains thoroughfare and locality information. May be empty.
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Third address line. Takes the address elements left after `line_1` and `line_2` are filled; where the address needs more than three lines the remaining elements are joined into `line_3`, comma separated. May be empty.
    ///
    /// Always sent by the API.
    pub line_3: Option<String>,
    /// The town or city used to route mail to the address. For UK addresses this is the Royal Mail post town, which is a routing instruction rather than the nearest town geographically. Present on every address.
    ///
    /// Always sent by the API.
    pub post_town: Option<String>,
    /// Correctly formatted postcode. Capitalised and spaced. Empty (`""`) where the address has no postcode.
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Whatever county data is available for the address. Normally the postal county. If that is not present it falls back to the administrative county, then to the traditional county. May be empty where none of the three is present.
    ///
    /// Always sent by the API.
    pub county: Option<String>,
    /// Short code representing the county or province. May be empty (`""`)
    ///
    /// Always sent by the API.
    pub county_code: Option<String>,
    /// UPRN stands for Unique Property Reference Number and is maintained by the Ordnance Survey (OS). Local governments in the UK have allocated a unique number for each piece of land or property.
    ///
    /// Up to 12 digits in length.
    ///
    /// Multiple Residence premises currently share the same UPRN as the parent premise.
    ///
    /// May not be available for a small number of Great Britain addresses due to longer update cycles for Ordnance Survey's AddressBase datasets. Returns empty string "" in these instances, as it does for addresses outside the UK.
    ///
    /// Although UPRN takes an integer format, we encode and transmit this data as strings. As a 12-digit number, the UPRN can exceed the maximum safe integer `Number.MAX_SAFE_INTEGER` in most browsers causing this data point to be corrupted.
    ///
    /// Take special care when storing UPRN. As a 12-digit identifier, you will need 64 bits to encode every possible UPRN value. This means applications like Excel will corrupt cells containing UPRN values.
    ///
    /// Always sent by the API.
    pub uprn: Option<String>,
    /// UDPRN stands for 'Unique Delivery Point Reference Number'. Royal Mail assigns a unique UDPRN code for each premise on PAF. Simple, unique reference number for each Delivery Point. Unlikely to be reused when an address expires.
    ///
    /// Up to 8-digit numeric code. A new UDPRN is automatically assigned to each new Delivery Point added to PAF.
    ///
    /// Returns `0` on a UK dataset that carries no UDPRN for the address, and an empty string `""` on a non-UK address. Use `id` for an identifier present on every address.
    ///
    /// Always sent by the API.
    pub udprn: Option<crate::StringOrNumber>,
    /// A small minority of individual premises (as identified by a UDPRN) may have multiple occupants behind the same letterbox. These are known as Multiple Residence occupants and can be queried via the Multiple Residence dataset. Simple, unique reference number for each Multiple Residence occupant.
    ///
    /// Note: this will be an empty string `""` when not used.
    ///
    /// Always sent by the API.
    pub umprn: Option<crate::StringOrNumber>,
    /// The first part of a postcode is known as the outward code. e.g. The outward code of BR8 7RE is BR8. Enables mail to be sorted to the correct local area for delivery. This part of the code contains the area and the district to which the mail is to be delivered, e.g. 'PO1', 'SW1A' or 'B23'.
    ///
    /// Empty (`""`) where the address has no UK postcode.
    ///
    /// Always sent by the API.
    pub postcode_outward: Option<String>,
    /// The second part of a postcode is known as the inward code. e.g. The inward code of BR8 7RE is 7RE.
    ///
    /// The number identifies the sector in the postal district. The number is followed by 2 letters. The letters then define one or more properties in that sector.
    ///
    /// Empty (`""`) where the address has no UK postcode.
    ///
    /// Always sent by the API.
    pub postcode_inward: Option<String>,
    /// A locality that qualifies the thoroughfare. Used where the same thoroughfare name occurs more than once in a post town and no dependant thoroughfare distinguishes them. May be empty.
    ///
    /// Always sent by the API.
    pub dependant_locality: Option<String>,
    /// Supplements dependant locality. Supplied where the dependant locality itself occurs twice in the same locality. May be empty.
    ///
    /// Always sent by the API.
    pub double_dependant_locality: Option<String>,
    /// Also known as the street or road name. May be empty.
    ///
    /// Always sent by the API.
    pub thoroughfare: Option<String>,
    /// Supplements thoroughfare. Used where a thoroughfare name occurs twice in the same post town, to identify the address uniquely. May be empty.
    ///
    /// Always sent by the API.
    pub dependant_thoroughfare: Option<String>,
    /// Number identifying the premise on a thoroughfare or dependant thoroughfare. May be empty.
    ///
    /// Always sent by the API.
    pub building_number: Option<String>,
    /// Name of a residential or commercial premise. May be empty.
    ///
    /// Examples:
    ///   - The Manor
    ///   - 1-2
    ///   - A
    ///   - 12A
    ///   - K
    ///   - Victoria House
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// Identifies a unit where a premise is split into flats, apartments or business units. Cannot be present without either building_name or building_number. E.g. Flat 1, A, 10B. May be empty.
    ///
    /// Always sent by the API.
    pub sub_building_name: Option<String>,
    /// PO Box number for the address, occasionally a combination of numbers and letters. Allocated to Large User postcodes only. May be empty.
    ///
    /// Always sent by the API.
    pub po_box: Option<String>,
    /// Supplements organisation name to identify a department within the organisation. May be empty.
    ///
    /// Always sent by the API.
    pub department_name: Option<String>,
    /// Name of the business or organisation at this address. May be empty.
    ///
    /// Always sent by the API.
    pub organisation_name: Option<String>,
    /// Royal Mail postcode user type. UK addresses only.
    ///
    ///   - `S` small user. The postcode identifies a group of delivery points. There are on average 19 delivery points per postcode, and never more than 100
    ///   - `L` large user. The postcode is assigned to a single address, either because of the volume of mail it receives or because a PO Box or Selectapost service is set up
    ///
    /// Empty (`""`) where not applicable.
    ///
    /// Always sent by the API.
    pub postcode_type: Option<serde_json::Value>,
    /// `Y` where an organisation is present at a small user postcode. Empty (`""`) otherwise. UK addresses only.
    ///
    /// Always sent by the API.
    pub su_organisation_indicator: Option<String>,
    /// Two-character code (the first numeric, the second alphabetical) which, added to the postcode, uniquely identifies a delivery point. May be reused once a delivery point is deleted, though not until every remaining code in the range has been allocated. Always `1A` for a large user postcode, since each large user has its own postcode. Empty (`""`) where not available.
    ///
    /// Always sent by the API.
    pub delivery_point_suffix: Option<String>,
    /// A pre-computed string which sensibly combines building_number, building_name and sub_building_name. Those three fields hold raw dataset values and can be difficult to parse if you are unaware of how they work together, so we also provide this single, simple premise string. Ideal if you want to pull premise information and thoroughfare information separately instead of using our address lines data.
    ///
    /// Always sent by the API.
    pub premise: Option<String>,
    /// The current administrative county to which the postcode has been assigned.
    ///
    /// A Unitary Authority name, where one is present. If there is no Unitary Authority, the County name is used. This information is not static, because County boundaries may change due to administrative changes.
    ///
    /// Source: ONS. May be empty.
    ///
    /// Always sent by the API.
    pub administrative_county: Option<String>,
    /// Postal counties were used for the distribution of mail before the Postcode system was introduced in the 1970s. The Former Postal County was the Administrative County at the time. This data rarely changes. May be empty.
    ///
    /// Always sent by the API.
    pub postal_county: Option<String>,
    /// Traditional counties are provided by the Association of British Counties. It is historical data, and can date from the 1800s. May be empty.
    ///
    /// Always sent by the API.
    pub traditional_county: Option<String>,
    /// The current district/unitary authority to which the postcode has been assigned. May be empty.
    ///
    /// Always sent by the API.
    pub district: Option<String>,
    /// The current administrative/electoral area to which the postcode has been assigned. May be empty for a small number of addresses.
    ///
    /// Always sent by the API.
    pub ward: Option<String>,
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
    /// Eastings reference using the [Ordnance Survey National Grid reference system](https://en.wikipedia.org/wiki/Ordnance_Survey_National_Grid).
    ///
    /// Northern Ireland Eastings use the [Irish Grid Reference System](https://en.wikipedia.org/wiki/Irish_grid_reference_system).
    ///
    /// Metres from origin. E.g. `550458`
    ///
    /// Returns an empty string if no location data is available. Otherwise a number is returned.
    ///
    /// Always sent by the API.
    pub eastings: Option<crate::StringOrNumber>,
    /// Northings reference using the [Ordnance Survey National Grid reference system](https://en.wikipedia.org/wiki/Ordnance_Survey_National_Grid).
    ///
    /// Northern Ireland Northings use the [Irish Grid Reference System](https://en.wikipedia.org/wiki/Irish_grid_reference_system).
    ///
    /// Metres from origin. E.g. `180458`
    ///
    /// Returns an empty string if no location data is available. Otherwise a number is returned.
    ///
    /// Always sent by the API.
    pub northings: Option<crate::StringOrNumber>,
    /// The raw dataset record backing this address. On these two endpoints it is returned for AddressBase (`ab`, `abp`) and non-UK datasets only, never for the PAF family. Use any other endpoint for a PAF native record.
    pub native: Option<AddressListItemNative>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AddressListItem {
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
            post_town: crate::runtime::take(&mut m, "post_town"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            county: crate::runtime::take(&mut m, "county"),
            county_code: crate::runtime::take(&mut m, "county_code"),
            uprn: crate::runtime::take(&mut m, "uprn"),
            udprn: crate::runtime::take(&mut m, "udprn"),
            umprn: crate::runtime::take(&mut m, "umprn"),
            postcode_outward: crate::runtime::take(&mut m, "postcode_outward"),
            postcode_inward: crate::runtime::take(&mut m, "postcode_inward"),
            dependant_locality: crate::runtime::take(&mut m, "dependant_locality"),
            double_dependant_locality: crate::runtime::take(&mut m, "double_dependant_locality"),
            thoroughfare: crate::runtime::take(&mut m, "thoroughfare"),
            dependant_thoroughfare: crate::runtime::take(&mut m, "dependant_thoroughfare"),
            building_number: crate::runtime::take(&mut m, "building_number"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            sub_building_name: crate::runtime::take(&mut m, "sub_building_name"),
            po_box: crate::runtime::take(&mut m, "po_box"),
            department_name: crate::runtime::take(&mut m, "department_name"),
            organisation_name: crate::runtime::take(&mut m, "organisation_name"),
            postcode_type: crate::runtime::take(&mut m, "postcode_type"),
            su_organisation_indicator: crate::runtime::take(&mut m, "su_organisation_indicator"),
            delivery_point_suffix: crate::runtime::take(&mut m, "delivery_point_suffix"),
            premise: crate::runtime::take(&mut m, "premise"),
            administrative_county: crate::runtime::take(&mut m, "administrative_county"),
            postal_county: crate::runtime::take(&mut m, "postal_county"),
            traditional_county: crate::runtime::take(&mut m, "traditional_county"),
            district: crate::runtime::take(&mut m, "district"),
            ward: crate::runtime::take(&mut m, "ward"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            eastings: crate::runtime::take(&mut m, "eastings"),
            northings: crate::runtime::take(&mut m, "northings"),
            native: crate::runtime::take(&mut m, "native"),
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
        crate::runtime::put(&mut m, "post_town", &self.post_town);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "county", &self.county);
        crate::runtime::put(&mut m, "county_code", &self.county_code);
        crate::runtime::put(&mut m, "uprn", &self.uprn);
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "umprn", &self.umprn);
        crate::runtime::put(&mut m, "postcode_outward", &self.postcode_outward);
        crate::runtime::put(&mut m, "postcode_inward", &self.postcode_inward);
        crate::runtime::put(&mut m, "dependant_locality", &self.dependant_locality);
        crate::runtime::put(
            &mut m,
            "double_dependant_locality",
            &self.double_dependant_locality,
        );
        crate::runtime::put(&mut m, "thoroughfare", &self.thoroughfare);
        crate::runtime::put(
            &mut m,
            "dependant_thoroughfare",
            &self.dependant_thoroughfare,
        );
        crate::runtime::put(&mut m, "building_number", &self.building_number);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "sub_building_name", &self.sub_building_name);
        crate::runtime::put(&mut m, "po_box", &self.po_box);
        crate::runtime::put(&mut m, "department_name", &self.department_name);
        crate::runtime::put(&mut m, "organisation_name", &self.organisation_name);
        crate::runtime::put(&mut m, "postcode_type", &self.postcode_type);
        crate::runtime::put(
            &mut m,
            "su_organisation_indicator",
            &self.su_organisation_indicator,
        );
        crate::runtime::put(&mut m, "delivery_point_suffix", &self.delivery_point_suffix);
        crate::runtime::put(&mut m, "premise", &self.premise);
        crate::runtime::put(&mut m, "administrative_county", &self.administrative_county);
        crate::runtime::put(&mut m, "postal_county", &self.postal_county);
        crate::runtime::put(&mut m, "traditional_county", &self.traditional_county);
        crate::runtime::put(&mut m, "district", &self.district);
        crate::runtime::put(&mut m, "ward", &self.ward);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "eastings", &self.eastings);
        crate::runtime::put(&mut m, "northings", &self.northings);
        crate::runtime::put(&mut m, "native", &self.native);
        m
    }
}

crate::runtime::object_serde!(AddressListItem);

/// A value of [`AddressListItem`](super::AddressListItem) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no variant matches is kept as `Raw`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AddressListItemNative {
    /// [`AbAddress`](super::AbAddress).
    AbAddress(Box<super::AbAddress>),
    /// [`AbpAddress`](super::AbpAddress).
    AbpAddress(Box<super::AbpAddress>),
    /// [`UspsAddress`](super::UspsAddress).
    UspsAddress(Box<super::UspsAddress>),
    /// [`EcadAddress`](super::EcadAddress).
    EcadAddress(Box<super::EcadAddress>),
    /// [`EcafAddress`](super::EcafAddress).
    EcafAddress(Box<super::EcafAddress>),
    /// [`HereAddress`](super::HereAddress).
    HereAddress(Box<super::HereAddress>),
    /// [`GnafAddress`](super::GnafAddress).
    GnafAddress(Box<super::GnafAddress>),
    /// [`KadasterAddress`](super::KadasterAddress).
    KadasterAddress(Box<super::KadasterAddress>),
    /// [`KartverketAddress`](super::KartverketAddress).
    KartverketAddress(Box<super::KartverketAddress>),
    /// [`SdfiAddress`](super::SdfiAddress).
    SdfiAddress(Box<super::SdfiAddress>),
    /// [`CannarAddress`](super::CannarAddress).
    CannarAddress(Box<super::CannarAddress>),
    /// [`FodbosaAddress`](super::FodbosaAddress).
    FodbosaAddress(Box<super::FodbosaAddress>),
    /// [`MoisAddress`](super::MoisAddress).
    MoisAddress(Box<super::MoisAddress>),
    /// [`UpujpAddress`](super::UpujpAddress).
    UpujpAddress(Box<super::UpujpAddress>),
    /// [`BevAddress`](super::BevAddress).
    BevAddress(Box<super::BevAddress>),
    /// [`BanAddress`](super::BanAddress).
    BanAddress(Box<super::BanAddress>),
    /// [`SwtAddress`](super::SwtAddress).
    SwtAddress(Box<super::SwtAddress>),
    /// A value no variant describes, kept as sent.
    Raw(serde_json::Value),
}

impl crate::runtime::Hydrate for AddressListItemNative {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("ab")][..])],
            &[
                "id",
                "country_iso",
                "dataset",
                "language",
                "line_1",
                "line_2",
                "line_3",
                "premise",
                "uprn",
                "udprn",
                "parent_uprn",
                "usrn",
                "toid",
                "classification_code",
                "eastings",
                "northings",
                "latitude",
                "longitude",
                "single_address_line",
                "street_name",
                "locality",
                "town_name",
                "delivery_point_suffix",
                "post_town",
                "gss_code",
                "rpc",
                "last_update_date",
                "island",
                "change_code",
                "building_name",
                "building_number",
                "sub_building",
                "postcode",
                "po_box",
                "organisation",
                "country",
                "county",
                "district",
                "ward",
                "traditional_county",
                "administrative_county",
                "postal_county",
            ],
        ) {
            return Ok(Self::AbAddress(Box::new(crate::runtime::Object::from_map(
                m,
            ))));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("abp")][..])],
            &[
                "uprn",
                "logical_status",
                "country",
                "latitude",
                "longitude",
                "x_coordinate",
                "y_coordinate",
                "local_custodian_code",
                "addressbase_postal",
                "postcode_locator",
                "multi_occ_count",
                "postcode",
                "id",
                "dataset",
                "country_iso",
                "suggestion_line",
            ],
        ) {
            return Ok(Self::AbpAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("usps")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "primary_number",
                "secondary_number",
                "plus_4_code",
                "line_1",
                "line_2",
                "last_line",
                "zip_code",
                "zip_plus_4_code",
                "update_key_number",
                "record_type_code",
                "carrier_route_id",
                "street_pre_directional_abbreviation",
                "street_name",
                "street_suffix_abbreviation",
                "street_post_directional_abbreviation",
                "building_or_firm_name",
                "address_secondary_abbreviation",
                "base_alternate_code",
                "lacs_status_indicator",
                "government_building_indicator",
                "state_abbreviation",
                "state",
                "municipality_city_state_key",
                "urbanization_city_state_key",
                "preferred_last_line_city_state_key",
                "county",
                "city",
                "city_abbreviation",
                "preferred_city",
                "city_state_name_facility_code",
                "zip_classification_code",
                "city_state_mailing_name_indicator",
                "carrier_route_rate_sortation",
                "finance_number",
                "congressional_district_number",
                "county_number",
            ],
        ) {
            return Ok(Self::UspsAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("ecad")][..])],
            &[
                "id",
                "dataset",
                "country_iso",
                "country_iso_2",
                "country",
                "language",
                "line_1",
                "line_2",
                "line_3",
                "line_4",
                "line_5",
                "line_6",
                "line_7",
                "line_8",
                "line_9",
                "department",
                "organisation",
                "sub_building_name",
                "building_name",
                "building_number",
                "building_group",
                "primary_thoroughfare",
                "secondary_thoroughfare",
                "primary_locality",
                "secondary_locality",
                "tertiary_locality",
                "post_county",
                "eircode",
                "address_reference",
                "longitude",
                "latitude",
            ],
        ) {
            return Ok(Self::EcadAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("ecaf")][..])],
            &[
                "id",
                "dataset",
                "country_iso",
                "country_iso_2",
                "country",
                "language",
                "line_1",
                "line_2",
                "line_3",
                "line_4",
                "line_5",
                "line_6",
                "line_7",
                "line_8",
                "line_9",
                "department",
                "organisation",
                "sub_building_name",
                "building_name",
                "building_number",
                "building_group",
                "primary_thoroughfare",
                "secondary_thoroughfare",
                "primary_locality",
                "secondary_locality",
                "tertiary_locality",
                "post_county",
                "eircode",
                "address_reference",
                "longitude",
                "latitude",
            ],
        ) {
            return Ok(Self::EcafAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[(
                "dataset",
                &[
                    serde_json::Value::from("herewe"),
                    serde_json::Value::from("heret"),
                    serde_json::Value::from("heresa"),
                    serde_json::Value::from("hereo"),
                    serde_json::Value::from("herena"),
                    serde_json::Value::from("heremeas"),
                    serde_json::Value::from("heremea"),
                    serde_json::Value::from("herem"),
                    serde_json::Value::from("herei"),
                    serde_json::Value::from("herehk"),
                    serde_json::Value::from("hereee"),
                    serde_json::Value::from("hereap"),
                ][..],
            )],
            &[
                "id",
                "country_iso",
                "dataset",
                "language",
                "line_1",
                "line_2",
                "line_3",
                "line_4",
                "line_5",
                "address",
                "delivery_latitude",
                "delivery_longitude",
                "building_name",
                "latitude",
                "longitude",
                "street_name",
                "postal_code",
                "order1_name",
                "order2_name",
                "order8_name",
                "builtup_name",
                "poi_name",
                "building_unit_name",
                "level_name",
                "unit_name",
                "suppl_address_info",
                "building_grp_name",
            ],
        ) {
            return Ok(Self::HereAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("gnaf")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "line_1",
                "line_2",
                "language",
                "address",
                "latitude",
                "longitude",
                "address_detail_pid",
                "date_created",
                "date_last_modified",
                "date_retired",
                "building_name",
                "lot_number_prefix",
                "lot_number",
                "lot_number_suffix",
                "flat_type_code",
                "flat_number_prefix",
                "flat_number",
                "flat_number_suffix",
                "level_type_code",
                "level_number_prefix",
                "level_number",
                "level_number_suffix",
                "number_first_prefix",
                "number_first",
                "number_first_suffix",
                "number_last_prefix",
                "number_last",
                "number_last_suffix",
                "street_locality_pid",
                "alias_principal",
                "postcode",
                "private_street",
                "legal_parcel_id",
                "confidence",
                "level_geocoded_code",
                "primary_secondary",
                "alias_type_code",
                "geocode_type_code",
                "default_latitude",
                "default_longitude",
                "address_change_type_code",
                "mb_2016_match_code",
                "mb_2021_match_code",
                "address_type",
                "address_site_name",
                "geocode_site_name",
                "site_geocode_type_code",
                "reliability_code",
                "site_boundary_extent",
                "site_planimetric_accuracy",
                "elevation",
                "site_longitude",
                "site_latitude",
                "geocode_type_priority_order",
                "site_geocode_priority_order",
                "locality_name",
                "primary_postcode",
                "locality_class_code",
                "locality_gnaf_reliability_code",
                "locality_alias_name",
                "locality_alias_postcode",
                "locality_alias_type_code",
                "locality_planimetric_accuracy",
                "locality_latitude",
                "locality_longitude",
                "mb_2016_code",
                "mb_2021_code",
                "ps_join_type_code",
                "state_name",
                "state_abbreviation",
                "street_class_code",
                "street_name",
                "street_type_code",
                "street_suffix_code",
                "gnaf_street_confidence",
                "street_locality_gnaf_reliability_code",
                "street_locality_alias_street_name",
                "street_locality_alias_street_type_code",
                "street_locality_alias_street_suffix_code",
                "street_locality_alias_type_code",
                "street_locality_boundary_extent",
                "street_locality_planimetric_accuracy",
                "street_locality_latitude",
                "street_locality_longitude",
                "street_type_name",
                "street_locality_alias_street_type_name",
            ],
        ) {
            return Ok(Self::GnafAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("kadaster")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "line_1",
                "language",
                "address",
                "identificatie",
                "latitude",
                "longitude",
                "gebruiksdoel",
                "oppervlakte",
                "status",
                "geconstateerd",
                "documentdatum",
                "documentnummer",
                "voorkomenidentificatie",
                "begin_geldigheid",
                "eind_geldigheid",
                "tijdstip_registratie",
                "eind_registratie",
                "tijdstip_registratie_lv",
                "tijdstip_eind_registratie_lv",
                "nummeraanduidingen_identificatie",
                "nummeraanduidingen_huisnummer",
                "nummeraanduidingen_huisnummertoevoeging",
                "nummeraanduidingen_huisletter",
                "nummeraanduidingen_postcode",
                "nummeraanduidingen_type_adresseerbaar_object",
                "nummeraanduidingen_status",
                "nummeraanduidingen_geconstateerd",
                "nummeraanduidingen_documentdatum",
                "nummeraanduidingen_documentnummer",
                "nummeraanduidingen_voorkomenidentificatie",
                "nummeraanduidingen_begin_geldigheid",
                "nummeraanduidingen_eind_geldigheid",
                "nummeraanduidingen_tijdstip_registratie",
                "nummeraanduidingen_eind_registratie",
                "nummeraanduidingen_tijdstip_registratie_lv",
                "nummeraanduidingen_tijdstip_eind_registratie_lv",
                "pand_identificatie",
                "pand_oorspronkelijk_bouwjaar",
                "pand_status",
                "pand_geconstateerd",
                "pand_documentdatum",
                "pand_documentnummer",
                "pand_voorkomenidentificatie",
                "pand_begin_geldigheid",
                "pand_eind_geldigheid",
                "pand_tijdstip_registratie",
                "pand_eind_registratie",
                "pand_tijdstip_registratie_lv",
                "pand_tijdstip_eind_registratie_lv",
                "openbare_ruimte_identificatie",
                "openbare_ruimte_naam",
                "openbare_ruimte_type",
                "openbare_ruimte_status",
                "openbare_ruimte_geconstateerd",
                "openbare_ruimte_documentdatum",
                "openbare_ruimte_documentnummer",
                "openbare_ruimte_voorkomenidentificatie",
                "openbare_ruimte_begin_geldigheid",
                "openbare_ruimte_eind_geldigheid",
                "openbare_ruimte_tijdstip_registratie",
                "openbare_ruimte_eind_registratie",
                "openbare_ruimte_tijdstip_registratie_lv",
                "openbare_ruimte_tijdstip_eind_registratie_lv",
                "openbare_ruimte_verkorte_naam",
                "woonplaats_identificatie",
                "woonplaats_naam",
                "woonplaats_status",
                "woonplaats_geconstateerd",
                "woonplaats_documentdatum",
                "woonplaats_documentnummer",
                "woonplaats_voorkomenidentificatie",
                "woonplaats_begin_geldigheid",
                "woonplaats_eind_geldigheid",
                "woonplaats_tijdstip_registratie",
                "woonplaats_eind_registratie",
                "woonplaats_tijdstip_registratie_lv",
                "woonplaats_tijdstip_eind_registratie_lv",
                "provincie",
            ],
        ) {
            return Ok(Self::KadasterAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("kartverket")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "line_1",
                "line_2",
                "language",
                "address",
                "latitude",
                "longitude",
                "lokal_id",
                "kommunenummer",
                "kommunenavn",
                "adressetype",
                "adressetilleggsnavn",
                "adressetilleggsnavn_kilde",
                "adressekode",
                "adressenavn",
                "nummer",
                "bokstav",
                "gardsnummer",
                "bruksnummer",
                "festenummer",
                "seksjonsnummer",
                "undernummer",
                "adresse_tekst",
                "adresse_tekst_uten_adressetilleggsnavn",
                "bruksenhet_id",
                "bruksenhetsnummer_tekst",
                "offisiell_adresse_tekst",
                "offisiell_adresse_tekst_uten_adressetilleggsnavn",
                "epsg_kode",
                "nord",
                "oest",
                "postnummer",
                "poststed",
                "grunnkretsnummer",
                "grunnkretsnavn",
                "soknenummer",
                "soknenavn",
                "organisasjonsnummer",
                "tettstednummer",
                "tettstednavn",
                "valgkretsnummer",
                "valgkretsnavn",
                "oppdateringsdato",
                "datauttaksdato",
                "adresse_id",
                "uuid_adresse",
                "uuid_bruksenhet",
                "atkomst_id",
                "uuid_atkomst",
                "atkomst_nord",
                "atkomst_oest",
                "sommeratkomst_id",
                "uuid_sommeratkomst",
                "sommeratkomst_nord",
                "sommeratkomst_oest",
                "vinteratkomst_id",
                "uuid_vinteratkomst",
                "vinteratkomst_nord",
                "vinteratkomst_oest",
                "fylke",
                "landsdel",
            ],
        ) {
            return Ok(Self::KartverketAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("sdfi")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "address",
                "line_1",
                "line_2",
                "language",
                "latitude",
                "longitude",
                "adresse_id",
                "kvhx",
                "kvh",
                "adgangsadresse",
                "status",
                "darstatus",
                "oprettet",
                "ændret",
                "ikrafttrædelse",
                "nedlagt",
                "vejkode",
                "vejnavn",
                "adresseringsvejnavn",
                "husnr",
                "etage",
                "dør",
                "supplerendebynavn_dagi_id",
                "supplerendebynavn",
                "postnr",
                "postnrnavn",
                "stormodtagerpostnr",
                "stormodtagerpostnrnavn",
                "betegnelse",
                "adressepunktændringsdato",
                "etrs89koordinat_øst",
                "etrs89koordinat_nord",
                "wgs84koordinat_bredde",
                "wgs84koordinat_længde",
                "højde",
                "nøjagtighed",
                "kilde",
                "tekniskstandard",
                "tekstretning",
                "ddkn_m100",
                "ddkn_km1",
                "ddkn_km10",
                "kommunekode",
                "kommunenavn",
                "landsdelsnuts3",
                "landsdelsnavn",
                "regionskode",
                "regionsnavn",
                "afstemningsområdenummer",
                "afstemningsområdenavn",
                "menighedsrådsafstemningsområdenummer",
                "menighedsrådsafstemningsområdenavn",
                "opstillingskredskode",
                "opstillingskredsnavn",
                "storkredsnummer",
                "storkredsnavn",
                "valglandsdelsbogstav",
                "valglandsdelsnavn",
                "sognekode",
                "sognenavn",
                "politikredskode",
                "politikredsnavn",
                "retskredskode",
                "retskredsnavn",
                "jordstykke_ejerlavkode",
                "jordstykke_ejerlavnavn",
                "jordstykke_matrikelnr",
                "jordstykke_esrejendomsnr",
                "ejerlavkode",
                "ejerlavnavn",
                "matrikelnr",
                "esrejendomsnr",
                "zone",
                "brofast",
                "adgangsadresseid",
                "adgangspunktid",
                "navngivenvej_id",
                "adgangsadresse_status",
                "adgangsadresse_darstatus",
                "adgangsadresse_oprettet",
                "adgangsadresse_ændret",
                "adgangsadresse_ikrafttrædelse",
                "adgangsadresse_nedlagt",
                "vejpunkt_id",
                "vejpunkt_ændret",
                "vejpunkt_kilde",
                "vejpunkt_nøjagtighed",
                "vejpunkt_tekniskstandard",
                "vejpunkt_x",
                "vejpunkt_y",
            ],
        ) {
            return Ok(Self::SdfiAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("cannar")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "address",
                "line_1",
                "line_2",
                "latitude",
                "longitude",
                "loc_guid",
                "addr_guid",
                "apt_no_label",
                "civic_no",
                "civic_no_suffix",
                "official_street_name",
                "official_street_type",
                "official_street_dir",
                "prov_code",
                "csd_eng_name",
                "csd_fre_name",
                "csd_type_eng_code",
                "csd_type_fre_code",
                "mail_street_name",
                "mail_street_type",
                "mail_street_dir",
                "mail_mun_name",
                "mail_prov_abvn",
                "mail_postal_code",
                "bg_dls_lsd",
                "bg_dls_qtr",
                "bg_dls_sctn",
                "bg_dls_twnshp",
                "bg_dls_rng",
                "bg_dls_mrd",
                "bg_x",
                "bg_y",
                "bu_n_civic_add",
                "bu_use",
                "csd_code",
                "fed_code",
                "fed_eng_name",
                "fed_fre_name",
                "er_code",
                "er_eng_name",
                "er_fre_name",
                "reppoint_latitude",
                "reppoint_longitude",
            ],
        ) {
            return Ok(Self::CannarAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("fodbosa")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "address",
                "line_1",
                "latitude",
                "longitude",
                "epsg_31370_x",
                "epsg_31370_y",
                "epsg_4326_lat",
                "epsg_4326_lon",
                "address_id",
                "box_number",
                "house_number",
                "municipality_id",
                "municipality_name_de",
                "municipality_name_fr",
                "municipality_name_nl",
                "postcode",
                "postname_fr",
                "postname_nl",
                "street_id",
                "streetname_de",
                "streetname_fr",
                "streetname_nl",
                "region_code",
                "status",
            ],
        ) {
            return Ok(Self::FodbosaAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("mois")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "address",
                "line_1",
                "line_2",
                "city",
                "province",
                "법정읍면동명",
                "법정동코드",
                "법정리명",
                "비고1",
                "비고2",
                "변동전도로명주소",
                "변경이력정보",
                "변경이력사유",
                "변경전_도로명주소",
                "변경사유",
                "변경사유코드",
                "층일련번호",
                "층명칭",
                "대표지번여부",
                "대표여부",
                "다량배달처명",
                "동일련번호",
                "동명칭",
                "도로명",
                "도로명_로마자",
                "도로명번호",
                "도로명코드",
                "도로명코드_고시일자",
                "도로명코드_말소일자",
                "읍면동구분",
                "읍면동일련번호",
                "읍면동코드",
                "읍면동명",
                "읍면동명_로마자",
                "건축물대장_건물명",
                "건물본번",
                "건물부번",
                "건물관리번호",
                "기초구역번호",
                "공동주택여부",
                "고시일자",
                "관리번호",
                "행정동코드",
                "행정동명",
                "호일련번호",
                "호명칭",
                "호접미사일련번호",
                "호접미사명칭",
                "이동사유코드",
                "일련번호",
                "지번일련번호",
                "지번본번_번지",
                "지번부번_호",
                "지하구분",
                "지하여부",
                "산여부",
                "상위도로명",
                "상위도로명번호",
                "상세건물명",
                "상세주소_부여여부",
                "상세주소여부",
                "사용여부",
                "시도명",
                "시도명_로마자",
                "시군구_건물명",
                "시군구코드",
                "시군구명",
                "시군구명_로마자",
                "시군구용_건물명",
                "우편일련번호",
                "우편번호",
                "우편번호_일련번호",
                "영문_법정리명",
                "영문읍면동명",
                "영문_법정읍면동명",
                "영문도로명",
                "영문시도명",
                "영문시군구명",
            ],
        ) {
            return Ok(Self::MoisAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("upujp")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "script",
                "address",
                "line_1",
                "building_name",
                "neighbourhood",
                "district",
                "city",
                "prefecture",
                "postcode",
                "latitude",
                "longitude",
                "org_id",
                "org_type_ind",
                "org_sub_type_ind",
                "org_loc_id",
                "org_dis_id",
                "org_nei_id",
                "org_org_id",
                "org_name",
                "org_name_trans",
                "org_loc_sfx",
                "org_loc_sfx_trans",
                "org_adr",
                "org_adr_trans",
                "org_po_ind",
                "org_po_start",
                "org_po_end",
                "org_dsc",
                "org_dsc_trans",
                "org_pcode",
                "org_pcode_fin",
                "org_script",
                "org_language",
                "str_id",
                "str_key",
                "str_loc_id",
                "str_dis_id",
                "str_nei_id",
                "str_org_id",
                "str_pfx",
                "str_pfx_trans",
                "str_qlf_pre",
                "str_qlf_pre_trans",
                "str_qlf_suc",
                "str_qlf_suc_trans",
                "str_name",
                "str_name_trans",
                "str_loc_sfx",
                "str_loc_sfx_trans",
                "str_type",
                "str_type_trans",
                "str_type_abv",
                "str_type_abv_trans",
                "str_adr_num_key",
                "str_from_num",
                "str_from_unit",
                "str_from_alph",
                "str_to_num",
                "str_to_unit",
                "str_to_alph",
                "str_evenodd",
                "str_dsc",
                "str_dsc_trans",
                "str_blg_id",
                "str_blg_name",
                "str_blg_name_trans",
                "str_blg_type",
                "str_blg_type_trans",
                "str_blg_dsc",
                "str_blg_dsc_trans",
                "str_ref_str_id",
                "str_pcode",
                "str_script",
                "str_language",
                "sub_dis_id",
                "sub_dis_key",
                "sub_loc_id",
                "sub_loc_sfx",
                "sub_loc_sfx_trans",
                "sub_dis_name",
                "sub_dis_name_trans",
                "sub_dis_sfx",
                "sub_dis_sfx_trans",
                "sub_dis_dsc",
                "sub_dis_dsc_trans",
                "sub_dis_pcode",
                "sub_dis_pcode_fin",
                "sub_nei_id",
                "sub_nei_key",
                "sub_nei_name",
                "sub_nei_name_trans",
                "sub_nei_sfx",
                "sub_nei_sfx_trans",
                "sub_nei_zone_from",
                "sub_nei_zone_to",
                "sub_nei_dsc",
                "sub_nei_dsc_trans",
                "sub_nei_pcode",
                "sub_script",
                "sub_language",
                "loc_id",
                "loc_key",
                "loc_adm1_id",
                "loc_adm1_key",
                "loc_adm1_name",
                "loc_adm1_name_trans",
                "loc_adm1_sfx",
                "loc_adm1_sfx_trans",
                "loc_adm1_abv",
                "loc_adm1_abv_trans",
                "loc_adm2_id",
                "loc_adm2_key",
                "loc_adm2_name",
                "loc_adm2_name_trans",
                "loc_adm2_sfx",
                "loc_adm2_sfx_trans",
                "loc_adm2_abv",
                "loc_adm2_abv_trans",
                "loc_adm3_id",
                "loc_adm3_key",
                "loc_adm3_name",
                "loc_adm3_name_trans",
                "loc_adm3_sfx",
                "loc_adm3_sfx_trans",
                "loc_adm3_abv",
                "loc_adm3_abv_trans",
                "loc_name",
                "loc_name_trans",
                "loc_sfx",
                "loc_sfx_trans",
                "loc_pcode",
                "loc_pcode_fin",
                "loc_dsc",
                "loc_dsc_trans",
                "loc_script",
                "loc_language",
            ],
        ) {
            return Ok(Self::UpujpAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("bev")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "address",
                "line_1",
                "line_2",
                "latitude",
                "longitude",
                "adrcd",
                "kgnr",
                "gkz",
                "okz",
                "plz",
                "skz",
                "zaehlsprengel",
                "hausnrtext",
                "hausnrzahl1",
                "hausnrbuchstabe1",
                "hausnrverbindung1",
                "hausnrzahl2",
                "hausnrbuchstabe2",
                "hausnrbereich",
                "hnr_adr_zusammen",
                "gnradresse",
                "hofname",
                "rw",
                "hw",
                "epsg",
                "quelladresse",
                "bestimmungsart",
                "subcd",
                "objektnummer",
                "objfunktkennziffer",
                "hauptadresse",
                "hausnrverbindung2",
                "hausnrzahl3",
                "hausnrbuchstabe3",
                "hausnrverbindung3",
                "hausnrzahl4",
                "hausnrbuchstabe4",
                "hausnrgebaeudebez",
                "hnr_geb_zusammen",
                "eigenschaft",
                "gemeindename",
                "ortsname",
                "strassenname",
                "strassennamenzusatz",
                "szusadrbest",
                "zustellort",
                "zustellort_id",
                "zaehlsprengelname",
            ],
        ) {
            return Ok(Self::BevAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("ban")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "address",
                "line_1",
                "line_2",
                "latitude",
                "longitude",
                "id_fantoir",
                "numero",
                "rep",
                "nom_voie",
                "code_postal",
                "code_insee",
                "nom_commune",
                "code_insee_ancienne_commune",
                "nom_ancienne_commune",
                "x",
                "y",
                "lon",
                "lat",
                "type_position",
                "alias",
                "nom_ld",
                "libelle_acheminement",
                "nom_afnor",
                "source_position",
                "source_nom_voie",
                "certification_commune",
                "cad_parcelles",
            ],
        ) {
            return Ok(Self::BanAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("swt")][..])],
            &[
                "id",
                "dataset",
                "country",
                "country_iso",
                "country_iso_2",
                "language",
                "canton",
                "address",
                "line_1",
                "line_2",
                "latitude",
                "longitude",
                "adr_egaid",
                "str_esid",
                "bdg_egid",
                "adr_edid",
                "stn_label",
                "adr_number",
                "bdg_category",
                "bdg_name",
                "zip_label",
                "com_fosnr",
                "com_name",
                "com_canton",
                "adr_status",
                "adr_official",
                "adr_modified",
                "adr_easting",
                "adr_northing",
                "str_type",
                "str_status",
                "str_official",
                "str_modified",
                "str_easting",
                "str_northing",
                "ortschaftsname",
                "plz4",
                "zusatzziffer",
                "zip_id",
                "gemeindename",
                "bfs_nr",
                "kantonskürzel",
                "sprache",
                "validity",
            ],
        ) {
            return Ok(Self::SwtAddress(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::Raw(serde_json::Value::Object(m)))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::AbAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::AbpAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::UspsAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::EcadAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::EcafAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::HereAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::GnafAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::KadasterAddress(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::KartverketAddress(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::SdfiAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::CannarAddress(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::FodbosaAddress(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::MoisAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::UpujpAddress(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::BevAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::BanAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::SwtAddress(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::Raw(v) => v.clone(),
        }
    }
}

crate::runtime::hydrate_serde!(AddressListItemNative);
