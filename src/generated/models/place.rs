// Generated from the OpenAPI spec. Do not edit.

/// A geographical place: an administrative division, capital or seat of administration city drawn from GeoNames. `GET /places` returns a suggestion for each match and `GET /places/{place}` resolves a suggestion id to the full place. `native` holds the underlying GeoNames record.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Place {
    /// Globally unique internally generated identifier for a place
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Indicates the provenance of a place.
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Place name
    ///
    ///
    /// Always sent by the API.
    pub name: Option<String>,
    /// Longer form description of the place.
    ///
    ///
    /// Always sent by the API.
    pub descriptive_name: Option<String>,
    /// 3-letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// Language represented by 2-letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<super::Language>,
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
    /// Native representation of a place
    pub native: Option<PlaceNative>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Place {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            name: crate::runtime::take(&mut m, "name"),
            descriptive_name: crate::runtime::take(&mut m, "descriptive_name"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            language: crate::runtime::take(&mut m, "language"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            native: crate::runtime::take(&mut m, "native"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "name", &self.name);
        crate::runtime::put(&mut m, "descriptive_name", &self.descriptive_name);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "native", &self.native);
        m
    }
}

crate::runtime::object_serde!(Place);

/// A value of [`Place`](super::Place) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no variant matches is kept as `Raw`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PlaceNative {
    /// [`GeonamesPlace`](super::GeonamesPlace).
    GeonamesPlace(Box<super::GeonamesPlace>),
    /// A value no variant describes, kept as sent.
    Raw(serde_json::Value),
}

impl crate::runtime::Hydrate for PlaceNative {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(
            &m,
            &[("dataset", &[serde_json::Value::from("geonames")][..])],
            &[
                "id",
                "dataset",
                "geonameid",
                "name",
                "asciiname",
                "alternatenames",
                "language",
                "latitude",
                "longitude",
                "feature_class",
                "feature_code",
                "country_code",
                "country_iso",
                "cc2",
                "admin1_name",
                "admin1_geonameid",
                "admin1_code",
                "admin2_name",
                "admin2_geonameid",
                "admin2_code",
                "admin3_code",
                "admin4_code",
                "population",
                "elevation",
                "dem",
                "timezone",
                "modification_date",
            ],
        ) {
            return Ok(Self::GeonamesPlace(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::Raw(serde_json::Value::Object(m)))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::GeonamesPlace(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::Raw(v) => v.clone(),
        }
    }
}

crate::runtime::hydrate_serde!(PlaceNative);
