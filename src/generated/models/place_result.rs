// Generated from the OpenAPI spec. Do not edit.

/// PlaceResponseResult
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PlaceResult {
    /// List of up to 10 matching places
    ///
    ///
    /// Always sent by the API.
    pub hits: Option<Vec<PlaceResultHit>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PlaceResult {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            hits: crate::runtime::take(&mut m, "hits"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "hits", &self.hits);
        m
    }
}

crate::runtime::object_serde!(PlaceResult);

/// A value of [`PlaceResult`](super::PlaceResult) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no other variant matches is read as `PlaceSuggestion`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PlaceResultHit {
    /// [`PlaceSuggestion`](super::PlaceSuggestion).
    PlaceSuggestion(Box<super::PlaceSuggestion>),
}

impl crate::runtime::Hydrate for PlaceResultHit {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(&m, &[], &["id", "name", "descriptive_name", "country_iso"]) {
            return Ok(Self::PlaceSuggestion(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::PlaceSuggestion(Box::new(
            crate::runtime::Object::from_map(m),
        )))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::PlaceSuggestion(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
        }
    }
}

crate::runtime::hydrate_serde!(PlaceResultHit);
