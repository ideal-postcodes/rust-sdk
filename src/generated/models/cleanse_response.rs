// Generated from the OpenAPI spec. Do not edit.

/// Address Cleanse Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct CleanseResponse {
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub result: Option<CleanseResponseResult>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for CleanseResponse {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            code: crate::runtime::take(&mut m, "code"),
            message: crate::runtime::take(&mut m, "message"),
            result: crate::runtime::take(&mut m, "result"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "code", &self.code);
        crate::runtime::put(&mut m, "message", &self.message);
        crate::runtime::put(&mut m, "result", &self.result);
        m
    }
}

crate::runtime::object_serde!(CleanseResponse);

/// A value of [`CleanseResponse`](super::CleanseResponse) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no other variant matches is read as `GbrCleanseMatch`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum CleanseResponseResult {
    /// [`GbrCleanseMatch`](super::GbrCleanseMatch).
    GbrCleanseMatch(Box<super::GbrCleanseMatch>),
    /// [`GbrCleanseNoMatch`](super::GbrCleanseNoMatch).
    GbrCleanseNoMatch(Box<super::GbrCleanseNoMatch>),
}

impl crate::runtime::Hydrate for CleanseResponseResult {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(&m, &[("match", &[serde_json::Value::Null][..])], &[]) {
            return Ok(Self::GbrCleanseNoMatch(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[],
            &[
                "query",
                "match",
                "count",
                "fit",
                "confidence",
                "organisation_match",
                "premise_match",
                "postcode_match",
                "thoroughfare_match",
                "locality_match",
                "post_town_match",
            ],
        ) {
            return Ok(Self::GbrCleanseMatch(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::GbrCleanseMatch(Box::new(
            crate::runtime::Object::from_map(m),
        )))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::GbrCleanseMatch(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
            Self::GbrCleanseNoMatch(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
        }
    }
}

crate::runtime::hydrate_serde!(CleanseResponseResult);
