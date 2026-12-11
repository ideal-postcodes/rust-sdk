// Generated from the OpenAPI spec. Do not edit.

/// Email Verification Response
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct EmailResponse {
    /// Always sent by the API.
    pub code: Option<i64>,
    /// Always sent by the API.
    pub message: Option<String>,
    /// Always sent by the API.
    pub result: Option<EmailResponseResult>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for EmailResponse {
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

crate::runtime::object_serde!(EmailResponse);

/// A value of [`EmailResponse`](super::EmailResponse) that takes one of several shapes.
///
/// The variant is picked by the fields the API sends. A value no other variant matches is read as `Email`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum EmailResponseResult {
    /// [`Email`](super::Email).
    Email(Box<super::Email>),
    /// [`UnknownEmail`](super::UnknownEmail).
    UnknownEmail(Box<super::UnknownEmail>),
}

impl crate::runtime::Hydrate for EmailResponseResult {
    fn hydrate(v: serde_json::Value) -> Result<Self, serde_json::Value> {
        let serde_json::Value::Object(m) = v else {
            return Err(v);
        };
        if crate::runtime::matches(
            &m,
            &[("result", &[serde_json::Value::from("unknown")][..])],
            &[],
        ) {
            return Ok(Self::UnknownEmail(Box::new(
                crate::runtime::Object::from_map(m),
            )));
        }
        if crate::runtime::matches(
            &m,
            &[],
            &[
                "result",
                "deliverable",
                "disposable",
                "free",
                "role",
                "catchall",
                "suggestions",
            ],
        ) {
            return Ok(Self::Email(Box::new(crate::runtime::Object::from_map(m))));
        }
        Ok(Self::Email(Box::new(crate::runtime::Object::from_map(m))))
    }

    fn dehydrate(&self) -> serde_json::Value {
        match self {
            Self::Email(x) => serde_json::Value::Object(crate::runtime::Object::to_map(&**x)),
            Self::UnknownEmail(x) => {
                serde_json::Value::Object(crate::runtime::Object::to_map(&**x))
            }
        }
    }
}

crate::runtime::hydrate_serde!(EmailResponseResult);
