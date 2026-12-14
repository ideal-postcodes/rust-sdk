// Generated from the OpenAPI spec. Do not edit.

/// Returned only when the input is too short to search or the search finds no candidate. Free. Weak input usually returns an Address Match with low scores instead.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GbrCleanseNoMatch {
    /// Always an empty string on a no-match
    ///
    /// Always sent by the API.
    pub query: Option<String>,
    /// Always null. The input was too short to search or the search found no candidate
    pub r#match: Option<serde_json::Value>,
    /// Always 0
    ///
    /// Always sent by the API.
    pub count: Option<i64>,
    /// Always 0
    ///
    /// Always sent by the API.
    pub fit: Option<f64>,
    /// Always 0
    ///
    /// Always sent by the API.
    pub confidence: Option<f64>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub organisation_match: Option<String>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub premise_match: Option<String>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub postcode_match: Option<String>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub thoroughfare_match: Option<String>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub locality_match: Option<String>,
    /// Always NO_MATCH
    ///
    /// Always sent by the API.
    pub post_town_match: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for GbrCleanseNoMatch {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            query: crate::runtime::take(&mut m, "query"),
            r#match: crate::runtime::take(&mut m, "match"),
            count: crate::runtime::take(&mut m, "count"),
            fit: crate::runtime::take(&mut m, "fit"),
            confidence: crate::runtime::take(&mut m, "confidence"),
            organisation_match: crate::runtime::take(&mut m, "organisation_match"),
            premise_match: crate::runtime::take(&mut m, "premise_match"),
            postcode_match: crate::runtime::take(&mut m, "postcode_match"),
            thoroughfare_match: crate::runtime::take(&mut m, "thoroughfare_match"),
            locality_match: crate::runtime::take(&mut m, "locality_match"),
            post_town_match: crate::runtime::take(&mut m, "post_town_match"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "query", &self.query);
        crate::runtime::put(&mut m, "match", &self.r#match);
        crate::runtime::put(&mut m, "count", &self.count);
        crate::runtime::put(&mut m, "fit", &self.fit);
        crate::runtime::put(&mut m, "confidence", &self.confidence);
        crate::runtime::put(&mut m, "organisation_match", &self.organisation_match);
        crate::runtime::put(&mut m, "premise_match", &self.premise_match);
        crate::runtime::put(&mut m, "postcode_match", &self.postcode_match);
        crate::runtime::put(&mut m, "thoroughfare_match", &self.thoroughfare_match);
        crate::runtime::put(&mut m, "locality_match", &self.locality_match);
        crate::runtime::put(&mut m, "post_town_match", &self.post_town_match);
        m
    }
}

crate::runtime::object_serde!(GbrCleanseNoMatch);
