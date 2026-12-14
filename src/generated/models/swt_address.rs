// Generated from the OpenAPI spec. Do not edit.

/// An address in the Swisstopo dataset, which covers Switzerland and Liechtenstein.
///
/// Fields are grouped by the upstream Swisstopo product they come from: the building address directory (`gebaeudeadressverzeichnis`), the street directory (`strassenverzeichnis`) and the official directory of towns and cities (`amtovz`).
///
/// Records marked as multilingual upstream are split into one address per street name, so `language` identifies the language of the street name.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SwtAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Sent values: `"Switzerland"`, `"Liechtenstein"`.
    ///
    /// Always sent by the API.
    pub country: Option<super::Country>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"CHE"`, `"LIE"`.
    ///
    /// Always sent by the API.
    pub country_iso: Option<super::CountryIso>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"CH"`, `"LI"`.
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<super::CountryIso2>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Sent values: `"de"`, `"fr"`, `"it"`, `"rm"`.
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
    /// Canton name, in the language of the address (e.g. `"Basel-Stadt"`, `"Grigioni"`, `"Grischun"`). For Liechtenstein addresses this is the district.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub canton: Option<String>,
    /// House number. Same value as `adr_number`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line. The building name where present, otherwise the street name and house number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. The street name and house number where `line_1` holds a building name.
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
    /// Federal building address identifier (Eidgenössischer Gebäudeadressidentifikator).
    ///
    ///
    /// Always sent by the API.
    pub adr_egaid: Option<i64>,
    /// Federal street identifier (Eidgenössischer Strassenidentifikator). Joins the address to the street directory.
    ///
    ///
    /// Always sent by the API.
    pub str_esid: Option<i64>,
    /// Federal building identifier (Eidgenössischer Gebäudeidentifikator).
    ///
    ///
    /// Always sent by the API.
    pub bdg_egid: Option<i64>,
    /// Entrance identifier within the building.
    ///
    ///
    /// Always sent by the API.
    pub adr_edid: Option<i64>,
    /// Street name label. For French and Italian addresses the leading street type is lowercased (e.g. `"rue de la Gare"`).
    ///
    ///
    /// Always sent by the API.
    pub stn_label: Option<String>,
    /// House/address number (e.g. `"12"`, `"12A"`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adr_number: Option<String>,
    /// Building category from the Federal Building and Dwelling Register (GWR), e.g. `"residential"`, `"non_residential"`.
    ///
    ///
    /// Always sent by the API.
    pub bdg_category: Option<String>,
    /// Building name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bdg_name: Option<String>,
    /// Postal code and locality label (e.g. `"8001 Zürich"`).
    ///
    ///
    /// Always sent by the API.
    pub zip_label: Option<String>,
    /// Federal municipality number assigned by the Federal Statistical Office (FSO/BFS).
    ///
    ///
    /// Always sent by the API.
    pub com_fosnr: Option<i64>,
    /// Municipality name.
    ///
    ///
    /// Always sent by the API.
    pub com_name: Option<String>,
    /// Canton abbreviation (e.g. `"ZH"`, `"BE"`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub com_canton: Option<String>,
    /// Address status from the GWR, e.g. `"real"`, `"projected"`.
    ///
    ///
    /// Always sent by the API.
    pub adr_status: Option<String>,
    /// Whether the address is an official address.
    ///
    ///
    /// Always sent by the API.
    pub adr_official: Option<bool>,
    /// Date the address record was last modified, formatted `DD.MM.YYYY`.
    ///
    ///
    /// Always sent by the API.
    pub adr_modified: Option<String>,
    /// Easting coordinate of the address in the Swiss coordinate system CH1903+/LV95 (EPSG:2056), in metres.
    ///
    ///
    /// Always sent by the API.
    pub adr_easting: Option<String>,
    /// Northing coordinate of the address in the Swiss coordinate system CH1903+/LV95 (EPSG:2056), in metres.
    ///
    ///
    /// Always sent by the API.
    pub adr_northing: Option<String>,
    /// Street type, e.g. `"Street"`, `"Area"`.
    ///
    ///
    /// Always sent by the API.
    pub str_type: Option<String>,
    /// Street status, e.g. `"real"`, `"projected"`.
    ///
    ///
    /// Always sent by the API.
    pub str_status: Option<String>,
    /// Whether the street name is official.
    ///
    ///
    /// Always sent by the API.
    pub str_official: Option<bool>,
    /// Date the street record was last modified, formatted `DD.MM.YYYY`.
    ///
    ///
    /// Always sent by the API.
    pub str_modified: Option<String>,
    /// Easting coordinate of the street centroid in the Swiss coordinate system CH1903+/LV95 (EPSG:2056), in metres.
    ///
    ///
    /// Always sent by the API.
    pub str_easting: Option<String>,
    /// Northing coordinate of the street centroid in the Swiss coordinate system CH1903+/LV95 (EPSG:2056), in metres.
    ///
    ///
    /// Always sent by the API.
    pub str_northing: Option<String>,
    /// Locality name from the Official Directory of Towns and Cities (Amtliches Ortschaftenverzeichnis).
    ///
    /// Can be empty string `""` if the address does not match a locality record.
    ///
    ///
    /// Always sent by the API.
    pub ortschaftsname: Option<String>,
    /// 4-digit Swiss postal code, zero padded.
    ///
    /// Can be empty string `""` if the address does not match a locality record.
    ///
    ///
    /// Always sent by the API.
    pub plz4: Option<String>,
    /// 2-digit supplementary code distinguishing localities that share a 4-digit postal code.
    ///
    /// `null` if the address does not match a locality record.
    pub zusatzziffer: Option<String>,
    /// Unique identifier for the postal code record.
    ///
    /// `null` if the address does not match a locality record.
    pub zip_id: Option<i64>,
    /// Municipality name (Gemeindename) from the locality directory.
    ///
    /// `null` if the address does not match a locality record.
    pub gemeindename: Option<String>,
    /// Federal municipality number assigned by the Federal Statistical Office (BFS-Nr).
    ///
    /// `null` if the address does not match a locality record.
    pub bfs_nr: Option<i64>,
    /// Canton abbreviation from the locality directory (e.g. `"ZH"`, `"GE"`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub kantonskürzel: Option<String>,
    /// Language of the address, mirroring `language`.
    pub sprache: Option<String>,
    /// Date the postal code record became valid, formatted `YYYY-MM-DD`.
    pub validity: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for SwtAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            language: crate::runtime::take(&mut m, "language"),
            canton: crate::runtime::take(&mut m, "canton"),
            address: crate::runtime::take(&mut m, "address"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            adr_egaid: crate::runtime::take(&mut m, "adr_egaid"),
            str_esid: crate::runtime::take(&mut m, "str_esid"),
            bdg_egid: crate::runtime::take(&mut m, "bdg_egid"),
            adr_edid: crate::runtime::take(&mut m, "adr_edid"),
            stn_label: crate::runtime::take(&mut m, "stn_label"),
            adr_number: crate::runtime::take(&mut m, "adr_number"),
            bdg_category: crate::runtime::take(&mut m, "bdg_category"),
            bdg_name: crate::runtime::take(&mut m, "bdg_name"),
            zip_label: crate::runtime::take(&mut m, "zip_label"),
            com_fosnr: crate::runtime::take(&mut m, "com_fosnr"),
            com_name: crate::runtime::take(&mut m, "com_name"),
            com_canton: crate::runtime::take(&mut m, "com_canton"),
            adr_status: crate::runtime::take(&mut m, "adr_status"),
            adr_official: crate::runtime::take(&mut m, "adr_official"),
            adr_modified: crate::runtime::take(&mut m, "adr_modified"),
            adr_easting: crate::runtime::take(&mut m, "adr_easting"),
            adr_northing: crate::runtime::take(&mut m, "adr_northing"),
            str_type: crate::runtime::take(&mut m, "str_type"),
            str_status: crate::runtime::take(&mut m, "str_status"),
            str_official: crate::runtime::take(&mut m, "str_official"),
            str_modified: crate::runtime::take(&mut m, "str_modified"),
            str_easting: crate::runtime::take(&mut m, "str_easting"),
            str_northing: crate::runtime::take(&mut m, "str_northing"),
            ortschaftsname: crate::runtime::take(&mut m, "ortschaftsname"),
            plz4: crate::runtime::take(&mut m, "plz4"),
            zusatzziffer: crate::runtime::take(&mut m, "zusatzziffer"),
            zip_id: crate::runtime::take(&mut m, "zip_id"),
            gemeindename: crate::runtime::take(&mut m, "gemeindename"),
            bfs_nr: crate::runtime::take(&mut m, "bfs_nr"),
            kantonskürzel: crate::runtime::take(&mut m, "kantonskürzel"),
            sprache: crate::runtime::take(&mut m, "sprache"),
            validity: crate::runtime::take(&mut m, "validity"),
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
        crate::runtime::put(&mut m, "canton", &self.canton);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "adr_egaid", &self.adr_egaid);
        crate::runtime::put(&mut m, "str_esid", &self.str_esid);
        crate::runtime::put(&mut m, "bdg_egid", &self.bdg_egid);
        crate::runtime::put(&mut m, "adr_edid", &self.adr_edid);
        crate::runtime::put(&mut m, "stn_label", &self.stn_label);
        crate::runtime::put(&mut m, "adr_number", &self.adr_number);
        crate::runtime::put(&mut m, "bdg_category", &self.bdg_category);
        crate::runtime::put(&mut m, "bdg_name", &self.bdg_name);
        crate::runtime::put(&mut m, "zip_label", &self.zip_label);
        crate::runtime::put(&mut m, "com_fosnr", &self.com_fosnr);
        crate::runtime::put(&mut m, "com_name", &self.com_name);
        crate::runtime::put(&mut m, "com_canton", &self.com_canton);
        crate::runtime::put(&mut m, "adr_status", &self.adr_status);
        crate::runtime::put(&mut m, "adr_official", &self.adr_official);
        crate::runtime::put(&mut m, "adr_modified", &self.adr_modified);
        crate::runtime::put(&mut m, "adr_easting", &self.adr_easting);
        crate::runtime::put(&mut m, "adr_northing", &self.adr_northing);
        crate::runtime::put(&mut m, "str_type", &self.str_type);
        crate::runtime::put(&mut m, "str_status", &self.str_status);
        crate::runtime::put(&mut m, "str_official", &self.str_official);
        crate::runtime::put(&mut m, "str_modified", &self.str_modified);
        crate::runtime::put(&mut m, "str_easting", &self.str_easting);
        crate::runtime::put(&mut m, "str_northing", &self.str_northing);
        crate::runtime::put(&mut m, "ortschaftsname", &self.ortschaftsname);
        crate::runtime::put(&mut m, "plz4", &self.plz4);
        crate::runtime::put(&mut m, "zusatzziffer", &self.zusatzziffer);
        crate::runtime::put(&mut m, "zip_id", &self.zip_id);
        crate::runtime::put(&mut m, "gemeindename", &self.gemeindename);
        crate::runtime::put(&mut m, "bfs_nr", &self.bfs_nr);
        crate::runtime::put(&mut m, "kantonskürzel", &self.kantonskürzel);
        crate::runtime::put(&mut m, "sprache", &self.sprache);
        crate::runtime::put(&mut m, "validity", &self.validity);
        m
    }
}

crate::runtime::object_serde!(SwtAddress);
