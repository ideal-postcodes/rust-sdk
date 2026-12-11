// Generated from the OpenAPI spec. Do not edit.

//! One request type per operation.

/// The request for [`Client::postcodes`](crate::Client::postcodes).
///
/// [`Postcodes::new`] takes the required values:
/// - `postcode`: Postcode to retrieve
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct Postcodes {
    postcode: String,
    filter: Option<String>,
    page: Option<i64>,
    tags: Option<String>,
    remove_organisation: Option<bool>,
    dataset: Option<Vec<crate::generated::models::Dataset>>,
    context: Option<String>,
}

impl Postcodes {
    /// A request with the required values.
    pub fn new(postcode: impl Into<String>) -> Self {
        Self {
            postcode: postcode.into(),
            filter: None,
            page: None,
            tags: None,
            remove_organisation: None,
            dataset: None,
            context: None,
        }
    }

    /// **Restrict Result Fields**
    ///
    /// Comma separated whitelist of address elements to return.
    ///
    /// E.g. `filter=line_1,line_2,line_3` returns only the `line_1`, `line_2` and `line_3` address elements in your response.
    pub fn filter(mut self, value: impl Into<String>) -> Self {
        self.filter = Some(value.into());
        self
    }

    /// **Page**
    ///
    /// 0-indexed indicator of the page of results to receive. Virtually all postcode results are returned on page 0.
    ///
    /// A small number of Multiple Residence postcodes may need pagination (i.e. have more than 100 premises).
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    /// **Remove Organisation**
    ///
    /// Removes organisation and department names from the address lines (`line_1`, `line_2`, ...). Remaining lines move up. Useful when delivering to people rather than businesses.
    ///
    /// Set to `true` to enable.
    ///
    /// `organisation_name`, `department_name` and the `native` record are unchanged. If removing the organisation and department would leave no address lines (e.g. `Asda PLC, London, SW1A 1AA`), they are kept and the lines are returned unchanged. Building and farm names (e.g. `hofname`, `adressetilleggsnavn`, `bdg_name`) are not removed.
    pub fn remove_organisation(mut self, value: bool) -> Self {
        self.remove_organisation = Some(value);
        self
    }

    /// **Filter by Dataset**
    ///
    /// Comma-separated list of datasets to search within.
    ///
    /// Filters results to only include addresses from the specified datasets. Useful for keys with multiple overlapping datasets enabled (e.g. `paf` and `abp`).
    pub fn dataset(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::generated::models::Dataset>>,
    ) -> Self {
        self.dataset = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// **Context**
    ///
    /// Limits search results, typically within a country.
    pub fn context(mut self, value: impl Into<String>) -> Self {
        self.context = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.filter {
            query.push(("filter", value));
        }
        if let Some(value) = self.page {
            query.push(("page", value.to_string()));
        }
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }
        if self.remove_organisation == Some(true) {
            query.push(("remove_organisation", "true".to_owned()));
        }
        if let Some(value) = self.dataset {
            query.push((
                "dataset",
                value
                    .iter()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }
        if let Some(value) = self.context {
            query.push(("context", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["postcodes".to_owned(), self.postcode],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::key_availability`](crate::Client::key_availability).
///
/// [`KeyAvailability::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct KeyAvailability {
    key: String,
}

impl KeyAvailability {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::None,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::key_details`](crate::Client::key_details).
///
/// [`KeyDetails::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct KeyDetails {
    key: String,
}

impl KeyDetails {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key, "details".to_owned()],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::update_key_details`](crate::Client::update_key_details).
///
/// [`UpdateKeyDetails::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetails {
    key: String,
    name: Option<String>,
    daily_limit: Option<UpdateKeyDetailsDailyLimit>,
    monthly_limit: Option<UpdateKeyDetailsMonthlyLimit>,
    individual_limit: Option<UpdateKeyDetailsIndividualLimit>,
    allowed_urls: Option<Vec<String>>,
    redact_days: Option<i64>,
    notifications: Option<UpdateKeyDetailsNotifications>,
    ip_forwarding: Option<bool>,
    datasets: Option<UpdateKeyDetailsDatasets>,
}

impl UpdateKeyDetails {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: None,
            daily_limit: None,
            monthly_limit: None,
            individual_limit: None,
            allowed_urls: None,
            redact_days: None,
            notifications: None,
            ip_forwarding: None,
            datasets: None,
        }
    }

    /// A name for the key
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn daily_limit(mut self, value: UpdateKeyDetailsDailyLimit) -> Self {
        self.daily_limit = Some(value);
        self
    }

    pub fn monthly_limit(mut self, value: UpdateKeyDetailsMonthlyLimit) -> Self {
        self.monthly_limit = Some(value);
        self
    }

    pub fn individual_limit(mut self, value: UpdateKeyDetailsIndividualLimit) -> Self {
        self.individual_limit = Some(value);
        self
    }

    /// A list of allowed URLs. An empty list disables the check. Up to 10 allowed.
    ///
    /// A request is allowed when its `Origin` or `Referer` header matches an entry. Use one of these formats:
    ///
    /// - `https://www.example.com` allows one site. Scheme and host must match
    /// - `*.example.com` allows the domain and all its subdomains
    ///
    /// See [Allowed URLs](https://docs.ideal-postcodes.co.uk/docs/guides/allowed-urls).
    pub fn allowed_urls(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_urls = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Number of days to preserve personal data stored in your key usage history. Set to 0 to prevent personal data storage
    pub fn redact_days(mut self, value: i64) -> Self {
        self.redact_days = Some(value);
        self
    }

    pub fn notifications(mut self, value: UpdateKeyDetailsNotifications) -> Self {
        self.notifications = Some(value);
        self
    }

    /// Accept IP addresses forwarded in the `IDPC-Source-IP` header
    pub fn ip_forwarding(mut self, value: bool) -> Self {
        self.ip_forwarding = Some(value);
        self
    }

    /// Datasets you can switch on or off for this key. Datasets set by your plan (`paf`, `mr`, `nyb`, `ecad`, `ecaf`) cannot be changed here: sending one with a different value returns a 400.
    pub fn datasets(mut self, value: UpdateKeyDetailsDatasets) -> Self {
        self.datasets = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.name {
            body.insert("name".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.daily_limit {
            body.insert("daily_limit".to_owned(), value.into_json());
        }
        if let Some(value) = self.monthly_limit {
            body.insert("monthly_limit".to_owned(), value.into_json());
        }
        if let Some(value) = self.individual_limit {
            body.insert("individual_limit".to_owned(), value.into_json());
        }
        if let Some(value) = self.allowed_urls {
            body.insert("allowed_urls".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.redact_days {
            body.insert("redact_days".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.notifications {
            body.insert("notifications".to_owned(), value.into_json());
        }
        if let Some(value) = self.ip_forwarding {
            body.insert("ip_forwarding".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.datasets {
            body.insert("datasets".to_owned(), value.into_json());
        }
        crate::runtime::Request {
            method: reqwest::Method::PUT,
            path: vec!["keys".to_owned(), self.key, "details".to_owned()],
            query: Vec::new(),
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The `daily_limit` object of [`UpdateKeyDetails`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetailsDailyLimit {
    limit: Option<Option<i64>>,
}

impl UpdateKeyDetailsDailyLimit {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// `number` or `null`. The daily lookup limit currently set on your key.
    /// `null` means the limit is currently disabled.
    ///
    /// Pass `None` to send `null`.
    pub fn limit(mut self, value: Option<i64>) -> Self {
        self.limit = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.limit {
            body.insert(
                "limit".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        serde_json::Value::Object(body)
    }
}

/// The `monthly_limit` object of [`UpdateKeyDetails`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetailsMonthlyLimit {
    limit: Option<Option<i64>>,
}

impl UpdateKeyDetailsMonthlyLimit {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// `number` or `null`. The monthly lookup limit currently set on your key.
    /// `null` means the limit is currently disabled.
    ///
    /// Pass `None` to send `null`.
    pub fn limit(mut self, value: Option<i64>) -> Self {
        self.limit = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.limit {
            body.insert(
                "limit".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        serde_json::Value::Object(body)
    }
}

/// The `individual_limit` object of [`UpdateKeyDetails`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetailsIndividualLimit {
    limit: Option<Option<i64>>,
}

impl UpdateKeyDetailsIndividualLimit {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// `number` or `null`. Limit set on the number of lookups that can be
    /// performed from a single IP address. `null` means the limit is currently
    /// disabled.
    ///
    /// Pass `None` to send `null`.
    pub fn limit(mut self, value: Option<i64>) -> Self {
        self.limit = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.limit {
            body.insert(
                "limit".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        serde_json::Value::Object(body)
    }
}

/// The `notifications` object of [`UpdateKeyDetails`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetailsNotifications {
    emails: Option<Vec<String>>,
    enabled: Option<bool>,
    balance_threshold: Option<Option<i64>>,
    no_balance: Option<bool>,
    limit_reached: Option<bool>,
}

impl UpdateKeyDetailsNotifications {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// A list of email addresses designated by you to receive notifications about this key. Up to 5 allowed.
    pub fn emails(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.emails = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// Indicates whether email notifications are enabled.
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Balance threshold that triggers a reminder email. null to disable.
    ///
    /// Pass `None` to send `null`.
    pub fn balance_threshold(mut self, value: Option<i64>) -> Self {
        self.balance_threshold = Some(value);
        self
    }

    /// Send notice when balance hits zero.
    pub fn no_balance(mut self, value: bool) -> Self {
        self.no_balance = Some(value);
        self
    }

    /// Send notice when rate limit is reached.
    pub fn limit_reached(mut self, value: bool) -> Self {
        self.limit_reached = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.emails {
            body.insert("emails".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.enabled {
            body.insert("enabled".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.balance_threshold {
            body.insert(
                "balance_threshold".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        if let Some(value) = self.no_balance {
            body.insert("no_balance".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.limit_reached {
            body.insert("limit_reached".to_owned(), serde_json::Value::from(value));
        }
        serde_json::Value::Object(body)
    }
}

/// The `datasets` object of [`UpdateKeyDetails`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateKeyDetailsDatasets {
    pafa: Option<bool>,
    pafw: Option<bool>,
    usps: Option<bool>,
    hereap: Option<bool>,
    herehk: Option<bool>,
    herei: Option<bool>,
    herem: Option<bool>,
    heremea: Option<bool>,
    heremeas: Option<bool>,
    herena: Option<bool>,
    hereo: Option<bool>,
    heresa: Option<bool>,
    heret: Option<bool>,
    hereee: Option<bool>,
    herewe: Option<bool>,
    phone: Option<bool>,
    email: Option<bool>,
    gnaf: Option<bool>,
    kadaster: Option<bool>,
    kartverket: Option<bool>,
    sdfi: Option<bool>,
    cannar: Option<bool>,
    fodbosa: Option<bool>,
    mois: Option<bool>,
    upujp: Option<bool>,
    bev: Option<bool>,
    ban: Option<bool>,
    swt: Option<bool>,
    ab: Option<bool>,
    abp: Option<bool>,
    nip: Option<bool>,
    gbrcleanse: Option<bool>,
    uspscleanse: Option<bool>,
}

impl UpdateKeyDetailsDatasets {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// UK Property Alias dataset
    pub fn pafa(mut self, value: bool) -> Self {
        self.pafa = Some(value);
        self
    }

    /// UK Welsh Language Dataset
    pub fn pafw(mut self, value: bool) -> Self {
        self.pafw = Some(value);
        self
    }

    /// US Address Dataset
    pub fn usps(mut self, value: bool) -> Self {
        self.usps = Some(value);
        self
    }

    /// Asia Pacific Address File
    pub fn hereap(mut self, value: bool) -> Self {
        self.hereap = Some(value);
        self
    }

    /// Hong Kong Address File
    pub fn herehk(mut self, value: bool) -> Self {
        self.herehk = Some(value);
        self
    }

    /// India Address File
    pub fn herei(mut self, value: bool) -> Self {
        self.herei = Some(value);
        self
    }

    /// Macau Address File
    pub fn herem(mut self, value: bool) -> Self {
        self.herem = Some(value);
        self
    }

    /// Middle East and Africa Address File
    pub fn heremea(mut self, value: bool) -> Self {
        self.heremea = Some(value);
        self
    }

    /// Middle East and Africa Extended File
    pub fn heremeas(mut self, value: bool) -> Self {
        self.heremeas = Some(value);
        self
    }

    /// North America Address File
    pub fn herena(mut self, value: bool) -> Self {
        self.herena = Some(value);
        self
    }

    /// Oceania Address File
    pub fn hereo(mut self, value: bool) -> Self {
        self.hereo = Some(value);
        self
    }

    /// South America Address File
    pub fn heresa(mut self, value: bool) -> Self {
        self.heresa = Some(value);
        self
    }

    /// Taiwan Address File
    pub fn heret(mut self, value: bool) -> Self {
        self.heret = Some(value);
        self
    }

    /// Eastern Europe Address File
    pub fn hereee(mut self, value: bool) -> Self {
        self.hereee = Some(value);
        self
    }

    /// Western Europe Address File
    pub fn herewe(mut self, value: bool) -> Self {
        self.herewe = Some(value);
        self
    }

    /// Phone validation is enabled
    pub fn phone(mut self, value: bool) -> Self {
        self.phone = Some(value);
        self
    }

    /// Email validation is enabled
    pub fn email(mut self, value: bool) -> Self {
        self.email = Some(value);
        self
    }

    /// Australia: Geoscape Geocoded National Address File
    pub fn gnaf(mut self, value: bool) -> Self {
        self.gnaf = Some(value);
        self
    }

    /// Netherlands: Kadaster BAG 2.0 Address File
    pub fn kadaster(mut self, value: bool) -> Self {
        self.kadaster = Some(value);
        self
    }

    /// Norway: Kartverket Address File
    pub fn kartverket(mut self, value: bool) -> Self {
        self.kartverket = Some(value);
        self
    }

    /// Denmark: SDFI Address File
    pub fn sdfi(mut self, value: bool) -> Self {
        self.sdfi = Some(value);
        self
    }

    /// Canada: Statistics Canada National Address Register
    pub fn cannar(mut self, value: bool) -> Self {
        self.cannar = Some(value);
        self
    }

    /// Belgium: FOD BOSA Address File
    pub fn fodbosa(mut self, value: bool) -> Self {
        self.fodbosa = Some(value);
        self
    }

    /// South Korea: MOIS Address File
    pub fn mois(mut self, value: bool) -> Self {
        self.mois = Some(value);
        self
    }

    /// Japan: UPU Address File
    pub fn upujp(mut self, value: bool) -> Self {
        self.upujp = Some(value);
        self
    }

    /// Austria: BEV Address File
    pub fn bev(mut self, value: bool) -> Self {
        self.bev = Some(value);
        self
    }

    /// France: BAN (Base Adresse Nationale)
    pub fn ban(mut self, value: bool) -> Self {
        self.ban = Some(value);
        self
    }

    /// Switzerland and Liechtenstein: Swisstopo Address File
    pub fn swt(mut self, value: bool) -> Self {
        self.swt = Some(value);
        self
    }

    /// UK AddressBase dataset
    pub fn ab(mut self, value: bool) -> Self {
        self.ab = Some(value);
        self
    }

    /// UK AddressBase Premium dataset
    pub fn abp(mut self, value: bool) -> Self {
        self.abp = Some(value);
        self
    }

    /// Northern Ireland Pointer Dataset
    pub fn nip(mut self, value: bool) -> Self {
        self.nip = Some(value);
        self
    }

    /// UK GBR Cleanse
    pub fn gbrcleanse(mut self, value: bool) -> Self {
        self.gbrcleanse = Some(value);
        self
    }

    /// US CASS Cleanse
    pub fn uspscleanse(mut self, value: bool) -> Self {
        self.uspscleanse = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.pafa {
            body.insert("pafa".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.pafw {
            body.insert("pafw".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.usps {
            body.insert("usps".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.hereap {
            body.insert("hereap".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.herehk {
            body.insert("herehk".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.herei {
            body.insert("herei".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.herem {
            body.insert("herem".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.heremea {
            body.insert("heremea".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.heremeas {
            body.insert("heremeas".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.herena {
            body.insert("herena".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.hereo {
            body.insert("hereo".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.heresa {
            body.insert("heresa".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.heret {
            body.insert("heret".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.hereee {
            body.insert("hereee".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.herewe {
            body.insert("herewe".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.phone {
            body.insert("phone".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.email {
            body.insert("email".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.gnaf {
            body.insert("gnaf".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.kadaster {
            body.insert("kadaster".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.kartverket {
            body.insert("kartverket".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.sdfi {
            body.insert("sdfi".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.cannar {
            body.insert("cannar".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.fodbosa {
            body.insert("fodbosa".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.mois {
            body.insert("mois".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.upujp {
            body.insert("upujp".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.bev {
            body.insert("bev".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.ban {
            body.insert("ban".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.swt {
            body.insert("swt".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.ab {
            body.insert("ab".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.abp {
            body.insert("abp".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.nip {
            body.insert("nip".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.gbrcleanse {
            body.insert("gbrcleanse".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.uspscleanse {
            body.insert("uspscleanse".to_owned(), serde_json::Value::from(value));
        }
        serde_json::Value::Object(body)
    }
}

/// The request for [`Client::key_usage`](crate::Client::key_usage).
///
/// [`KeyUsage::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct KeyUsage {
    key: String,
    start: Option<i64>,
    end: Option<i64>,
    tags: Option<String>,
    licensee: Option<String>,
}

impl KeyUsage {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            start: None,
            end: None,
            tags: None,
            licensee: None,
        }
    }

    /// **Start Timestamp**
    ///
    /// A start date/time in the form of a UNIX Timestamp in milliseconds. E.g. `1418556452651`
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }

    /// **End Timestamp**
    ///
    /// An end date/time in the form of a UNIX Timestamp in milliseconds. E.g.  `1418556477882`
    pub fn end(mut self, value: i64) -> Self {
        self.end = Some(value);
        self
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    /// **Licensee Key**
    ///
    /// Uniquely identifies a licensee.
    pub fn licensee(mut self, value: impl Into<String>) -> Self {
        self.licensee = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.start {
            query.push(("start", value.to_string()));
        }
        if let Some(value) = self.end {
            query.push(("end", value.to_string()));
        }
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }
        if let Some(value) = self.licensee {
            query.push(("licensee", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key, "usage".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::key_logs`](crate::Client::key_logs).
///
/// [`KeyLogs::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct KeyLogs {
    key: String,
    start: Option<i64>,
    end: Option<i64>,
    licensee: Option<String>,
}

impl KeyLogs {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            start: None,
            end: None,
            licensee: None,
        }
    }

    /// **Start Timestamp**
    ///
    /// A start date/time in the form of a UNIX Timestamp in milliseconds. E.g. `1418556452651`
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }

    /// **End Timestamp**
    ///
    /// An end date/time in the form of a UNIX Timestamp in milliseconds. E.g.  `1418556477882`
    pub fn end(mut self, value: i64) -> Self {
        self.end = Some(value);
        self
    }

    /// **Licensee Key**
    ///
    /// Uniquely identifies a licensee.
    pub fn licensee(mut self, value: impl Into<String>) -> Self {
        self.licensee = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.start {
            query.push(("start", value.to_string()));
        }
        if let Some(value) = self.end {
            query.push(("end", value.to_string()));
        }
        if let Some(value) = self.licensee {
            query.push(("licensee", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key, "lookups".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "text/csv",
        }
    }
}

/// The request for [`Client::address_cleanse`](crate::Client::address_cleanse).
///
/// [`AddressCleanse::new`] takes the required values:
/// - `query`: Freeform address input to cleanse
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct AddressCleanse {
    tags: Option<String>,
    remove_organisation: Option<bool>,
    context: Option<String>,
    query: String,
    postcode: Option<String>,
    post_town: Option<String>,
    county: Option<String>,
}

impl AddressCleanse {
    /// A request with the required values.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            tags: None,
            remove_organisation: None,
            context: None,
            query: query.into(),
            postcode: None,
            post_town: None,
            county: None,
        }
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    /// **Remove Organisation**
    ///
    /// Removes organisation and department names from the address lines (`line_1`, `line_2`, ...). Remaining lines move up. Useful when delivering to people rather than businesses.
    ///
    /// Set to `true` to enable.
    ///
    /// `organisation_name`, `department_name` and the `native` record are unchanged. If removing the organisation and department would leave no address lines (e.g. `Asda PLC, London, SW1A 1AA`), they are kept and the lines are returned unchanged. Building and farm names (e.g. `hofname`, `adressetilleggsnavn`, `bdg_name`) are not removed.
    pub fn remove_organisation(mut self, value: bool) -> Self {
        self.remove_organisation = Some(value);
        self
    }

    /// Identify the country of the address to cleanse. Defaults to UK (GBR)
    pub fn context(mut self, value: impl Into<String>) -> Self {
        self.context = Some(value.into());
        self
    }

    /// Optionally specify the postal code for the address.
    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// Optionally specify the city or town of the address.
    ///
    /// This should be the "post town" of the address.
    pub fn post_town(mut self, value: impl Into<String>) -> Self {
        self.post_town = Some(value.into());
        self
    }

    /// Optionally specify the county of the address.
    ///
    /// We recommend omitting this field as county data is unreliable.
    pub fn county(mut self, value: impl Into<String>) -> Self {
        self.county = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }
        if self.remove_organisation == Some(true) {
            query.push(("remove_organisation", "true".to_owned()));
        }
        if let Some(value) = self.context {
            query.push(("context", value));
        }
        let mut body = serde_json::Map::new();
        body.insert("query".to_owned(), serde_json::Value::from(self.query));
        if let Some(value) = self.postcode {
            body.insert("postcode".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.post_town {
            body.insert("post_town".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.county {
            body.insert("county".to_owned(), serde_json::Value::from(value));
        }
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec!["cleanse".to_owned(), "addresses".to_owned()],
            query,
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::find_address`](crate::Client::find_address).
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct FindAddress {
    query: Option<String>,
    dataset: Option<Vec<crate::generated::models::Dataset>>,
    context: Option<String>,
    limit: Option<i64>,
    bias_lonlat: Option<String>,
    bias_ip: Option<bool>,
    r#box: Option<String>,
    postcode_outward: Option<String>,
    postcode: Option<String>,
    postcode_area: Option<String>,
    postcode_sector: Option<String>,
    post_town: Option<String>,
    uprn: Option<i64>,
    country: Option<String>,
    postcode_type: Option<String>,
    su_organisation_indicator: Option<String>,
    bias_postcode_outward: Option<String>,
    bias_postcode: Option<String>,
    bias_postcode_area: Option<String>,
    bias_postcode_sector: Option<String>,
    bias_post_town: Option<String>,
    bias_thoroughfare: Option<String>,
    bias_country: Option<String>,
    postal_code: Option<String>,
    postal_code_2: Option<String>,
    postal_code_3: Option<String>,
    city: Option<String>,
    state: Option<String>,
    state_code: Option<String>,
    bias_postal_code: Option<String>,
    bias_postal_code_2: Option<String>,
    bias_postal_code_3: Option<String>,
    bias_city: Option<String>,
    bias_state: Option<String>,
    bias_state_code: Option<String>,
    is_pobox: Option<bool>,
    is_business: Option<bool>,
}

impl FindAddress {
    /// A request with no parameters set.
    pub fn new() -> Self {
        Self {
            query: None,
            dataset: None,
            context: None,
            limit: None,
            bias_lonlat: None,
            bias_ip: None,
            r#box: None,
            postcode_outward: None,
            postcode: None,
            postcode_area: None,
            postcode_sector: None,
            post_town: None,
            uprn: None,
            country: None,
            postcode_type: None,
            su_organisation_indicator: None,
            bias_postcode_outward: None,
            bias_postcode: None,
            bias_postcode_area: None,
            bias_postcode_sector: None,
            bias_post_town: None,
            bias_thoroughfare: None,
            bias_country: None,
            postal_code: None,
            postal_code_2: None,
            postal_code_3: None,
            city: None,
            state: None,
            state_code: None,
            bias_postal_code: None,
            bias_postal_code_2: None,
            bias_postal_code_3: None,
            bias_city: None,
            bias_state: None,
            bias_state_code: None,
            is_pobox: None,
            is_business: None,
        }
    }

    /// **Address Query**
    ///
    /// The partial address string entered by the user to autocomplete.
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// **Filter by Dataset**
    ///
    /// Comma-separated list of datasets to search within.
    ///
    /// Filters results to only include addresses from the specified datasets. Useful for keys with multiple overlapping datasets enabled (e.g. `paf` and `abp`).
    pub fn dataset(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::generated::models::Dataset>>,
    ) -> Self {
        self.dataset = Some(value.into_iter().map(Into::into).collect());
        self
    }

    /// **Context**
    ///
    /// Limits search results, typically within a country.
    pub fn context(mut self, value: impl Into<String>) -> Self {
        self.context = Some(value.into());
        self
    }

    /// **Limit**
    ///
    /// Specifies the maximum number of records to retrieve.
    ///
    /// By default the limit is 10. Requesting a larger result set adds latency. A value above 100 is reduced to 100 without an error.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// **Bias by Geolocation**
    ///
    /// Bias search to a geospatial circle determined by an origin and radius in metres. Max radius is `50000`.
    /// Uses the format bias_lonlat=\[longitude\],\[latitude\],\[radius in metres\].
    /// Only one geospatial bias may be provided.
    pub fn bias_lonlat(mut self, value: impl Into<String>) -> Self {
        self.bias_lonlat = Some(value.into());
        self
    }

    /// **Bias by Geolocation of IP**
    ///
    /// Biases search based on approximate geolocation of IP address.
    ///
    /// Set to `true` to enable.
    pub fn bias_ip(mut self, value: bool) -> Self {
        self.bias_ip = Some(value);
        self
    }

    /// **Filter by Bounding Box**
    ///
    /// Restrict search to a geospatial box determined by the "top-left" and "bottom-right" geolocations.
    ///
    /// Supply 4 comma separated values ordered `top_left_lon,top_left_lat,bottom_right_lon,bottom_right_lat`. The top-left longitude must be less than the bottom-right longitude, and the top-left latitude greater than the bottom-right latitude. A box which fails either check is ignored.
    ///
    /// Only one geospatial box can be provided.
    pub fn r#box(mut self, value: impl Into<String>) -> Self {
        self.r#box = Some(value.into());
        self
    }

    /// **Filter by Outward Code**
    ///
    /// Restrict result set to addresses with a matching outward code.
    ///
    /// The outward code is the first half of a postcode. E.g. the outward code for `SW1A 2AA` is `SW1A`.
    pub fn postcode_outward(mut self, value: impl Into<String>) -> Self {
        self.postcode_outward = Some(value.into());
        self
    }

    /// **Filter by postcode**
    /// Restrict result set to matching postcodes only.
    /// Can be combined with query to perform a postcode and building number or name search.
    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// **Filter by Postcode Area**
    ///
    /// Postcode area represents the first one or two non-numeric characters of a postcode. E.g. the postcode area of `SW1A 2AA` is `SW`.
    ///
    /// Can be combined with query to perform a postcode and building search.
    pub fn postcode_area(mut self, value: impl Into<String>) -> Self {
        self.postcode_area = Some(value.into());
        self
    }

    /// **Filter by Postcode Sector**
    ///
    /// Postcode sector is the outward code plus first numeric of the inward code. E.g. postcode sector of `SW1A 2AA` is `SW1A 2`
    pub fn postcode_sector(mut self, value: impl Into<String>) -> Self {
        self.postcode_sector = Some(value.into());
        self
    }

    /// **Filter by Town or City**
    ///
    /// Restrict addresses to matching town, city or other locality identifier.
    pub fn post_town(mut self, value: impl Into<String>) -> Self {
        self.post_town = Some(value.into());
        self
    }

    /// **Filter by UPRN**
    ///
    /// Does not accept comma separated terms. Only a single term is permitted.
    pub fn uprn(mut self, value: i64) -> Self {
        self.uprn = Some(value);
        self
    }

    /// **Filter by country**
    ///
    /// Filters by country name.
    ///
    /// In the GBR context, the country is never United Kingdom. It is England, Scotland, Wales, Northern Ireland, Jersey, Guernsey or Isle of Man.
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    /// **Filter by Postcode Type**
    ///
    /// Useful for separating organisational and residential addresses.
    pub fn postcode_type(mut self, value: impl Into<String>) -> Self {
        self.postcode_type = Some(value.into());
        self
    }

    /// **Filter by Organisation Indicator**
    ///
    /// Useful for separating organisational and residential addresses.
    pub fn su_organisation_indicator(mut self, value: impl Into<String>) -> Self {
        self.su_organisation_indicator = Some(value.into());
        self
    }

    /// **Bias by Outward Code**
    /// Boosts addresses with a matching outward code.
    /// The outward code is the first half of a postcode. For instance, the outward code of `SW1A 2AA` is `SW1A`.
    pub fn bias_postcode_outward(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_outward = Some(value.into());
        self
    }

    /// **Bias by postcode**
    /// Boost addresses which match postcode.
    /// Can be combined with query to perform a postcode and building number or name search.
    pub fn bias_postcode(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode = Some(value.into());
        self
    }

    /// **Bias by Postcode Area**
    ///
    /// Boosts if the first one or two non-numeric characters of a postcode match
    ///
    /// The postcode areas of SW1A 2AA and N1 6RT are SW and N respectively.
    pub fn bias_postcode_area(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_area = Some(value.into());
        self
    }

    /// **Bias by Postcode Sector**
    ///
    /// Boost postcode sector matches. The postcode sector comprises the outward code plus first numeric of the inward code.
    pub fn bias_postcode_sector(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_sector = Some(value.into());
        self
    }

    /// **Bias by Town or City**
    ///
    /// Biases results to matching town, city or other locality name.
    pub fn bias_post_town(mut self, value: impl Into<String>) -> Self {
        self.bias_post_town = Some(value.into());
        self
    }

    /// **Bias by Street**
    ///
    /// Bias by street or thoroughfare name.
    pub fn bias_thoroughfare(mut self, value: impl Into<String>) -> Self {
        self.bias_thoroughfare = Some(value.into());
        self
    }

    /// **Bias by Country**
    ///
    /// Possible values are England, Scotland, Wales, Northern Ireland, Jersey, Guernsey and Isle of Man.
    pub fn bias_country(mut self, value: impl Into<String>) -> Self {
        self.bias_country = Some(value.into());
        self
    }

    /// **Filter by postal code**
    ///
    /// Restrict results to addresses with a matching full postal code. Case, spaces and hyphens are ignored. For US addresses the full postal code is the nine digit ZIP+4 (`941021234`); filter on `postal_code_3` for a five digit ZIP.
    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// **Filter by postal code prefix**
    ///
    /// Restrict results to addresses whose postal code starts with the given segment. For US addresses this is the three digit ZIP prefix (sectional center), e.g. `941` for San Francisco.
    pub fn postal_code_2(mut self, value: impl Into<String>) -> Self {
        self.postal_code_2 = Some(value.into());
        self
    }

    /// **Filter by short postal code**
    ///
    /// Restrict results to addresses with a matching short postal code. For US addresses this is the five digit ZIP code.
    pub fn postal_code_3(mut self, value: impl Into<String>) -> Self {
        self.postal_code_3 = Some(value.into());
        self
    }

    /// **Filter by city**
    ///
    /// Restrict results to addresses in the named city, town or locality. Case, spaces and accents are ignored, so `San Francisco` and `sanfrancisco` match the same addresses.
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    /// **Filter by state**
    ///
    /// Restrict results to addresses in the named state, province or region, e.g. `California`. Case and spaces are ignored.
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// **Filter by state code**
    ///
    /// Restrict results to addresses with a matching state or region code, e.g. the two letter USPS state abbreviation `CA`. Case is ignored.
    pub fn state_code(mut self, value: impl Into<String>) -> Self {
        self.state_code = Some(value.into());
        self
    }

    /// **Bias by postal code**
    ///
    /// Boost addresses with a matching full postal code (nine digit ZIP+4 for US addresses). Unmatched addresses still appear, ranked lower.
    pub fn bias_postal_code(mut self, value: impl Into<String>) -> Self {
        self.bias_postal_code = Some(value.into());
        self
    }

    /// **Bias by postal code prefix**
    ///
    /// Boost addresses whose postal code starts with the given segment (three digit ZIP prefix for US addresses).
    pub fn bias_postal_code_2(mut self, value: impl Into<String>) -> Self {
        self.bias_postal_code_2 = Some(value.into());
        self
    }

    /// **Bias by short postal code**
    ///
    /// Boost addresses with a matching short postal code (five digit ZIP for US addresses).
    pub fn bias_postal_code_3(mut self, value: impl Into<String>) -> Self {
        self.bias_postal_code_3 = Some(value.into());
        self
    }

    /// **Bias by city**
    ///
    /// Boost addresses in the named city, town or locality. Case, spaces and accents are ignored.
    pub fn bias_city(mut self, value: impl Into<String>) -> Self {
        self.bias_city = Some(value.into());
        self
    }

    /// **Bias by state**
    ///
    /// Boost addresses in the named state, province or region.
    pub fn bias_state(mut self, value: impl Into<String>) -> Self {
        self.bias_state = Some(value.into());
        self
    }

    /// **Bias by state code**
    ///
    /// Boost addresses with a matching state or region code, e.g. `CA`.
    pub fn bias_state_code(mut self, value: impl Into<String>) -> Self {
        self.bias_state_code = Some(value.into());
        self
    }

    /// **Filter by PO Box**
    ///
    /// `true` restricts results to PO Box addresses; `false` excludes them. For US addresses this is derived from the USPS record type (`P`).
    pub fn is_pobox(mut self, value: bool) -> Self {
        self.is_pobox = Some(value);
        self
    }

    /// **Filter by business address**
    ///
    /// `true` restricts results to business addresses; `false` excludes them. For US addresses this is derived from the USPS record type (`F`, a firm record).
    pub fn is_business(mut self, value: bool) -> Self {
        self.is_business = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.query {
            query.push(("query", value));
        }
        if let Some(value) = self.dataset {
            query.push((
                "dataset",
                value
                    .iter()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }
        if let Some(value) = self.context {
            query.push(("context", value));
        }
        if let Some(value) = self.limit {
            query.push(("limit", value.to_string()));
        }
        if let Some(value) = self.bias_lonlat {
            query.push(("bias_lonlat", value));
        }
        if self.bias_ip == Some(true) {
            query.push(("bias_ip", "true".to_owned()));
        }
        if let Some(value) = self.r#box {
            query.push(("box", value));
        }
        if let Some(value) = self.postcode_outward {
            query.push(("postcode_outward", value));
        }
        if let Some(value) = self.postcode {
            query.push(("postcode", value));
        }
        if let Some(value) = self.postcode_area {
            query.push(("postcode_area", value));
        }
        if let Some(value) = self.postcode_sector {
            query.push(("postcode_sector", value));
        }
        if let Some(value) = self.post_town {
            query.push(("post_town", value));
        }
        if let Some(value) = self.uprn {
            query.push(("uprn", value.to_string()));
        }
        if let Some(value) = self.country {
            query.push(("country", value));
        }
        if let Some(value) = self.postcode_type {
            query.push(("postcode_type", value));
        }
        if let Some(value) = self.su_organisation_indicator {
            query.push(("su_organisation_indicator", value));
        }
        if let Some(value) = self.bias_postcode_outward {
            query.push(("bias_postcode_outward", value));
        }
        if let Some(value) = self.bias_postcode {
            query.push(("bias_postcode", value));
        }
        if let Some(value) = self.bias_postcode_area {
            query.push(("bias_postcode_area", value));
        }
        if let Some(value) = self.bias_postcode_sector {
            query.push(("bias_postcode_sector", value));
        }
        if let Some(value) = self.bias_post_town {
            query.push(("bias_post_town", value));
        }
        if let Some(value) = self.bias_thoroughfare {
            query.push(("bias_thoroughfare", value));
        }
        if let Some(value) = self.bias_country {
            query.push(("bias_country", value));
        }
        if let Some(value) = self.postal_code {
            query.push(("postal_code", value));
        }
        if let Some(value) = self.postal_code_2 {
            query.push(("postal_code_2", value));
        }
        if let Some(value) = self.postal_code_3 {
            query.push(("postal_code_3", value));
        }
        if let Some(value) = self.city {
            query.push(("city", value));
        }
        if let Some(value) = self.state {
            query.push(("state", value));
        }
        if let Some(value) = self.state_code {
            query.push(("state_code", value));
        }
        if let Some(value) = self.bias_postal_code {
            query.push(("bias_postal_code", value));
        }
        if let Some(value) = self.bias_postal_code_2 {
            query.push(("bias_postal_code_2", value));
        }
        if let Some(value) = self.bias_postal_code_3 {
            query.push(("bias_postal_code_3", value));
        }
        if let Some(value) = self.bias_city {
            query.push(("bias_city", value));
        }
        if let Some(value) = self.bias_state {
            query.push(("bias_state", value));
        }
        if let Some(value) = self.bias_state_code {
            query.push(("bias_state_code", value));
        }
        if let Some(value) = self.is_pobox {
            query.push(("is_pobox", value.to_string()));
        }
        if let Some(value) = self.is_business {
            query.push(("is_business", value.to_string()));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["autocomplete".to_owned(), "addresses".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::resolve_address`](crate::Client::resolve_address).
///
/// [`ResolveAddress::new`] takes the required values:
/// - `address`: **ID of address suggestion**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct ResolveAddress {
    address: String,
    tags: Option<String>,
    remove_organisation: Option<bool>,
}

impl ResolveAddress {
    /// A request with the required values.
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            tags: None,
            remove_organisation: None,
        }
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    /// **Remove Organisation**
    ///
    /// Removes organisation and department names from the address lines (`line_1`, `line_2`, ...). Remaining lines move up. Useful when delivering to people rather than businesses.
    ///
    /// Set to `true` to enable.
    ///
    /// `organisation_name`, `department_name` and the `native` record are unchanged. If removing the organisation and department would leave no address lines (e.g. `Asda PLC, London, SW1A 1AA`), they are kept and the lines are returned unchanged. Building and farm names (e.g. `hofname`, `adressetilleggsnavn`, `bdg_name`) are not removed.
    pub fn remove_organisation(mut self, value: bool) -> Self {
        self.remove_organisation = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }
        if self.remove_organisation == Some(true) {
            query.push(("remove_organisation", "true".to_owned()));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec![
                "autocomplete".to_owned(),
                "addresses".to_owned(),
                self.address,
                "gbr".to_owned(),
            ],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::addresses`](crate::Client::addresses).
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct Addresses {
    query: Option<String>,
    limit: Option<i64>,
    page: Option<i64>,
    filter: Option<String>,
    lon: Option<f64>,
    lat: Option<f64>,
    postcode_outward: Option<String>,
    postcode: Option<String>,
    postcode_area: Option<String>,
    postcode_sector: Option<String>,
    post_town: Option<String>,
    uprn: Option<i64>,
    country: Option<String>,
    postcode_type: Option<String>,
    su_organisation_indicator: Option<String>,
    r#box: Option<String>,
    bias_postcode_outward: Option<String>,
    bias_postcode: Option<String>,
    bias_postcode_area: Option<String>,
    bias_postcode_sector: Option<String>,
    bias_post_town: Option<String>,
    bias_thoroughfare: Option<String>,
    bias_country: Option<String>,
    bias_lonlat: Option<String>,
    tags: Option<String>,
    remove_organisation: Option<bool>,
    dataset: Option<Vec<crate::generated::models::Dataset>>,
}

impl Addresses {
    /// A request with no parameters set.
    pub fn new() -> Self {
        Self {
            query: None,
            limit: None,
            page: None,
            filter: None,
            lon: None,
            lat: None,
            postcode_outward: None,
            postcode: None,
            postcode_area: None,
            postcode_sector: None,
            post_town: None,
            uprn: None,
            country: None,
            postcode_type: None,
            su_organisation_indicator: None,
            r#box: None,
            bias_postcode_outward: None,
            bias_postcode: None,
            bias_postcode_area: None,
            bias_postcode_sector: None,
            bias_post_town: None,
            bias_thoroughfare: None,
            bias_country: None,
            bias_lonlat: None,
            tags: None,
            remove_organisation: None,
            dataset: None,
        }
    }

    /// Specifies the address to query.
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// **Limit**
    ///
    /// Specifies the maximum number of records to retrieve.
    ///
    /// By default the limit is 10. Requesting a larger result set adds latency. A value above 100 is reduced to 100 without an error.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// **Page**
    ///
    /// 0-indexed indicator of the page of results to receive. Virtually all postcode results are returned on page 0.
    ///
    /// A small number of Multiple Residence postcodes may need pagination (i.e. have more than 100 premises).
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// **Restrict Result Fields**
    ///
    /// Comma separated whitelist of address elements to return.
    ///
    /// E.g. `filter=line_1,line_2,line_3` returns only the `line_1`, `line_2` and `line_3` address elements in your response.
    pub fn filter(mut self, value: impl Into<String>) -> Self {
        self.filter = Some(value.into());
        self
    }

    /// **Longitude**
    ///
    /// Longitude query for reverse geocoding.
    ///
    /// A valid reverse geocode query also needs a latitude (lat=) query.
    pub fn lon(mut self, value: f64) -> Self {
        self.lon = Some(value);
        self
    }

    /// **Latitude**
    ///
    /// Latitude query for reverse geocoding.
    ///
    /// A valid reverse geocode query also needs a longitude (lon=) query.
    pub fn lat(mut self, value: f64) -> Self {
        self.lat = Some(value);
        self
    }

    /// **Filter by Outward Code**
    ///
    /// Restrict result set to addresses with a matching outward code.
    ///
    /// The outward code is the first half of a postcode. E.g. the outward code for `SW1A 2AA` is `SW1A`.
    pub fn postcode_outward(mut self, value: impl Into<String>) -> Self {
        self.postcode_outward = Some(value.into());
        self
    }

    /// **Filter by postcode**
    /// Restrict result set to matching postcodes only.
    /// Can be combined with query to perform a postcode and building number or name search.
    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// **Filter by Postcode Area**
    ///
    /// Postcode area represents the first one or two non-numeric characters of a postcode. E.g. the postcode area of `SW1A 2AA` is `SW`.
    ///
    /// Can be combined with query to perform a postcode and building search.
    pub fn postcode_area(mut self, value: impl Into<String>) -> Self {
        self.postcode_area = Some(value.into());
        self
    }

    /// **Filter by Postcode Sector**
    ///
    /// Postcode sector is the outward code plus first numeric of the inward code. E.g. postcode sector of `SW1A 2AA` is `SW1A 2`
    pub fn postcode_sector(mut self, value: impl Into<String>) -> Self {
        self.postcode_sector = Some(value.into());
        self
    }

    /// **Filter by Town or City**
    ///
    /// Restrict addresses to matching town, city or other locality identifier.
    pub fn post_town(mut self, value: impl Into<String>) -> Self {
        self.post_town = Some(value.into());
        self
    }

    /// **Filter by UPRN**
    ///
    /// Does not accept comma separated terms. Only a single term is permitted.
    pub fn uprn(mut self, value: i64) -> Self {
        self.uprn = Some(value);
        self
    }

    /// **Filter by country**
    ///
    /// Filters by country name.
    ///
    /// In the GBR context, the country is never United Kingdom. It is England, Scotland, Wales, Northern Ireland, Jersey, Guernsey or Isle of Man.
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    /// **Filter by Postcode Type**
    ///
    /// Useful for separating organisational and residential addresses.
    pub fn postcode_type(mut self, value: impl Into<String>) -> Self {
        self.postcode_type = Some(value.into());
        self
    }

    /// **Filter by Organisation Indicator**
    ///
    /// Useful for separating organisational and residential addresses.
    pub fn su_organisation_indicator(mut self, value: impl Into<String>) -> Self {
        self.su_organisation_indicator = Some(value.into());
        self
    }

    /// **Filter by Bounding Box**
    ///
    /// Restrict search to a geospatial box determined by the "top-left" and "bottom-right" geolocations.
    ///
    /// Supply 4 comma separated values ordered `top_left_lon,top_left_lat,bottom_right_lon,bottom_right_lat`. The top-left longitude must be less than the bottom-right longitude, and the top-left latitude greater than the bottom-right latitude. A box which fails either check is ignored.
    ///
    /// Only one geospatial box can be provided.
    pub fn r#box(mut self, value: impl Into<String>) -> Self {
        self.r#box = Some(value.into());
        self
    }

    /// **Bias by Outward Code**
    /// Boosts addresses with a matching outward code.
    /// The outward code is the first half of a postcode. For instance, the outward code of `SW1A 2AA` is `SW1A`.
    pub fn bias_postcode_outward(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_outward = Some(value.into());
        self
    }

    /// **Bias by postcode**
    /// Boost addresses which match postcode.
    /// Can be combined with query to perform a postcode and building number or name search.
    pub fn bias_postcode(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode = Some(value.into());
        self
    }

    /// **Bias by Postcode Area**
    ///
    /// Boosts if the first one or two non-numeric characters of a postcode match
    ///
    /// The postcode areas of SW1A 2AA and N1 6RT are SW and N respectively.
    pub fn bias_postcode_area(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_area = Some(value.into());
        self
    }

    /// **Bias by Postcode Sector**
    ///
    /// Boost postcode sector matches. The postcode sector comprises the outward code plus first numeric of the inward code.
    pub fn bias_postcode_sector(mut self, value: impl Into<String>) -> Self {
        self.bias_postcode_sector = Some(value.into());
        self
    }

    /// **Bias by Town or City**
    ///
    /// Biases results to matching town, city or other locality name.
    pub fn bias_post_town(mut self, value: impl Into<String>) -> Self {
        self.bias_post_town = Some(value.into());
        self
    }

    /// **Bias by Street**
    ///
    /// Bias by street or thoroughfare name.
    pub fn bias_thoroughfare(mut self, value: impl Into<String>) -> Self {
        self.bias_thoroughfare = Some(value.into());
        self
    }

    /// **Bias by Country**
    ///
    /// Possible values are England, Scotland, Wales, Northern Ireland, Jersey, Guernsey and Isle of Man.
    pub fn bias_country(mut self, value: impl Into<String>) -> Self {
        self.bias_country = Some(value.into());
        self
    }

    /// **Bias by Geolocation**
    ///
    /// Bias search to a geospatial circle determined by an origin and radius in metres. Max radius is `50000`.
    /// Uses the format bias_lonlat=\[longitude\],\[latitude\],\[radius in metres\].
    /// Only one geospatial bias may be provided.
    pub fn bias_lonlat(mut self, value: impl Into<String>) -> Self {
        self.bias_lonlat = Some(value.into());
        self
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    /// **Remove Organisation**
    ///
    /// Removes organisation and department names from the address lines (`line_1`, `line_2`, ...). Remaining lines move up. Useful when delivering to people rather than businesses.
    ///
    /// Set to `true` to enable.
    ///
    /// `organisation_name`, `department_name` and the `native` record are unchanged. If removing the organisation and department would leave no address lines (e.g. `Asda PLC, London, SW1A 1AA`), they are kept and the lines are returned unchanged. Building and farm names (e.g. `hofname`, `adressetilleggsnavn`, `bdg_name`) are not removed.
    pub fn remove_organisation(mut self, value: bool) -> Self {
        self.remove_organisation = Some(value);
        self
    }

    /// **Filter by Dataset**
    ///
    /// Comma-separated list of datasets to search within.
    ///
    /// Filters results to only include addresses from the specified datasets. Useful for keys with multiple overlapping datasets enabled (e.g. `paf` and `abp`).
    pub fn dataset(
        mut self,
        value: impl IntoIterator<Item = impl Into<crate::generated::models::Dataset>>,
    ) -> Self {
        self.dataset = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.query {
            query.push(("query", value));
        }
        if let Some(value) = self.limit {
            query.push(("limit", value.to_string()));
        }
        if let Some(value) = self.page {
            query.push(("page", value.to_string()));
        }
        if let Some(value) = self.filter {
            query.push(("filter", value));
        }
        if let Some(value) = self.lon {
            query.push(("lon", value.to_string()));
        }
        if let Some(value) = self.lat {
            query.push(("lat", value.to_string()));
        }
        if let Some(value) = self.postcode_outward {
            query.push(("postcode_outward", value));
        }
        if let Some(value) = self.postcode {
            query.push(("postcode", value));
        }
        if let Some(value) = self.postcode_area {
            query.push(("postcode_area", value));
        }
        if let Some(value) = self.postcode_sector {
            query.push(("postcode_sector", value));
        }
        if let Some(value) = self.post_town {
            query.push(("post_town", value));
        }
        if let Some(value) = self.uprn {
            query.push(("uprn", value.to_string()));
        }
        if let Some(value) = self.country {
            query.push(("country", value));
        }
        if let Some(value) = self.postcode_type {
            query.push(("postcode_type", value));
        }
        if let Some(value) = self.su_organisation_indicator {
            query.push(("su_organisation_indicator", value));
        }
        if let Some(value) = self.r#box {
            query.push(("box", value));
        }
        if let Some(value) = self.bias_postcode_outward {
            query.push(("bias_postcode_outward", value));
        }
        if let Some(value) = self.bias_postcode {
            query.push(("bias_postcode", value));
        }
        if let Some(value) = self.bias_postcode_area {
            query.push(("bias_postcode_area", value));
        }
        if let Some(value) = self.bias_postcode_sector {
            query.push(("bias_postcode_sector", value));
        }
        if let Some(value) = self.bias_post_town {
            query.push(("bias_post_town", value));
        }
        if let Some(value) = self.bias_thoroughfare {
            query.push(("bias_thoroughfare", value));
        }
        if let Some(value) = self.bias_country {
            query.push(("bias_country", value));
        }
        if let Some(value) = self.bias_lonlat {
            query.push(("bias_lonlat", value));
        }
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }
        if self.remove_organisation == Some(true) {
            query.push(("remove_organisation", "true".to_owned()));
        }
        if let Some(value) = self.dataset {
            query.push((
                "dataset",
                value
                    .iter()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["addresses".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::find_place`](crate::Client::find_place).
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct FindPlace {
    query: Option<String>,
    country_iso: Option<String>,
    bias_country_iso: Option<String>,
    bias_lonlat: Option<String>,
    bias_ip: Option<bool>,
}

impl FindPlace {
    /// A request with no parameters set.
    pub fn new() -> Self {
        Self {
            query: None,
            country_iso: None,
            bias_country_iso: None,
            bias_lonlat: None,
            bias_ip: None,
        }
    }

    /// Specifies the place to query. `q` is accepted as an alias.
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// **Filter by Country**
    ///
    /// Filter by country ISO code. Uses 3 letter country code (ISO 3166-1) standard.
    ///
    /// Filter by multiple countries with a comma separated list. E.g. `GBR,IRL`
    pub fn country_iso(mut self, value: impl Into<String>) -> Self {
        self.country_iso = Some(value.into());
        self
    }

    /// **Bias by country ISO code**
    /// Boost addresses in the given country, as a 3 letter ISO 3166-1 code.
    /// Bias by multiple countries with a comma-separated list, e.g. `GBR,IRL`.
    pub fn bias_country_iso(mut self, value: impl Into<String>) -> Self {
        self.bias_country_iso = Some(value.into());
        self
    }

    /// **Bias by Geolocation**
    ///
    /// Bias search to a geospatial circle determined by an origin and radius in metres. Max radius is `50000`.
    /// Uses the format bias_lonlat=\[longitude\],\[latitude\],\[radius in metres\].
    /// Only one geospatial bias may be provided.
    pub fn bias_lonlat(mut self, value: impl Into<String>) -> Self {
        self.bias_lonlat = Some(value.into());
        self
    }

    /// **Bias by Geolocation of IP**
    ///
    /// Biases search based on approximate geolocation of IP address.
    ///
    /// Set to `true` to enable.
    pub fn bias_ip(mut self, value: bool) -> Self {
        self.bias_ip = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.query {
            query.push(("query", value));
        }
        if let Some(value) = self.country_iso {
            query.push(("country_iso", value));
        }
        if let Some(value) = self.bias_country_iso {
            query.push(("bias_country_iso", value));
        }
        if let Some(value) = self.bias_lonlat {
            query.push(("bias_lonlat", value));
        }
        if self.bias_ip == Some(true) {
            query.push(("bias_ip", "true".to_owned()));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["places".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::resolve_place`](crate::Client::resolve_place).
///
/// [`ResolvePlace::new`] takes the required values:
/// - `place`: ID of place suggestion
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct ResolvePlace {
    place: String,
    tags: Option<String>,
}

impl ResolvePlace {
    /// A request with the required values.
    pub fn new(place: impl Into<String>) -> Self {
        Self {
            place: place.into(),
            tags: None,
        }
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["places".to_owned(), self.place],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::list_licensees`](crate::Client::list_licensees).
///
/// [`ListLicensees::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct ListLicensees {
    key: String,
    starting_after: Option<String>,
    limit: Option<i64>,
    query: Option<String>,
}

impl ListLicensees {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            starting_after: None,
            limit: None,
            query: None,
        }
    }

    /// ID of the licensee after which to list results. Pass the `id` of the last licensee on the previous page.
    pub fn starting_after(mut self, value: impl Into<String>) -> Self {
        self.starting_after = Some(value.into());
        self
    }

    /// **Limit**
    ///
    /// Specifies the maximum number of records to retrieve.
    ///
    /// By default the limit is 10. Requesting a larger result set adds latency. A value above 100 is reduced to 100 without an error.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Filter results by licensee name. `q` is accepted as an alias.
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        if let Some(value) = self.starting_after {
            query.push(("starting_after", value));
        }
        if let Some(value) = self.limit {
            query.push(("limit", value.to_string()));
        }
        if let Some(value) = self.query {
            query.push(("query", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key, "licensees".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::create_licensee`](crate::Client::create_licensee).
///
/// [`CreateLicensee::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct CreateLicensee {
    key: String,
    name: Option<String>,
    address: Option<String>,
    postcode: Option<String>,
    whitelist: Option<Vec<String>>,
    daily: Option<CreateLicenseeDaily>,
}

impl CreateLicensee {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: None,
            address: None,
            postcode: None,
            whitelist: None,
            daily: None,
        }
    }

    /// Licensee individual or organisation name
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Licensee's first, second and third line address as well as post town concatenated by commas
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    /// Licensee's postcode
    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// A list of allowed URLs. An empty list disables the check.
    ///
    /// A request is allowed when its `Origin` or `Referer` header matches an entry. Use one of these formats:
    ///
    /// - `https://www.example.com` allows one site. Scheme and host must match
    /// - `*.example.com` allows the domain and all its subdomains
    pub fn whitelist(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.whitelist = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn daily(mut self, value: CreateLicenseeDaily) -> Self {
        self.daily = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.name {
            body.insert("name".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.address {
            body.insert("address".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.postcode {
            body.insert("postcode".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.whitelist {
            body.insert("whitelist".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.daily {
            body.insert("daily".to_owned(), value.into_json());
        }
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec!["keys".to_owned(), self.key, "licensees".to_owned()],
            query: Vec::new(),
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The `daily` object of [`CreateLicensee`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct CreateLicenseeDaily {
    limit: Option<Option<i64>>,
}

impl CreateLicenseeDaily {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// The maximum number of lookups this licensee can perform in a day. `null` indicates the limit is not active
    ///
    /// Pass `None` to send `null`.
    pub fn limit(mut self, value: Option<i64>) -> Self {
        self.limit = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.limit {
            body.insert(
                "limit".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        serde_json::Value::Object(body)
    }
}

/// The request for [`Client::retrieve_licensee`](crate::Client::retrieve_licensee).
///
/// [`RetrieveLicensee::new`] takes the required values:
/// - `key`: **API Key**
/// - `licensee`: **Licensee Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct RetrieveLicensee {
    key: String,
    licensee: String,
}

impl RetrieveLicensee {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, licensee: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            licensee: licensee.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec![
                "keys".to_owned(),
                self.key,
                "licensees".to_owned(),
                self.licensee,
            ],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::delete_licensee`](crate::Client::delete_licensee).
///
/// [`DeleteLicensee::new`] takes the required values:
/// - `key`: **API Key**
/// - `licensee`: **Licensee Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct DeleteLicensee {
    key: String,
    licensee: String,
}

impl DeleteLicensee {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, licensee: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            licensee: licensee.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::DELETE,
            path: vec![
                "keys".to_owned(),
                self.key,
                "licensees".to_owned(),
                self.licensee,
            ],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::update_licensee`](crate::Client::update_licensee).
///
/// [`UpdateLicensee::new`] takes the required values:
/// - `key`: **API Key**
/// - `licensee`: **Licensee Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct UpdateLicensee {
    key: String,
    licensee: String,
    name: Option<String>,
    address: Option<String>,
    postcode: Option<String>,
    whitelist: Option<Vec<String>>,
    daily: Option<UpdateLicenseeDaily>,
}

impl UpdateLicensee {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, licensee: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            licensee: licensee.into(),
            name: None,
            address: None,
            postcode: None,
            whitelist: None,
            daily: None,
        }
    }

    /// Licensee individual or organisation name
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Licensee's first, second and third line address as well as post town concatenated by commas
    pub fn address(mut self, value: impl Into<String>) -> Self {
        self.address = Some(value.into());
        self
    }

    /// Licensee's postcode
    pub fn postcode(mut self, value: impl Into<String>) -> Self {
        self.postcode = Some(value.into());
        self
    }

    /// A list of allowed URLs. An empty list disables the check.
    ///
    /// A request is allowed when its `Origin` or `Referer` header matches an entry. Use one of these formats:
    ///
    /// - `https://www.example.com` allows one site. Scheme and host must match
    /// - `*.example.com` allows the domain and all its subdomains
    pub fn whitelist(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.whitelist = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn daily(mut self, value: UpdateLicenseeDaily) -> Self {
        self.daily = Some(value);
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.name {
            body.insert("name".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.address {
            body.insert("address".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.postcode {
            body.insert("postcode".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.whitelist {
            body.insert("whitelist".to_owned(), serde_json::Value::from(value));
        }
        if let Some(value) = self.daily {
            body.insert("daily".to_owned(), value.into_json());
        }
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec![
                "keys".to_owned(),
                self.key,
                "licensees".to_owned(),
                self.licensee,
            ],
            query: Vec::new(),
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The `daily` object of [`UpdateLicensee`]. Fields left unset are not sent.
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
#[must_use]
pub struct UpdateLicenseeDaily {
    limit: Option<Option<i64>>,
}

impl UpdateLicenseeDaily {
    /// An object with no fields set.
    pub fn new() -> Self {
        Self::default()
    }

    /// The maximum number of lookups this licensee can perform in a day. `null` indicates the limit is not active
    ///
    /// Pass `None` to send `null`.
    pub fn limit(mut self, value: Option<i64>) -> Self {
        self.limit = Some(value);
        self
    }

    pub(crate) fn into_json(self) -> serde_json::Value {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.limit {
            body.insert(
                "limit".to_owned(),
                value.map_or(serde_json::Value::Null, serde_json::Value::from),
            );
        }
        serde_json::Value::Object(body)
    }
}

/// The request for [`Client::regenerate_licensee_key`](crate::Client::regenerate_licensee_key).
///
/// [`RegenerateLicenseeKey::new`] takes the required values:
/// - `key`: **API Key**
/// - `licensee`: **Licensee Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct RegenerateLicenseeKey {
    key: String,
    licensee: String,
}

impl RegenerateLicenseeKey {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, licensee: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            licensee: licensee.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec![
                "keys".to_owned(),
                self.key,
                "licensees".to_owned(),
                self.licensee,
                "regenerate-key".to_owned(),
            ],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::list_configs`](crate::Client::list_configs).
///
/// [`ListConfigs::new`] takes the required values:
/// - `key`: **API Key**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct ListConfigs {
    key: String,
}

impl ListConfigs {
    /// A request with the required values.
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["keys".to_owned(), self.key, "configs".to_owned()],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::create_config`](crate::Client::create_config).
///
/// [`CreateConfig::new`] takes the required values:
/// - `key`: **API Key**
/// - `name`: A unique name to identify the configuration payload
/// - `payload`: A serialised payload of up to `65536` characters
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct CreateConfig {
    key: String,
    name: String,
    payload: String,
}

impl CreateConfig {
    /// A request with the required values.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        payload: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            payload: payload.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut body = serde_json::Map::new();
        body.insert("name".to_owned(), serde_json::Value::from(self.name));
        body.insert("payload".to_owned(), serde_json::Value::from(self.payload));
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec!["keys".to_owned(), self.key, "configs".to_owned()],
            query: Vec::new(),
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::retrieve_config`](crate::Client::retrieve_config).
///
/// [`RetrieveConfig::new`] takes the required values:
/// - `key`: **API Key**
/// - `config`: **Configuration Name**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct RetrieveConfig {
    key: String,
    config: String,
}

impl RetrieveConfig {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, config: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            config: config.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec![
                "keys".to_owned(),
                self.key,
                "configs".to_owned(),
                self.config,
            ],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::None,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::delete_config`](crate::Client::delete_config).
///
/// [`DeleteConfig::new`] takes the required values:
/// - `key`: **API Key**
/// - `config`: **Configuration Name**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct DeleteConfig {
    key: String,
    config: String,
}

impl DeleteConfig {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, config: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            config: config.into(),
        }
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        crate::runtime::Request {
            method: reqwest::Method::DELETE,
            path: vec![
                "keys".to_owned(),
                self.key,
                "configs".to_owned(),
                self.config,
            ],
            query: Vec::new(),
            body: None,
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::update_config`](crate::Client::update_config).
///
/// [`UpdateConfig::new`] takes the required values:
/// - `key`: **API Key**
/// - `config`: **Configuration Name**
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct UpdateConfig {
    key: String,
    config: String,
    payload: Option<String>,
}

impl UpdateConfig {
    /// A request with the required values.
    pub fn new(key: impl Into<String>, config: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            config: config.into(),
            payload: None,
        }
    }

    /// A serialised payload of up to `65536` characters
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut body = serde_json::Map::new();
        if let Some(value) = self.payload {
            body.insert("payload".to_owned(), serde_json::Value::from(value));
        }
        crate::runtime::Request {
            method: reqwest::Method::POST,
            path: vec![
                "keys".to_owned(),
                self.key,
                "configs".to_owned(),
                self.config,
            ],
            query: Vec::new(),
            body: Some(serde_json::Value::Object(body)),
            auth: crate::runtime::Auth::ManagementKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::email_validation`](crate::Client::email_validation).
///
/// [`EmailValidation::new`] takes the required values:
/// - `query`: Specifies the email address to validate
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct EmailValidation {
    query: String,
    tags: Option<String>,
}

impl EmailValidation {
    /// A request with the required values.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            tags: None,
        }
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        query.push(("query", self.query));
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["emails".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}

/// The request for [`Client::phone_number_validation`](crate::Client::phone_number_validation).
///
/// [`PhoneNumberValidation::new`] takes the required values:
/// - `query`: Specifies the phone number to validate. Phone number must include a country code in an acceptable format. For instance, UK phone numbers should be prefixed with `+44`, `44` or `0044`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct PhoneNumberValidation {
    query: String,
    current_carrier: Option<bool>,
    tags: Option<String>,
}

impl PhoneNumberValidation {
    /// A request with the required values.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            current_carrier: None,
            tags: None,
        }
    }

    /// When set to `true`, the API retrieves and populates the current network of the phone number.
    ///
    /// This operation can be slow, depending on the network and local conditions.
    pub fn current_carrier(mut self, value: bool) -> Self {
        self.current_carrier = Some(value);
        self
    }

    /// **Tags**
    ///
    /// A comma separated list of tags to query over.
    ///
    /// Useful if you want to specify the circumstances in which the request was made.
    ///
    /// If you specify multiple tags, the response comprises only requests that satisfy all of them. Searching `"foo,bar"` queries only requests tagged both `"foo"` and `"bar"`.
    pub fn tags(mut self, value: impl Into<String>) -> Self {
        self.tags = Some(value.into());
        self
    }

    pub(crate) fn into_request(self) -> crate::runtime::Request {
        let mut query = Vec::new();
        query.push(("query", self.query));
        if self.current_carrier == Some(true) {
            query.push(("current_carrier", "true".to_owned()));
        }
        if let Some(value) = self.tags {
            query.push(("tags", value));
        }

        crate::runtime::Request {
            method: reqwest::Method::GET,
            path: vec!["phone_numbers".to_owned()],
            query,
            body: None,
            auth: crate::runtime::Auth::ApiKey,
            accept: "application/json",
        }
    }
}
