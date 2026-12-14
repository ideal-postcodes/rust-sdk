// Generated from the OpenAPI spec. Do not edit.

/// Indicates which datasets are available and added by default to the address responses
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ApiKeyDatasets {
    /// UK Main Address File (Postcode Address File)
    ///
    /// Always sent by the API.
    pub paf: Option<bool>,
    /// UK Property Alias dataset
    ///
    /// Always sent by the API.
    pub pafa: Option<bool>,
    /// UK Welsh Language Dataset
    ///
    /// Always sent by the API.
    pub pafw: Option<bool>,
    /// UK Multiple Residence Dataset
    ///
    /// Always sent by the API.
    pub mr: Option<bool>,
    /// UK Not Yet Built Dataset
    ///
    /// Always sent by the API.
    pub nyb: Option<bool>,
    /// UK AddressBase dataset
    ///
    /// Always sent by the API.
    pub ab: Option<bool>,
    /// UK AddressBase Premium dataset
    pub abp: Option<bool>,
    /// Northern Ireland Pointer Dataset
    ///
    /// Always sent by the API.
    pub nip: Option<bool>,
    /// US Address Dataset
    ///
    /// Always sent by the API.
    pub usps: Option<bool>,
    /// Republic of Ireland: Eircode Address Database
    ///
    /// Always sent by the API.
    pub ecad: Option<bool>,
    /// Republic of Ireland: Eircode Address File
    ///
    /// Always sent by the API.
    pub ecaf: Option<bool>,
    /// Australia: Geocoded National Address File
    ///
    /// Always sent by the API.
    pub gnaf: Option<bool>,
    /// Asia Pacific Address File
    ///
    /// Always sent by the API.
    pub hereap: Option<bool>,
    /// Hong Kong Address File
    ///
    /// Always sent by the API.
    pub herehk: Option<bool>,
    /// India Address File
    ///
    /// Always sent by the API.
    pub herei: Option<bool>,
    /// Macau Address File
    ///
    /// Always sent by the API.
    pub herem: Option<bool>,
    /// Middle East and Africa Address File
    ///
    /// Always sent by the API.
    pub heremea: Option<bool>,
    /// Middle East and Africa Standalone Intermediate Maps Address File
    ///
    /// Always sent by the API.
    pub heremeas: Option<bool>,
    /// North America Address File
    ///
    /// Always sent by the API.
    pub herena: Option<bool>,
    /// Oceania Address File
    ///
    /// Always sent by the API.
    pub hereo: Option<bool>,
    /// South America Address File
    ///
    /// Always sent by the API.
    pub heresa: Option<bool>,
    /// Taiwan Address File
    ///
    /// Always sent by the API.
    pub heret: Option<bool>,
    /// Eastern Europe Address File
    ///
    /// Always sent by the API.
    pub hereee: Option<bool>,
    /// Western Europe Address File
    ///
    /// Always sent by the API.
    pub herewe: Option<bool>,
    /// Phone validation is enabled
    ///
    /// Always sent by the API.
    pub phone: Option<bool>,
    /// Email validation is enabled
    ///
    /// Always sent by the API.
    pub email: Option<bool>,
    /// Netherlands: Kadaster BAG 2.0 Address File
    ///
    /// Always sent by the API.
    pub kadaster: Option<bool>,
    /// Norway: Kartverket Address File
    ///
    /// Always sent by the API.
    pub kartverket: Option<bool>,
    /// South Korea: MOIS Address File
    ///
    /// Always sent by the API.
    pub mois: Option<bool>,
    /// Denmark: Danmarks Adresseregister (DAR)
    ///
    /// Always sent by the API.
    pub sdfi: Option<bool>,
    /// Canada: Statistics Canada National Address Register
    ///
    /// Always sent by the API.
    pub cannar: Option<bool>,
    /// Belgium: FOD BOSA Address File
    ///
    /// Always sent by the API.
    pub fodbosa: Option<bool>,
    /// Japan: UPU Address File
    ///
    /// Always sent by the API.
    pub upujp: Option<bool>,
    /// Austria: BEV Address File
    ///
    /// Always sent by the API.
    pub bev: Option<bool>,
    /// France: BAN (Base Adresse Nationale)
    ///
    /// Always sent by the API.
    pub ban: Option<bool>,
    /// Switzerland and Liechtenstein: Swisstopo Address File
    ///
    /// Always sent by the API.
    pub swt: Option<bool>,
    /// UK GBR Cleanse
    ///
    /// Always sent by the API.
    pub gbrcleanse: Option<bool>,
    /// US CASS Cleanse
    ///
    /// Always sent by the API.
    pub uspscleanse: Option<bool>,
    /// Canada: address validation against Canada Post data
    ///
    /// Always sent by the API.
    pub serp: Option<bool>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for ApiKeyDatasets {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            paf: crate::runtime::take(&mut m, "paf"),
            pafa: crate::runtime::take(&mut m, "pafa"),
            pafw: crate::runtime::take(&mut m, "pafw"),
            mr: crate::runtime::take(&mut m, "mr"),
            nyb: crate::runtime::take(&mut m, "nyb"),
            ab: crate::runtime::take(&mut m, "ab"),
            abp: crate::runtime::take(&mut m, "abp"),
            nip: crate::runtime::take(&mut m, "nip"),
            usps: crate::runtime::take(&mut m, "usps"),
            ecad: crate::runtime::take(&mut m, "ecad"),
            ecaf: crate::runtime::take(&mut m, "ecaf"),
            gnaf: crate::runtime::take(&mut m, "gnaf"),
            hereap: crate::runtime::take(&mut m, "hereap"),
            herehk: crate::runtime::take(&mut m, "herehk"),
            herei: crate::runtime::take(&mut m, "herei"),
            herem: crate::runtime::take(&mut m, "herem"),
            heremea: crate::runtime::take(&mut m, "heremea"),
            heremeas: crate::runtime::take(&mut m, "heremeas"),
            herena: crate::runtime::take(&mut m, "herena"),
            hereo: crate::runtime::take(&mut m, "hereo"),
            heresa: crate::runtime::take(&mut m, "heresa"),
            heret: crate::runtime::take(&mut m, "heret"),
            hereee: crate::runtime::take(&mut m, "hereee"),
            herewe: crate::runtime::take(&mut m, "herewe"),
            phone: crate::runtime::take(&mut m, "phone"),
            email: crate::runtime::take(&mut m, "email"),
            kadaster: crate::runtime::take(&mut m, "kadaster"),
            kartverket: crate::runtime::take(&mut m, "kartverket"),
            mois: crate::runtime::take(&mut m, "mois"),
            sdfi: crate::runtime::take(&mut m, "sdfi"),
            cannar: crate::runtime::take(&mut m, "cannar"),
            fodbosa: crate::runtime::take(&mut m, "fodbosa"),
            upujp: crate::runtime::take(&mut m, "upujp"),
            bev: crate::runtime::take(&mut m, "bev"),
            ban: crate::runtime::take(&mut m, "ban"),
            swt: crate::runtime::take(&mut m, "swt"),
            gbrcleanse: crate::runtime::take(&mut m, "gbrcleanse"),
            uspscleanse: crate::runtime::take(&mut m, "uspscleanse"),
            serp: crate::runtime::take(&mut m, "serp"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "paf", &self.paf);
        crate::runtime::put(&mut m, "pafa", &self.pafa);
        crate::runtime::put(&mut m, "pafw", &self.pafw);
        crate::runtime::put(&mut m, "mr", &self.mr);
        crate::runtime::put(&mut m, "nyb", &self.nyb);
        crate::runtime::put(&mut m, "ab", &self.ab);
        crate::runtime::put(&mut m, "abp", &self.abp);
        crate::runtime::put(&mut m, "nip", &self.nip);
        crate::runtime::put(&mut m, "usps", &self.usps);
        crate::runtime::put(&mut m, "ecad", &self.ecad);
        crate::runtime::put(&mut m, "ecaf", &self.ecaf);
        crate::runtime::put(&mut m, "gnaf", &self.gnaf);
        crate::runtime::put(&mut m, "hereap", &self.hereap);
        crate::runtime::put(&mut m, "herehk", &self.herehk);
        crate::runtime::put(&mut m, "herei", &self.herei);
        crate::runtime::put(&mut m, "herem", &self.herem);
        crate::runtime::put(&mut m, "heremea", &self.heremea);
        crate::runtime::put(&mut m, "heremeas", &self.heremeas);
        crate::runtime::put(&mut m, "herena", &self.herena);
        crate::runtime::put(&mut m, "hereo", &self.hereo);
        crate::runtime::put(&mut m, "heresa", &self.heresa);
        crate::runtime::put(&mut m, "heret", &self.heret);
        crate::runtime::put(&mut m, "hereee", &self.hereee);
        crate::runtime::put(&mut m, "herewe", &self.herewe);
        crate::runtime::put(&mut m, "phone", &self.phone);
        crate::runtime::put(&mut m, "email", &self.email);
        crate::runtime::put(&mut m, "kadaster", &self.kadaster);
        crate::runtime::put(&mut m, "kartverket", &self.kartverket);
        crate::runtime::put(&mut m, "mois", &self.mois);
        crate::runtime::put(&mut m, "sdfi", &self.sdfi);
        crate::runtime::put(&mut m, "cannar", &self.cannar);
        crate::runtime::put(&mut m, "fodbosa", &self.fodbosa);
        crate::runtime::put(&mut m, "upujp", &self.upujp);
        crate::runtime::put(&mut m, "bev", &self.bev);
        crate::runtime::put(&mut m, "ban", &self.ban);
        crate::runtime::put(&mut m, "swt", &self.swt);
        crate::runtime::put(&mut m, "gbrcleanse", &self.gbrcleanse);
        crate::runtime::put(&mut m, "uspscleanse", &self.uspscleanse);
        crate::runtime::put(&mut m, "serp", &self.serp);
        m
    }
}

crate::runtime::object_serde!(ApiKeyDatasets);
