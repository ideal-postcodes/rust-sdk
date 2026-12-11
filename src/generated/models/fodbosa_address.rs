// Generated from the OpenAPI spec. Do not edit.

/// A Belgian address from BeSt Address, the open address register published by FOD BOSA (Federal Public Service Policy and Support), covering Flanders, Wallonia and the Brussels Capital Region. Each address carries its street, house number and, where one exists, box number, the municipality (`municipality_id` is the NIS code), `postcode`, `region_code` and coordinates in both WGS84 (`epsg_4326_*`, mirrored as numeric `latitude` and `longitude`) and Belgian Lambert 72 (`epsg_31370_*`, in metres). Street, municipality and post town names come in Dutch, French and German. FOD BOSA publishes around 6.6 million current addresses and refreshes them weekly.
///
/// Conventions:
///
/// - One record per address point per language. The API emits an address once for each language in which it has a street name, or, for the few rows with no street name in any language, each language in which it has a municipality name. A bilingual Brussels address therefore exists as both a Dutch and a French record, sharing `address_id` but differing in `id`, `language` and `line_1`. `id` is `fodbosa_` followed by `address_id`, `street_id`, `municipality_id` and the language code, pipe separated (`fodbosa_1000000|3048|21007|fr`). The resolve endpoints read the trailing language code to find the record.
/// - Every property is always present. A value the register does not hold is an empty string `""`, never null. `latitude` and `longitude` are empty strings when the WGS84 pair does not parse.
/// - `line_1` is the street name and `house_number` joined by a space, with the box number appended after ` - ` and prefixed `bus` in Dutch and German or `boîte` in French: `rue Rodenbach 5 - boîte bt08`. Absent parts are dropped with their separator. There are no further address lines.
/// - `streetname_*` and `municipality_name_*` keep FOD BOSA's casing. `postname_*` is title cased because the register supplies it in upper case (`GENT` becomes `Gent`). The street name inside `line_1` is normalised further: double quotes and a trailing parenthetical are removed, and in French the leading street type is lower cased, so a `streetname_fr` of `Rue Rodenbach` appears in `line_1` as `rue Rodenbach`.
/// - Only `current` addresses are indexed. The register's `proposed`, `retired` and `rejected` records, around 7% of the file, are not served.
/// - FOD BOSA re-surveys address points between vintages, so a coordinate can move by a metre or so between weekly refreshes.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct FodbosaAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Dataset the address originates from.
    ///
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
    /// Sent values: `"de"`, `"fr"`, `"nl"`.
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// House number, duplicated from `house_number` for consistency with other datasets. It does not identify the address on its own: boxes on the same number differ only by `box_number`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line. Street name, house number and, where present, box number, rendered in the address language.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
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
    /// X coordinate of the address in the BD72 / Belgian Lambert 72 (EPSG:31370) coordinate system.
    ///
    ///
    /// Always sent by the API.
    pub epsg_31370_x: Option<String>,
    /// Y coordinate of the address in the BD72 / Belgian Lambert 72 (EPSG:31370) coordinate system.
    ///
    ///
    /// Always sent by the API.
    pub epsg_31370_y: Option<String>,
    /// Latitude of the address in the WGS84 (EPSG:4326) coordinate system. String form of `latitude`.
    ///
    ///
    /// Always sent by the API.
    pub epsg_4326_lat: Option<String>,
    /// Longitude of the address in the WGS84 (EPSG:4326) coordinate system. String form of `longitude`.
    ///
    ///
    /// Always sent by the API.
    pub epsg_4326_lon: Option<String>,
    /// Address local identifier assigned by the data supplier.
    ///
    /// Not unique on its own - the three regional files each number from scratch, so the same identifier can appear once per region. Use `id`, or `(address_id, street_id, municipality_id)`, to identify an address.
    ///
    ///
    /// Always sent by the API.
    pub address_id: Option<String>,
    /// Box or apartment number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub box_number: Option<String>,
    /// House number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub house_number: Option<String>,
    /// Municipality local identifier (NIS code) assigned by the data supplier.
    ///
    ///
    /// Always sent by the API.
    pub municipality_id: Option<String>,
    /// Municipality name in German.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub municipality_name_de: Option<String>,
    /// Municipality name in French.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub municipality_name_fr: Option<String>,
    /// Municipality name in Dutch.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub municipality_name_nl: Option<String>,
    /// Postal code. 4 digits, first digit non-zero.
    ///
    ///
    /// Always sent by the API.
    pub postcode: Option<String>,
    /// Post town name in French.
    ///
    /// Can be empty string `""` if not present. Brussels Capital Region addresses carry no post names - use `municipality_name_fr` instead.
    ///
    ///
    /// Always sent by the API.
    pub postname_fr: Option<String>,
    /// Post town name in Dutch.
    ///
    /// Can be empty string `""` if not present. Brussels Capital Region addresses carry no post names - use `municipality_name_nl` instead.
    ///
    ///
    /// Always sent by the API.
    pub postname_nl: Option<String>,
    /// Street local identifier assigned by the data supplier.
    ///
    ///
    /// Always sent by the API.
    pub street_id: Option<String>,
    /// Street name in German.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub streetname_de: Option<String>,
    /// Street name in French.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub streetname_fr: Option<String>,
    /// Street name in Dutch.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub streetname_nl: Option<String>,
    /// ISO 3166-2 code of the region in which the address is located. One of `BE-BRU` (Brussels Capital Region), `BE-VLG` (Flanders) or `BE-WAL` (Wallonia).
    ///
    ///
    /// Always sent by the API.
    pub region_code: Option<String>,
    /// Address lifecycle status assigned by the data supplier. Only `current` addresses are indexed and served, so this is always `current`. The supplier's remaining codes (`proposed`, `reserved`, `retired`, `rejected`) are filtered out.
    ///
    ///
    /// Always sent by the API.
    pub status: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for FodbosaAddress {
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
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            epsg_31370_x: crate::runtime::take(&mut m, "epsg_31370_x"),
            epsg_31370_y: crate::runtime::take(&mut m, "epsg_31370_y"),
            epsg_4326_lat: crate::runtime::take(&mut m, "epsg_4326_lat"),
            epsg_4326_lon: crate::runtime::take(&mut m, "epsg_4326_lon"),
            address_id: crate::runtime::take(&mut m, "address_id"),
            box_number: crate::runtime::take(&mut m, "box_number"),
            house_number: crate::runtime::take(&mut m, "house_number"),
            municipality_id: crate::runtime::take(&mut m, "municipality_id"),
            municipality_name_de: crate::runtime::take(&mut m, "municipality_name_de"),
            municipality_name_fr: crate::runtime::take(&mut m, "municipality_name_fr"),
            municipality_name_nl: crate::runtime::take(&mut m, "municipality_name_nl"),
            postcode: crate::runtime::take(&mut m, "postcode"),
            postname_fr: crate::runtime::take(&mut m, "postname_fr"),
            postname_nl: crate::runtime::take(&mut m, "postname_nl"),
            street_id: crate::runtime::take(&mut m, "street_id"),
            streetname_de: crate::runtime::take(&mut m, "streetname_de"),
            streetname_fr: crate::runtime::take(&mut m, "streetname_fr"),
            streetname_nl: crate::runtime::take(&mut m, "streetname_nl"),
            region_code: crate::runtime::take(&mut m, "region_code"),
            status: crate::runtime::take(&mut m, "status"),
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
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "epsg_31370_x", &self.epsg_31370_x);
        crate::runtime::put(&mut m, "epsg_31370_y", &self.epsg_31370_y);
        crate::runtime::put(&mut m, "epsg_4326_lat", &self.epsg_4326_lat);
        crate::runtime::put(&mut m, "epsg_4326_lon", &self.epsg_4326_lon);
        crate::runtime::put(&mut m, "address_id", &self.address_id);
        crate::runtime::put(&mut m, "box_number", &self.box_number);
        crate::runtime::put(&mut m, "house_number", &self.house_number);
        crate::runtime::put(&mut m, "municipality_id", &self.municipality_id);
        crate::runtime::put(&mut m, "municipality_name_de", &self.municipality_name_de);
        crate::runtime::put(&mut m, "municipality_name_fr", &self.municipality_name_fr);
        crate::runtime::put(&mut m, "municipality_name_nl", &self.municipality_name_nl);
        crate::runtime::put(&mut m, "postcode", &self.postcode);
        crate::runtime::put(&mut m, "postname_fr", &self.postname_fr);
        crate::runtime::put(&mut m, "postname_nl", &self.postname_nl);
        crate::runtime::put(&mut m, "street_id", &self.street_id);
        crate::runtime::put(&mut m, "streetname_de", &self.streetname_de);
        crate::runtime::put(&mut m, "streetname_fr", &self.streetname_fr);
        crate::runtime::put(&mut m, "streetname_nl", &self.streetname_nl);
        crate::runtime::put(&mut m, "region_code", &self.region_code);
        crate::runtime::put(&mut m, "status", &self.status);
        m
    }
}

crate::runtime::object_serde!(FodbosaAddress);
