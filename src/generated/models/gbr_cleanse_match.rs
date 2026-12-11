// Generated from the OpenAPI spec. Do not edit.

/// Address Match
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GbrCleanseMatch {
    /// Originally submitted query
    ///
    /// Always sent by the API.
    pub query: Option<String>,
    /// Nearest matching address
    ///
    /// Always sent by the API.
    pub r#match: Option<super::Address>,
    /// The number of addresses we matched to the input. We return the closest match by default.
    ///
    ///
    /// Always sent by the API.
    pub count: Option<i64>,
    /// A score represented as a number between 1 and 0. Fit compares the address elements present in your query against the matching address elements. It does not incorporate elements you have not presented in the score. Fit and `confidence` are usually equal. Base decisions on `confidence`.
    ///
    ///
    /// Always sent by the API.
    pub fit: Option<f64>,
    /// A confidence score represented as a number between 1 and 0. 1 indicates a full match. 0 indicates no complete matching elements.
    ///
    ///
    /// Always sent by the API.
    pub confidence: Option<f64>,
    /// Match indicator for the organisation
    ///
    /// Always sent by the API.
    pub organisation_match: Option<super::OrganisationMatch>,
    /// Match indicator for the premise
    ///
    /// Always sent by the API.
    pub premise_match: Option<super::PremiseMatch>,
    /// Match indicator for the postcode
    ///
    /// Always sent by the API.
    pub postcode_match: Option<super::PostcodeMatch>,
    /// Match indicator for the street
    ///
    /// Always sent by the API.
    pub thoroughfare_match: Option<super::ThoroughfareMatch>,
    /// Match indicator for the locality
    ///
    /// Always sent by the API.
    pub locality_match: Option<super::LocalityMatch>,
    /// Match indicator for the post_town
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
