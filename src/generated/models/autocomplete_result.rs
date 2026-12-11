// Generated from the OpenAPI spec. Do not edit.

/// AutocompleteResponseResult
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct AutocompleteResult {
    /// UK hits (the default `GBR` context) take the UK Address Suggestion shape, with `udprn`, optional `umprn` and populated `urls`. Hits in other contexts take the Address Suggestion shape, whose `urls` is empty.
    ///
    /// Always sent by the API.
    pub hits: Option<Vec<AutocompleteResultHit>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for AutocompleteResult {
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

crate::runtime::object_serde!(AutocompleteResult);

/// A value of [`AutocompleteResult`](super::AutocompleteResult) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no other variant matches is read as `AddressSuggestion`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AutocompleteResultHit {
    /// [`UkAddressSuggestion`](super::UkAddressSuggestion).
    UkAddressSuggestion(Box<super::UkAddressSuggestion>),
    /// [`AddressSuggestion`](super::AddressSuggestion).
    AddressSuggestion(Box<super::AddressSuggestion>),
}

impl crate::runtime::Hydrate for AutocompleteResultHit {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(&m, &[], &["id", "suggestion", "udprn", "urls"]) {
            return Ok(Self::UkAddressSuggestion(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(&m, &[], &["id", "suggestion", "urls"]) {
            return Ok(Self::AddressSuggestion(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::AddressSuggestion(Box::new(
            crate::runtime::Object::from_map(m),
        )))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::UkAddressSuggestion(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::AddressSuggestion(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
        }
    }
}

crate::runtime::hydrate_serde!(AutocompleteResultHit);
