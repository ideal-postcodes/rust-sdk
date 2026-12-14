// Generated from the OpenAPI spec. Do not edit.

/// Address Match
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GbrCleanseMatch {
    /// The address searched, which is your query with any `postcode`, `post_town` or `county` from the request appended
    ///
    /// Always sent by the API.
    pub query: Option<String>,
    /// The nearest address. Weak or nonsense input still returns one, so check `confidence` and `fit` before using it
    ///
    /// Always sent by the API.
    pub r#match: Option<super::Address>,
    /// The number of candidate addresses the search considered, up to 10. Cleanse returns the closest one.
    ///
    ///
    /// Always sent by the API.
    pub count: Option<i64>,
    /// The share of your input found in the matched address, from 0 to 1. Words the address does not explain lower it, so a wrong address scores a low fit. Elements you leave out do not lower it. Read it alongside `confidence`: a correct address given with little detail and a wrong address can have similar confidence, but the wrong one has the lower fit.
    ///
    ///
    /// Always sent by the API.
    pub fit: Option<f64>,
    /// The share of the matched address that your input confirms, from 0 to 1. Each incorrect, missing or misspelt element lowers it, so an input without a postcode or post town scores lower even when the address is right. It is also lowered when another address matches the input nearly as well. 0 means no element of the matched address appears in the input: the address is a guess, but it is still returned and still costs a lookup.
    ///
    ///
    /// Always sent by the API.
    pub confidence: Option<f64>,
    /// How closely the organisation of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub organisation_match: Option<super::OrganisationMatch>,
    /// How closely the premise of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub premise_match: Option<super::PremiseMatch>,
    /// How closely the postcode of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub postcode_match: Option<super::PostcodeMatch>,
    /// How closely the street of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub thoroughfare_match: Option<super::ThoroughfareMatch>,
    /// How closely the locality of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub locality_match: Option<super::LocalityMatch>,
    /// How closely the post town of the matched address appears in the input. FULL: appears in the input in full. PARTIAL: appears with small differences, such as an abbreviation or a typo. INCORRECT: only a trace appears in the input. MISSING: does not appear in the input. NA: the matched address has no such element.
    ///
    ///
    /// Always sent by the API.
    pub post_town_match: Option<super::PostTownMatch>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for GbrCleanseMatch {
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

crate::runtime::object_serde!(GbrCleanseMatch);
