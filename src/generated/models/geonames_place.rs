// Generated from the OpenAPI spec. Do not edit.

/// The GeoNames record backing a place, as indexed.
///
/// Only administrative divisions (feature class `A`) and capital or seat-of-administration cities (feature codes `PPLC` and `PPLA*`) are indexed. Historical features (feature codes ending in `H`) are excluded.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GeonamesPlace {
    /// Unique place ID
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Indicates the provenance of a place
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Unique identifier for GeoNames place
    ///
    /// Always sent by the API.
    pub geonameid: Option<i64>,
    /// Place name (UTF8)
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// Place name (ASCII). Empty string if not available
    ///
    /// Always sent by the API.
    pub asciiname: Option<String>,
    /// List of alternate names for the place
    ///
    /// Always sent by the API.
    pub alternatenames: Option<Vec<String>>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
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
    /// GeoNames single-letter feature class (<http://www.geonames.org/export/codes.html>). Only two are indexed
    ///
    ///   - `A` Country, state, region
    ///   - `P` City, village
    ///
    /// Always sent by the API.
    pub feature_class: Option<super::FeatureClass>,
    /// Full GeoNames feature code (<http://www.geonames.org/export/codes.html>)
    ///
    /// Always sent by the API.
    pub feature_code: Option<String>,
    /// 2-letter ISO country code. Empty string if not available
    ///
    /// Always sent by the API.
    pub country_code: Option<String>,
    /// 3-letter ISO country code derived from `country_code`. Empty string if the country cannot be resolved
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// List of other country codes mapping to this place
    ///
    /// Always sent by the API.
    pub cc2: Option<Vec<String>>,
    /// Name of first administrative area. Empty string if not available
    ///
    /// Always sent by the API.
    pub admin1_name: Option<String>,
    /// GeoName ID for first administrative area
    pub admin1_geonameid: Option<i64>,
    /// Fipscode (subject to change to iso code)
    ///
    /// Always sent by the API.
    pub admin1_code: Option<String>,
    /// Name of second administrative area. Empty string if not available
    ///
    /// Always sent by the API.
    pub admin2_name: Option<String>,
    /// GeoName ID for second administrative area
    pub admin2_geonameid: Option<i64>,
    /// Code for the second administrative division
    ///
    /// Always sent by the API.
    pub admin2_code: Option<String>,
    /// Code for third level administrative division
    ///
    /// Always sent by the API.
    pub admin3_code: Option<String>,
    /// Code for fourth level administrative division
    ///
    /// Always sent by the API.
    pub admin4_code: Option<String>,
    /// Population at place. Represented as a string as it can be larger than a 32-bit integer
    ///
    /// Always sent by the API.
    pub population: Option<String>,
    /// Elevation in metres. `null` if not available
    pub elevation: Option<i64>,
    /// Digital elevation model (srtm3 or gtopo30), average elevation in metres
    pub dem: Option<i64>,
    /// The IANA timezone ID. Empty string if not available
    ///
    /// Always sent by the API.
    pub timezone: Option<String>,
    /// Date the GeoNames record was last modified
    ///
    /// Always sent by the API.
    pub modification_date: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for GeonamesPlace {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            geonameid: crate::runtime::take(&mut m, "geonameid"),
            name: crate::runtime::take(&mut m, "name"),
            asciiname: crate::runtime::take(&mut m, "asciiname"),
            alternatenames: crate::runtime::take(&mut m, "alternatenames"),
            language: crate::runtime::take(&mut m, "language"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            feature_class: crate::runtime::take(&mut m, "feature_class"),
            feature_code: crate::runtime::take(&mut m, "feature_code"),
            country_code: crate::runtime::take(&mut m, "country_code"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            cc2: crate::runtime::take(&mut m, "cc2"),
            admin1_name: crate::runtime::take(&mut m, "admin1_name"),
            admin1_geonameid: crate::runtime::take(&mut m, "admin1_geonameid"),
            admin1_code: crate::runtime::take(&mut m, "admin1_code"),
            admin2_name: crate::runtime::take(&mut m, "admin2_name"),
            admin2_geonameid: crate::runtime::take(&mut m, "admin2_geonameid"),
            admin2_code: crate::runtime::take(&mut m, "admin2_code"),
            admin3_code: crate::runtime::take(&mut m, "admin3_code"),
            admin4_code: crate::runtime::take(&mut m, "admin4_code"),
            population: crate::runtime::take(&mut m, "population"),
            elevation: crate::runtime::take(&mut m, "elevation"),
            dem: crate::runtime::take(&mut m, "dem"),
            timezone: crate::runtime::take(&mut m, "timezone"),
            modification_date: crate::runtime::take(&mut m, "modification_date"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "geonameid", &self.geonameid);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "asciiname", &self.asciiname);
        crate::runtime::put(&mut m, "alternatenames", &self.alternatenames);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "feature_class", &self.feature_class);
        crate::runtime::put(&mut m, "feature_code", &self.feature_code);
        crate::runtime::put(&mut m, "country_code", &self.country_code);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "cc2", &self.cc2);
        crate::runtime::put(&mut m, "admin1_name", &self.admin1_name);
        crate::runtime::put(&mut m, "admin1_geonameid", &self.admin1_geonameid);
        crate::runtime::put(&mut m, "admin1_code", &self.admin1_code);
        crate::runtime::put(&mut m, "admin2_name", &self.admin2_name);
        crate::runtime::put(&mut m, "admin2_geonameid", &self.admin2_geonameid);
        crate::runtime::put(&mut m, "admin2_code", &self.admin2_code);
        crate::runtime::put(&mut m, "admin3_code", &self.admin3_code);
        crate::runtime::put(&mut m, "admin4_code", &self.admin4_code);
        crate::runtime::put(&mut m, "population", &self.population);
        crate::runtime::put(&mut m, "elevation", &self.elevation);
        crate::runtime::put(&mut m, "dem", &self.dem);
        crate::runtime::put(&mut m, "timezone", &self.timezone);
        crate::runtime::put(&mut m, "modification_date", &self.modification_date);
        m
    }
}

crate::runtime::object_serde!(GeonamesPlace);
