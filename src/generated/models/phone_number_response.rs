// Generated from the OpenAPI spec. Do not edit.

/// Phone Number Verification Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PhoneNumberResponse {
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub result: Option<PhoneNumberResponseResult>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for PhoneNumberResponse {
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

crate::runtime::object_serde!(PhoneNumberResponse);

/// A value of [`PhoneNumberResponse`](super::PhoneNumberResponse) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no other variant matches is read as `PhoneNumber`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PhoneNumberResponseResult {
    /// [`PhoneNumber`](super::PhoneNumber).
    PhoneNumber(Box<super::PhoneNumber>),
    /// [`InvalidPhoneNumber`](super::InvalidPhoneNumber).
    InvalidPhoneNumber(Box<super::InvalidPhoneNumber>),
}

impl crate::runtime::Hydrate for PhoneNumberResponseResult {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(&m, &[("valid", &[serde_json::Value::Bool(false)][..])], &[]) {
            return Ok(Self::InvalidPhoneNumber(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[],
            &[
                "valid",
                "national_format",
                "international_format",
                "iso_country",
                "iso_country_2",
                "country",
                "current_carrier",
                "original_carrier",
            ],
        ) {
            return Ok(Self::PhoneNumber(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        Ok(Self::PhoneNumber(Box::new(
            crate::runtime::Object::from_map(m),
        )))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::PhoneNumber(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::InvalidPhoneNumber(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
        }
    }
}

crate::runtime::hydrate_serde!(PhoneNumberResponseResult);
