// Generated from the OpenAPI spec. Do not edit.

/// An address from the Adressregister, Austria's official address register published by the Bundesamt für Eich- und Vermessungswesen (BEV) under Open Government Data Austria.
///
/// One record per building at an address: the address (`adrcd`) is joined to its building (`subcd`, `objektnummer`), municipality, locality, street and census district lookups.
///
/// Field names follow the German source. House numbers are decomposed into up to four number/letter/connector parts (`hausnrzahl1`-`hausnrzahl4`) and supplied pre-combined (`hnr_adr_zusammen`, `hnr_geb_zusammen`, `address`). Values sourced from list columns (`kgnr`, `objfunktkennziffer`) are returned comma-separated.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct BevAddress {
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
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// Complete house number: `hnr_adr_zusammen` combined with `hnr_geb_zusammen`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// First address line. The building or farmstead name (`hofname`) where one is present, otherwise the street line (street name plus `address`).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. The street line (street name plus `address`) where `line_1` holds the building name.
    ///
    /// Empty string `""` where the address has no building name.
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
    /// Unique identifier of the address
    ///
    ///
    /// Always sent by the API.
    pub adrcd: Option<String>,
    /// Comma-separated cadastral numbers (Katastralgemeindenummer) of the land parcels associated with the address
    ///
    ///
    /// Always sent by the API.
    pub kgnr: Option<String>,
    /// Municipality unique identifier
    ///
    ///
    /// Always sent by the API.
    pub gkz: Option<String>,
    /// Locality unique identifier
    ///
    ///
    /// Always sent by the API.
    pub okz: Option<String>,
    /// Postal code
    ///
    ///
    /// Always sent by the API.
    pub plz: Option<String>,
    /// Street unique identifier
    ///
    ///
    /// Always sent by the API.
    pub skz: Option<String>,
    /// Census district unique identifier
    ///
    ///
    /// Always sent by the API.
    pub zaehlsprengel: Option<String>,
    /// Text before house number
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrtext: Option<String>,
    /// House number part 1
    ///
    ///
    /// Always sent by the API.
    pub hausnrzahl1: Option<i64>,
    /// House letter part 1
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrbuchstabe1: Option<String>,
    /// House number connector 1. `-` indicates `hausnrzahl1` to `hausnrzahl2` is a range.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrverbindung1: Option<String>,
    /// Always sent by the API.
    pub hausnrzahl2: Option<crate::StringOrNumber>,
    /// House letter part 2
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrbuchstabe2: Option<String>,
    /// House number range scheme (even, odd, all or not specified), as German source text
    ///
    ///
    /// Always sent by the API.
    pub hausnrbereich: Option<String>,
    /// Complete house number of the address (combination of house number parts and letters)
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hnr_adr_zusammen: Option<String>,
    /// Parcel number used as an address when no house number is present. `0` where unused.
    ///
    ///
    /// Always sent by the API.
    pub gnradresse: Option<i64>,
    /// Name of building or building complex (e.g. farmstead), title cased
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hofname: Option<String>,
    /// Easting / X coordinate in the coordinate reference system given by `epsg`
    ///
    ///
    /// Always sent by the API.
    pub rw: Option<String>,
    /// Northing / Y coordinate in the coordinate reference system given by `epsg`
    ///
    ///
    /// Always sent by the API.
    pub hw: Option<String>,
    /// Coordinate reference system identifier for `rw` and `hw`
    ///
    ///
    /// Always sent by the API.
    pub epsg: Option<i64>,
    /// Coordinate accuracy level (building level, parcel level, etc.)
    ///
    ///
    /// Always sent by the API.
    pub quelladresse: Option<String>,
    /// Coordinate determination method (DKM, surveying office, municipality, etc.)
    ///
    ///
    /// Always sent by the API.
    pub bestimmungsart: Option<String>,
    /// Subcode to distinguish multiple buildings at the same address
    ///
    ///
    /// Always sent by the API.
    pub subcd: Option<String>,
    /// Object number of the building
    ///
    ///
    /// Always sent by the API.
    pub objektnummer: Option<String>,
    /// Comma-separated building function codes for the building (e.g. `01` pharmacy, `04` fire department, `08` school, `99` no function assigned)
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub objfunktkennziffer: Option<String>,
    /// `1` where this is the primary address for the associated building, `0` otherwise
    ///
    ///
    /// Always sent by the API.
    pub hauptadresse: Option<i64>,
    /// House number connector 2
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrverbindung2: Option<String>,
    /// Always sent by the API.
    pub hausnrzahl3: Option<crate::StringOrNumber>,
    /// House letter part 3
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrbuchstabe3: Option<String>,
    /// House number connector 3
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrverbindung3: Option<String>,
    /// Always sent by the API.
    pub hausnrzahl4: Option<crate::StringOrNumber>,
    /// House letter part 4
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrbuchstabe4: Option<String>,
    /// Building description
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hausnrgebaeudebez: Option<String>,
    /// Complete building designation (combination of house number and building designation)
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub hnr_geb_zusammen: Option<String>,
    /// Code indicating the primary use or function of the building (e.g. `01` one apartment, `02` two or more apartments, `05` office building)
    ///
    ///
    /// Always sent by the API.
    pub eigenschaft: Option<String>,
    /// Name of the municipality
    ///
    ///
    /// Always sent by the API.
    pub gemeindename: Option<String>,
    /// Name of the locality
    ///
    ///
    /// Always sent by the API.
    pub ortsname: Option<String>,
    /// Name of the street
    ///
    ///
    /// Always sent by the API.
    pub strassenname: Option<String>,
    /// Street type (e.g. "Allee", "Strasse")
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub strassennamenzusatz: Option<String>,
    /// Indicates whether the street type is included in the street name
    ///
    ///
    /// Always sent by the API.
    pub szusadrbest: Option<i64>,
    /// Postal town name
    ///
    ///
    /// Always sent by the API.
    pub zustellort: Option<String>,
    /// Postal town identifier
    ///
    ///
    /// Always sent by the API.
    pub zustellort_id: Option<String>,
    /// Name of the census district
    ///
    ///
    /// Always sent by the API.
    pub zaehlsprengelname: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for BevAddress {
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
            adrcd: crate::runtime::take(&mut m, "adrcd"),
            kgnr: crate::runtime::take(&mut m, "kgnr"),
            gkz: crate::runtime::take(&mut m, "gkz"),
            okz: crate::runtime::take(&mut m, "okz"),
            plz: crate::runtime::take(&mut m, "plz"),
            skz: crate::runtime::take(&mut m, "skz"),
            zaehlsprengel: crate::runtime::take(&mut m, "zaehlsprengel"),
            hausnrtext: crate::runtime::take(&mut m, "hausnrtext"),
            hausnrzahl1: crate::runtime::take(&mut m, "hausnrzahl1"),
            hausnrbuchstabe1: crate::runtime::take(&mut m, "hausnrbuchstabe1"),
            hausnrverbindung1: crate::runtime::take(&mut m, "hausnrverbindung1"),
            hausnrzahl2: crate::runtime::take(&mut m, "hausnrzahl2"),
            hausnrbuchstabe2: crate::runtime::take(&mut m, "hausnrbuchstabe2"),
            hausnrbereich: crate::runtime::take(&mut m, "hausnrbereich"),
            hnr_adr_zusammen: crate::runtime::take(&mut m, "hnr_adr_zusammen"),
            gnradresse: crate::runtime::take(&mut m, "gnradresse"),
            hofname: crate::runtime::take(&mut m, "hofname"),
            rw: crate::runtime::take(&mut m, "rw"),
            hw: crate::runtime::take(&mut m, "hw"),
            epsg: crate::runtime::take(&mut m, "epsg"),
            quelladresse: crate::runtime::take(&mut m, "quelladresse"),
            bestimmungsart: crate::runtime::take(&mut m, "bestimmungsart"),
            subcd: crate::runtime::take(&mut m, "subcd"),
            objektnummer: crate::runtime::take(&mut m, "objektnummer"),
            objfunktkennziffer: crate::runtime::take(&mut m, "objfunktkennziffer"),
            hauptadresse: crate::runtime::take(&mut m, "hauptadresse"),
            hausnrverbindung2: crate::runtime::take(&mut m, "hausnrverbindung2"),
            hausnrzahl3: crate::runtime::take(&mut m, "hausnrzahl3"),
            hausnrbuchstabe3: crate::runtime::take(&mut m, "hausnrbuchstabe3"),
            hausnrverbindung3: crate::runtime::take(&mut m, "hausnrverbindung3"),
            hausnrzahl4: crate::runtime::take(&mut m, "hausnrzahl4"),
            hausnrbuchstabe4: crate::runtime::take(&mut m, "hausnrbuchstabe4"),
            hausnrgebaeudebez: crate::runtime::take(&mut m, "hausnrgebaeudebez"),
            hnr_geb_zusammen: crate::runtime::take(&mut m, "hnr_geb_zusammen"),
            eigenschaft: crate::runtime::take(&mut m, "eigenschaft"),
            gemeindename: crate::runtime::take(&mut m, "gemeindename"),
            ortsname: crate::runtime::take(&mut m, "ortsname"),
            strassenname: crate::runtime::take(&mut m, "strassenname"),
            strassennamenzusatz: crate::runtime::take(&mut m, "strassennamenzusatz"),
            szusadrbest: crate::runtime::take(&mut m, "szusadrbest"),
            zustellort: crate::runtime::take(&mut m, "zustellort"),
            zustellort_id: crate::runtime::take(&mut m, "zustellort_id"),
            zaehlsprengelname: crate::runtime::take(&mut m, "zaehlsprengelname"),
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
        crate::runtime::put(&mut m, "adrcd", &self.adrcd);
        crate::runtime::put(&mut m, "kgnr", &self.kgnr);
        crate::runtime::put(&mut m, "gkz", &self.gkz);
        crate::runtime::put(&mut m, "okz", &self.okz);
        crate::runtime::put(&mut m, "plz", &self.plz);
        crate::runtime::put(&mut m, "skz", &self.skz);
        crate::runtime::put(&mut m, "zaehlsprengel", &self.zaehlsprengel);
        crate::runtime::put(&mut m, "hausnrtext", &self.hausnrtext);
        crate::runtime::put(&mut m, "hausnrzahl1", &self.hausnrzahl1);
        crate::runtime::put(&mut m, "hausnrbuchstabe1", &self.hausnrbuchstabe1);
        crate::runtime::put(&mut m, "hausnrverbindung1", &self.hausnrverbindung1);
        crate::runtime::put(&mut m, "hausnrzahl2", &self.hausnrzahl2);
        crate::runtime::put(&mut m, "hausnrbuchstabe2", &self.hausnrbuchstabe2);
        crate::runtime::put(&mut m, "hausnrbereich", &self.hausnrbereich);
        crate::runtime::put(&mut m, "hnr_adr_zusammen", &self.hnr_adr_zusammen);
        crate::runtime::put(&mut m, "gnradresse", &self.gnradresse);
        crate::runtime::put(&mut m, "hofname", &self.hofname);
        crate::runtime::put(&mut m, "rw", &self.rw);
        crate::runtime::put(&mut m, "hw", &self.hw);
        crate::runtime::put(&mut m, "epsg", &self.epsg);
        crate::runtime::put(&mut m, "quelladresse", &self.quelladresse);
        crate::runtime::put(&mut m, "bestimmungsart", &self.bestimmungsart);
        crate::runtime::put(&mut m, "subcd", &self.subcd);
        crate::runtime::put(&mut m, "objektnummer", &self.objektnummer);
        crate::runtime::put(&mut m, "objfunktkennziffer", &self.objfunktkennziffer);
        crate::runtime::put(&mut m, "hauptadresse", &self.hauptadresse);
        crate::runtime::put(&mut m, "hausnrverbindung2", &self.hausnrverbindung2);
        crate::runtime::put(&mut m, "hausnrzahl3", &self.hausnrzahl3);
        crate::runtime::put(&mut m, "hausnrbuchstabe3", &self.hausnrbuchstabe3);
        crate::runtime::put(&mut m, "hausnrverbindung3", &self.hausnrverbindung3);
        crate::runtime::put(&mut m, "hausnrzahl4", &self.hausnrzahl4);
        crate::runtime::put(&mut m, "hausnrbuchstabe4", &self.hausnrbuchstabe4);
        crate::runtime::put(&mut m, "hausnrgebaeudebez", &self.hausnrgebaeudebez);
        crate::runtime::put(&mut m, "hnr_geb_zusammen", &self.hnr_geb_zusammen);
        crate::runtime::put(&mut m, "eigenschaft", &self.eigenschaft);
        crate::runtime::put(&mut m, "gemeindename", &self.gemeindename);
        crate::runtime::put(&mut m, "ortsname", &self.ortsname);
        crate::runtime::put(&mut m, "strassenname", &self.strassenname);
        crate::runtime::put(&mut m, "strassennamenzusatz", &self.strassennamenzusatz);
        crate::runtime::put(&mut m, "szusadrbest", &self.szusadrbest);
        crate::runtime::put(&mut m, "zustellort", &self.zustellort);
        crate::runtime::put(&mut m, "zustellort_id", &self.zustellort_id);
        crate::runtime::put(&mut m, "zaehlsprengelname", &self.zaehlsprengelname);
        m
    }
}

crate::runtime::object_serde!(BevAddress);
