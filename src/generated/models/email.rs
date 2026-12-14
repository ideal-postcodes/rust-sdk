// Generated from the OpenAPI spec. Do not edit.

/// Email Object
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct Email {
    /// `not_deliverable` when the address was found not to accept email, otherwise `deliverable`. Agrees with `deliverable`
    ///
    /// Always sent by the API.
    pub result: Option<super::EmailResult>,
    /// Returns `true` if the email can be delivered
    ///
    /// Always sent by the API.
    pub deliverable: Option<bool>,
    /// Returns `true` if email comes from a disposable email service like temp-mail
    ///
    /// Always sent by the API.
    pub disposable: Option<bool>,
    /// Returns `true` if the email originates from a free service like Outlook or Gmail.
    ///
    /// Always sent by the API.
    pub free: Option<bool>,
    /// Returns `true` if the address belongs to a role rather than a person, such as `admin`, `support` or `postmaster`
    ///
    /// Always sent by the API.
    pub role: Option<bool>,
    /// Returns `true` if this domain accepts all emails regardless of username
    ///
    /// Always sent by the API.
    pub catchall: Option<bool>,
    /// Returns an array of suggested email addresses if the email address is not deliverable. The suggested emails are not validated.
    ///
    /// Always sent by the API.
    pub suggestions: Option<Vec<String>>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for Email {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            result: crate::runtime::take(&mut m, "result"),
            deliverable: crate::runtime::take(&mut m, "deliverable"),
            disposable: crate::runtime::take(&mut m, "disposable"),
            free: crate::runtime::take(&mut m, "free"),
            role: crate::runtime::take(&mut m, "role"),
            catchall: crate::runtime::take(&mut m, "catchall"),
            suggestions: crate::runtime::take(&mut m, "suggestions"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "result", &self.result);
        crate::runtime::put(&mut m, "deliverable", &self.deliverable);
        crate::runtime::put(&mut m, "disposable", &self.disposable);
        crate::runtime::put(&mut m, "free", &self.free);
        crate::runtime::put(&mut m, "role", &self.role);
        crate::runtime::put(&mut m, "catchall", &self.catchall);
        crate::runtime::put(&mut m, "suggestions", &self.suggestions);
        m
    }
}

crate::runtime::object_serde!(Email);
