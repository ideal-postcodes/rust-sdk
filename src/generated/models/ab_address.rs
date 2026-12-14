// Generated from the OpenAPI spec. Do not edit.

/// An address from Ordnance Survey's AddressBase Core, a flat cut of the approved addresses in Great Britain. Each record is one UPRN drawn from the local authority gazetteers: the National Land and Property Gazetteer for England and Wales, the One Scotland Address Gazetteer for Scotland. It carries the Royal Mail delivery point where one has been matched, property-level coordinates, a classification (`classification_code`), the key identifiers (`uprn`, `parent_uprn`, `udprn`, `usrn`, `toid`), the contributing authority (`gss_code`), coordinate quality (`rpc`) and the change the latest supply applied (`change_code`). Ordnance Survey publishes around 35 million records and refreshes them weekly.
///
/// How it differs from the neighbouring datasets:
///
/// - **AddressBase Premium** (`abp`) is the full gazetteer: around 40 million UPRNs including historic and provisional records, the local authority address breakdown (`pao_*`, `sao_*`), lifecycle (`logical_status`, `blpu_state`), Welsh alternatives, the street record and cross references to the Valuation Office Agency and ONS, refreshed every six weeks. AddressBase Core carries none of these. Use it when one approved address per UPRN, with coordinates and a classification, is enough.
/// - **Royal Mail PAF** (`paf`) lists delivery points only, keyed by UDPRN. AddressBase Core keys on UPRN and also holds non-postal objects (substations, car parks, land parcels, parent shells) with no delivery point. On those records `udprn` is `0` and `delivery_point_suffix` is empty. Where a record matches PAF, `ab` renders the same `line_1` to `line_3` as `paf` for that UDPRN, bar a handful of records with a trailing range in the building name, which AddressBase Core keeps whole.
/// - The Ordnance Survey end of life notice for autumn 2027 covers AddressBase and AddressBase Plus, not AddressBase Core.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AbAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// Indicates the provenance of an address
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// First Address Line. Often contains premise and thoroughfare information. In the case of a commercial premise, the first line is always the full name of the registered organisation. Never empty.
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second Address Line. Often contains thoroughfare and locality information. May be empty
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Third address line. Takes the address elements left after `line_1` and `line_2` are filled; where the address needs more than three lines the remaining elements are joined into `line_3`, comma separated. May be empty.
    ///
    /// Always sent by the API.
    pub line_3: Option<String>,
    /// A pre-computed string which sensibly combines the building name, sub-building and building number fields into a single, simple premise string. Ideal if you want to pull premise information and thoroughfare information separately instead of using the address lines.
    ///
    /// Always sent by the API.
    pub premise: Option<String>,
    /// Unique Property Reference Number (UPRN) assigned by the LLPG Custodian or Ordnance Survey.
    ///
    /// Always sent by the API.
    pub uprn: Option<String>,
    /// Royal Mail's Unique Delivery Point Reference Number (UDPRN). `0` where the record has no matching PAF delivery point.
    ///
    /// Always sent by the API.
    pub udprn: Option<i64>,
    /// UPRN of the parent record where a parent-child relationship exists. Empty where the record has no parent.
    ///
    /// Always sent by the API.
    pub parent_uprn: Option<String>,
    /// Unique Street Reference Number assigned by the Street Name and Numbering Custodian or by Ordnance Survey, depending on the address record.
    ///
    /// Always sent by the API.
    pub usrn: Option<i64>,
    /// The Topographic Identifier taken from OS MasterMap Topography Layer. This TOID is assigned to the UPRN by performing a spatial intersection between the two identifiers. It consists of the letters 'osgb' followed by up to sixteen digits. May be empty.
    ///
    /// Always sent by the API.
    pub toid: Option<String>,
    /// A code that describes the classification of the address record to a maximum of a secondary level. The first letter is the primary class (e.g. `R` residential, `C` commercial, `L` land), the second the secondary class (e.g. `RD` dwelling).
    ///
    /// Always sent by the API.
    pub classification_code: Option<String>,
    /// A value in metres defining the x location in accordance with the British National Grid.
    ///
    /// Always sent by the API.
    pub eastings: Option<f64>,
    /// A value in metres defining the y location in accordance with the British National Grid.
    ///
    /// Always sent by the API.
    pub northings: Option<f64>,
    /// A value defining the Latitude location in accordance with the ETRS89 coordinate reference system.
    ///
    /// Always sent by the API.
    pub latitude: Option<f64>,
    /// A value defining the Longitude location in accordance with the ETRS89 coordinate reference system.
    ///
    /// Always sent by the API.
    pub longitude: Option<f64>,
    /// A single attribute containing text concatenation of the address elements separated by a comma.
    ///
    /// Always sent by the API.
    pub single_address_line: Option<String>,
    /// Street / Road name for the address record.
    ///
    /// Always sent by the API.
    pub street_name: Option<String>,
    /// A locality defines an area or geographical identifier within a town, village or hamlet. Locality represents the lower level geographical area. The locality field should be used in conjunction with the town name and street description fields to uniquely identify a geographic area where there may be more than one within an administrative area.
    ///
    /// Always sent by the API.
    pub locality: Option<String>,
    /// Geographical town name assigned by the Local Authority. Note this can differ from the post town assigned by Royal Mail.
    ///
    /// Always sent by the API.
    pub town_name: Option<String>,
    /// A two-character code uniquely identifying an individual delivery point within a postcode, assigned by Royal Mail. May be empty.
    ///
    /// Always sent by the API.
    pub delivery_point_suffix: Option<String>,
    /// The town or city in which the Royal Mail sorting office servicing this address record is located.
    ///
    /// AddressBase populates `POST_TOWN` only where it differs from `TOWN_NAME`, so this field falls back to the town name when the raw value is empty.
    ///
    /// Always sent by the API.
    pub post_town: Option<String>,
    /// The Office for National Statistics Governmental Statistical Service (GSS) code representing the contributing Local Authority.
    ///
    /// Always sent by the API.
    pub gss_code: Option<String>,
    /// Representative Point Code describes the accuracy of the coordinate that has been allocated to the UPRN as indicated by the Local Authority and enhanced using large scale OS data.
    ///
    /// Always sent by the API.
    pub rpc: Option<i64>,
    /// The latest date on which any of the attributes on this record were last changed.
    ///
    /// Always sent by the API.
    pub last_update_date: Option<String>,
    /// Third level of geographic area name to record island names where appropriate. May be empty.
    ///
    /// Always sent by the API.
    pub island: Option<String>,
    /// The type of change last applied to the record. `I` insert, `U` update, `D` delete.
    ///
    /// Always sent by the API.
    pub change_code: Option<super::ChangeCode>,
    /// The building name is a description applied to a single address or a group of addresses. May be empty.
    ///
    /// Always sent by the API.
    pub building_name: Option<String>,
    /// The building number is a number or range of numbers given to a single address or a group of addresses. May be empty.
    ///
    /// Always sent by the API.
    pub building_number: Option<String>,
    /// The sub-building name and/or number for the address record. May be empty.
    ///
    /// Always sent by the API.
    pub sub_building: Option<String>,
    /// A postcode assigned by Royal Mail for the address record.
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Text concatenation of 'PO BOX' and the Post Office Box (PO Box) number or 'BFPO' and the British Forces Post Office number. May be empty.
    ///
    /// Always sent by the API.
    pub po_box: Option<String>,
    /// The organisation name is the business name given, when appropriate, to an address record. May be empty.
    ///
    /// Always sent by the API.
    pub organisation: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// Since postal, administrative or traditional counties may not apply to some addresses, the county field is designed to return whatever county data is available. Normally, the postal county is returned. If this is not present, the county field will fall back to the administrative county. If the administrative county is also not present, the county field will fall back to the traditional county. May be empty in cases where no administrative, postal or traditional county is present.
    ///
    /// Always sent by the API.
    pub county: Option<String>,
    /// The current district/unitary authority to which the postcode has been assigned.
    ///
    /// Always sent by the API.
    pub district: Option<String>,
    /// The current administrative/electoral area to which the postcode has been assigned. May be empty for a small number of addresses.
    ///
    /// Always sent by the API.
    pub ward: Option<String>,
    /// Traditional counties are provided by the Association of British Counties. It is historical data, and can date from the 1800s. May be empty.
    ///
    /// Always sent by the API.
    pub traditional_county: Option<String>,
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
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AbAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            language: crate::runtime::take(&mut m, "language"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            line_3: crate::runtime::take(&mut m, "line_3"),
            premise: crate::runtime::take(&mut m, "premise"),
            uprn: crate::runtime::take(&mut m, "uprn"),
            udprn: crate::runtime::take(&mut m, "udprn"),
            parent_uprn: crate::runtime::take(&mut m, "parent_uprn"),
            usrn: crate::runtime::take(&mut m, "usrn"),
            toid: crate::runtime::take(&mut m, "toid"),
            classification_code: crate::runtime::take(&mut m, "classification_code"),
            eastings: crate::runtime::take(&mut m, "eastings"),
            northings: crate::runtime::take(&mut m, "northings"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            single_address_line: crate::runtime::take(&mut m, "single_address_line"),
            street_name: crate::runtime::take(&mut m, "street_name"),
            locality: crate::runtime::take(&mut m, "locality"),
            town_name: crate::runtime::take(&mut m, "town_name"),
            delivery_point_suffix: crate::runtime::take(&mut m, "delivery_point_suffix"),
            post_town: crate::runtime::take(&mut m, "post_town"),
            gss_code: crate::runtime::take(&mut m, "gss_code"),
            rpc: crate::runtime::take(&mut m, "rpc"),
            last_update_date: crate::runtime::take(&mut m, "last_update_date"),
            island: crate::runtime::take(&mut m, "island"),
            change_code: crate::runtime::take(&mut m, "change_code"),
            building_name: crate::runtime::take(&mut m, "building_name"),
            building_number: crate::runtime::take(&mut m, "building_number"),
            sub_building: crate::runtime::take(&mut m, "sub_building"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            po_box: crate::runtime::take(&mut m, "po_box"),
            organisation: crate::runtime::take(&mut m, "organisation"),
            country: crate::runtime::take(&mut m, "country"),
            county: crate::runtime::take(&mut m, "county"),
            district: crate::runtime::take(&mut m, "district"),
            ward: crate::runtime::take(&mut m, "ward"),
            traditional_county: crate::runtime::take(&mut m, "traditional_county"),
            administrative_county: crate::runtime::take(&mut m, "administrative_county"),
            postal_county: crate::runtime::take(&mut m, "postal_county"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "line_3", &self.line_3);
        crate::runtime::put(&mut m, "premise", &self.premise);
        crate::runtime::put(&mut m, "uprn", &self.uprn);
        crate::runtime::put(&mut m, "udprn", &self.udprn);
        crate::runtime::put(&mut m, "parent_uprn", &self.parent_uprn);
        crate::runtime::put(&mut m, "usrn", &self.usrn);
        crate::runtime::put(&mut m, "toid", &self.toid);
        crate::runtime::put(&mut m, "classification_code", &self.classification_code);
        crate::runtime::put(&mut m, "eastings", &self.eastings);
        crate::runtime::put(&mut m, "northings", &self.northings);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "single_address_line", &self.single_address_line);
        crate::runtime::put(&mut m, "street_name", &self.street_name);
        crate::runtime::put(&mut m, "locality", &self.locality);
        crate::runtime::put(&mut m, "town_name", &self.town_name);
        crate::runtime::put(&mut m, "delivery_point_suffix", &self.delivery_point_suffix);
        crate::runtime::put(&mut m, "post_town", &self.post_town);
        crate::runtime::put(&mut m, "gss_code", &self.gss_code);
        crate::runtime::put(&mut m, "rpc", &self.rpc);
        crate::runtime::put(&mut m, "last_update_date", &self.last_update_date);
        crate::runtime::put(&mut m, "island", &self.island);
        crate::runtime::put(&mut m, "change_code", &self.change_code);
        crate::runtime::put(&mut m, "building_name", &self.building_name);
        crate::runtime::put(&mut m, "building_number", &self.building_number);
        crate::runtime::put(&mut m, "sub_building", &self.sub_building);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "po_box", &self.po_box);
        crate::runtime::put(&mut m, "organisation", &self.organisation);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "county", &self.county);
        crate::runtime::put(&mut m, "district", &self.district);
        crate::runtime::put(&mut m, "ward", &self.ward);
        crate::runtime::put(&mut m, "traditional_county", &self.traditional_county);
        crate::runtime::put(&mut m, "administrative_county", &self.administrative_county);
        crate::runtime::put(&mut m, "postal_county", &self.postal_county);
        m
    }
}

crate::runtime::object_serde!(AbAddress);
