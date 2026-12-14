// Generated from the OpenAPI spec. Do not edit.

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
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Address {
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
    /// The raw dataset record backing an address, exactly as the dataset supplies it. One schema per dataset; `dataset` on the record says which.
    pub native: Option<super::NativeRecord>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Address {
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

crate::runtime::object_serde!(Address);
