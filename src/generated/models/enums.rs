// Generated from the OpenAPI spec. Do not edit.

/// A value of `base_alternate_code`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BaseAlternateCode {
    /// ""
    Empty,
    /// "A"
    A,
    /// "B"
    B,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl BaseAlternateCode {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::A => "A",
            Self::B => "B",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for BaseAlternateCode {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "A" => Self::A,
            "B" => Self::B,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for BaseAlternateCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(BaseAlternateCode);

/// A value of `building_use`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BuildingUse {
    /// ""
    Empty,
    /// "B"
    B,
    /// "C"
    C,
    /// "R"
    R,
    /// "U"
    U,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl BuildingUse {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::B => "B",
            Self::C => "C",
            Self::R => "R",
            Self::U => "U",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for BuildingUse {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "B" => Self::B,
            "C" => Self::C,
            "R" => Self::R,
            "U" => Self::U,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for BuildingUse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(BuildingUse);

/// A value of `change_code`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChangeCode {
    /// "D"
    D,
    /// "I"
    I,
    /// "U"
    U,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl ChangeCode {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::D => "D",
            Self::I => "I",
            Self::U => "U",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for ChangeCode {
    fn from(value: &str) -> Self {
        match value {
            "D" => Self::D,
            "I" => Self::I,
            "U" => Self::U,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for ChangeCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(ChangeCode);

/// A value of `city_state_name_facility_code`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CityStateNameFacilityCode {
    /// ""
    Empty,
    /// "B"
    B,
    /// "C"
    C,
    /// "N"
    N,
    /// "P"
    P,
    /// "S"
    S,
    /// "U"
    U,
    /// "Y"
    Y,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl CityStateNameFacilityCode {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::B => "B",
            Self::C => "C",
            Self::N => "N",
            Self::P => "P",
            Self::S => "S",
            Self::U => "U",
            Self::Y => "Y",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for CityStateNameFacilityCode {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "B" => Self::B,
            "C" => Self::C,
            "N" => Self::N,
            "P" => Self::P,
            "S" => Self::S,
            "U" => Self::U,
            "Y" => Self::Y,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for CityStateNameFacilityCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(CityStateNameFacilityCode);

/// A value of `codes`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Codes {
    /// "municipality_changed"
    MunicipalityChanged,
    /// "postal_code_assigned"
    PostalCodeAssigned,
    /// "postal_code_corrected"
    PostalCodeCorrected,
    /// "province_changed"
    ProvinceChanged,
    /// "street_corrected"
    StreetCorrected,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Codes {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::MunicipalityChanged => "municipality_changed",
            Self::PostalCodeAssigned => "postal_code_assigned",
            Self::PostalCodeCorrected => "postal_code_corrected",
            Self::ProvinceChanged => "province_changed",
            Self::StreetCorrected => "street_corrected",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Codes {
    fn from(value: &str) -> Self {
        match value {
            "municipality_changed" => Self::MunicipalityChanged,
            "postal_code_assigned" => Self::PostalCodeAssigned,
            "postal_code_corrected" => Self::PostalCodeCorrected,
            "province_changed" => Self::ProvinceChanged,
            "street_corrected" => Self::StreetCorrected,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Codes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Codes);

/// A value of `country`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Country {
    /// "Afghanistan"
    Afghanistan,
    /// "Albania"
    Albania,
    /// "Algeria"
    Algeria,
    /// "American Samoa"
    AmericanSamoa,
    /// "Andorra"
    Andorra,
    /// "Angola"
    Angola,
    /// "Anguilla"
    Anguilla,
    /// "Antigua and Barbuda"
    AntiguaAndBarbuda,
    /// "Argentina"
    Argentina,
    /// "Armenia"
    Armenia,
    /// "Aruba"
    Aruba,
    /// "Australia"
    Australia,
    /// "Austria"
    Austria,
    /// "Azerbaijan"
    Azerbaijan,
    /// "Bahamas"
    Bahamas,
    /// "Bahrain"
    Bahrain,
    /// "Bangladesh"
    Bangladesh,
    /// "Barbados"
    Barbados,
    /// "Belarus"
    Belarus,
    /// "Belgium"
    Belgium,
    /// "Belize"
    Belize,
    /// "Benin"
    Benin,
    /// "Bermuda"
    Bermuda,
    /// "Bhutan"
    Bhutan,
    /// "Bolivia"
    Bolivia,
    /// "Bonaire, Sint Eustatius and Saba"
    BonaireSintEustatiusAndSaba,
    /// "Bosnia and Herzegovina"
    BosniaAndHerzegovina,
    /// "Botswana"
    Botswana,
    /// "Brazil"
    Brazil,
    /// "British Indian Ocean Territory"
    BritishIndianOceanTerritory,
    /// "British Virgin Islands"
    BritishVirginIslands,
    /// "Brunei Darussalam"
    BruneiDarussalam,
    /// "Bulgaria"
    Bulgaria,
    /// "Burkina Faso"
    BurkinaFaso,
    /// "Burundi"
    Burundi,
    /// "Cambodia"
    Cambodia,
    /// "Cameroon"
    Cameroon,
    /// "Canada"
    Canada,
    /// "Cape Verde"
    CapeVerde,
    /// "Cayman Islands"
    CaymanIslands,
    /// "Central African Republic"
    CentralAfricanRepublic,
    /// "Chad"
    Chad,
    /// "Channel Islands"
    ChannelIslands,
    /// "Chile"
    Chile,
    /// "China"
    China,
    /// "Christmas Island"
    ChristmasIsland,
    /// "Cocos (Keeling) Islands"
    CocosKeelingIslands,
    /// "Colombia"
    Colombia,
    /// "Comoros"
    Comoros,
    /// "Cook Islands"
    CookIslands,
    /// "Costa Rica"
    CostaRica,
    /// "Croatia"
    Croatia,
    /// "Cuba"
    Cuba,
    /// "Curaçao"
    Curaçao,
    /// "Cyprus"
    Cyprus,
    /// "Czech Republic"
    CzechRepublic,
    /// "Côte d'Ivoire"
    CôteDIvoire,
    /// "Democratic Republic of the Congo"
    DemocraticRepublicOfTheCongo,
    /// "Denmark"
    Denmark,
    /// "Djibouti"
    Djibouti,
    /// "Dominica"
    Dominica,
    /// "Dominican Republic"
    DominicanRepublic,
    /// "Ecuador"
    Ecuador,
    /// "Egypt"
    Egypt,
    /// "El Salvador"
    ElSalvador,
    /// "England"
    England,
    /// "Equatorial Guinea"
    EquatorialGuinea,
    /// "Eritrea"
    Eritrea,
    /// "Estonia"
    Estonia,
    /// "Eswatini"
    Eswatini,
    /// "Ethiopia"
    Ethiopia,
    /// "Falkland Islands (Malvinas)"
    FalklandIslandsMalvinas,
    /// "Faroe Islands"
    FaroeIslands,
    /// "Federated States of Micronesia"
    FederatedStatesOfMicronesia,
    /// "Fiji"
    Fiji,
    /// "Finland"
    Finland,
    /// "France"
    France,
    /// "French Guiana"
    FrenchGuiana,
    /// "French Polynesia"
    FrenchPolynesia,
    /// "Gabon"
    Gabon,
    /// "Gambia"
    Gambia,
    /// "Georgia"
    Georgia,
    /// "Germany"
    Germany,
    /// "Ghana"
    Ghana,
    /// "Gibraltar"
    Gibraltar,
    /// "Greece"
    Greece,
    /// "Greenland"
    Greenland,
    /// "Grenada"
    Grenada,
    /// "Guadeloupe"
    Guadeloupe,
    /// "Guam"
    Guam,
    /// "Guatemala"
    Guatemala,
    /// "Guernsey"
    Guernsey,
    /// "Guinea"
    Guinea,
    /// "Guinea-Bissau"
    GuineaBissau,
    /// "Guyana"
    Guyana,
    /// "Haiti"
    Haiti,
    /// "Honduras"
    Honduras,
    /// "Hong Kong"
    HongKong,
    /// "Hungary"
    Hungary,
    /// "Iceland"
    Iceland,
    /// "India"
    India,
    /// "Indonesia"
    Indonesia,
    /// "Iran"
    Iran,
    /// "Iraq"
    Iraq,
    /// "Ireland"
    Ireland,
    /// "Isle of Man"
    IsleOfMan,
    /// "Israel"
    Israel,
    /// "Italy"
    Italy,
    /// "Jamaica"
    Jamaica,
    /// "Japan"
    Japan,
    /// "Jersey"
    Jersey,
    /// "Jordan"
    Jordan,
    /// "Kazakhstan"
    Kazakhstan,
    /// "Kenya"
    Kenya,
    /// "Kiribati"
    Kiribati,
    /// "Kosovo"
    Kosovo,
    /// "Kuwait"
    Kuwait,
    /// "Kyrgyzstan"
    Kyrgyzstan,
    /// "Laos"
    Laos,
    /// "Latvia"
    Latvia,
    /// "Lebanon"
    Lebanon,
    /// "Lesotho"
    Lesotho,
    /// "Liberia"
    Liberia,
    /// "Libya"
    Libya,
    /// "Liechtenstein"
    Liechtenstein,
    /// "Lithuania"
    Lithuania,
    /// "Luxembourg"
    Luxembourg,
    /// "Macau"
    Macau,
    /// "Madagascar"
    Madagascar,
    /// "Malawi"
    Malawi,
    /// "Malaysia"
    Malaysia,
    /// "Maldives"
    Maldives,
    /// "Mali"
    Mali,
    /// "Malta"
    Malta,
    /// "Marshall Islands"
    MarshallIslands,
    /// "Martinique"
    Martinique,
    /// "Mauritania"
    Mauritania,
    /// "Mauritius"
    Mauritius,
    /// "Mayotte"
    Mayotte,
    /// "Mexico"
    Mexico,
    /// "Moldova"
    Moldova,
    /// "Monaco"
    Monaco,
    /// "Mongolia"
    Mongolia,
    /// "Montenegro"
    Montenegro,
    /// "Montserrat"
    Montserrat,
    /// "Morocco"
    Morocco,
    /// "Mozambique"
    Mozambique,
    /// "Myanmar"
    Myanmar,
    /// "Namibia"
    Namibia,
    /// "Nauru"
    Nauru,
    /// "Nepal"
    Nepal,
    /// "Netherlands"
    Netherlands,
    /// "New Caledonia"
    NewCaledonia,
    /// "New Zealand"
    NewZealand,
    /// "Nicaragua"
    Nicaragua,
    /// "Niger"
    Niger,
    /// "Nigeria"
    Nigeria,
    /// "Niue"
    Niue,
    /// "Norfolk Island"
    NorfolkIsland,
    /// "North Korea"
    NorthKorea,
    /// "North Macedonia"
    NorthMacedonia,
    /// "Northern Ireland"
    NorthernIreland,
    /// "Northern Mariana Islands"
    NorthernMarianaIslands,
    /// "Norway"
    Norway,
    /// "Oman"
    Oman,
    /// "Pakistan"
    Pakistan,
    /// "Palau"
    Palau,
    /// "Panama"
    Panama,
    /// "Papua New Guinea"
    PapuaNewGuinea,
    /// "Paraguay"
    Paraguay,
    /// "Peru"
    Peru,
    /// "Philippines"
    Philippines,
    /// "Pitcairn Islands"
    PitcairnIslands,
    /// "Poland"
    Poland,
    /// "Portugal"
    Portugal,
    /// "Puerto Rico"
    PuertoRico,
    /// "Qatar"
    Qatar,
    /// "Republic of the Congo"
    RepublicOfTheCongo,
    /// "Romania"
    Romania,
    /// "Russia"
    Russia,
    /// "Rwanda"
    Rwanda,
    /// "Réunion"
    Réunion,
    /// "Saint Barthélemy"
    SaintBarthélemy,
    /// "Saint Helena"
    SaintHelena,
    /// "Saint Kitts and Nevis"
    SaintKittsAndNevis,
    /// "Saint Lucia"
    SaintLucia,
    /// "Saint Martin (French part)"
    SaintMartinFrenchPart,
    /// "Saint Pierre and Miquelon"
    SaintPierreAndMiquelon,
    /// "Saint Vincent and the Grenadines"
    SaintVincentAndTheGrenadines,
    /// "Samoa"
    Samoa,
    /// "San Marino"
    SanMarino,
    /// "Saudi Arabia"
    SaudiArabia,
    /// "Scotland"
    Scotland,
    /// "Senegal"
    Senegal,
    /// "Serbia"
    Serbia,
    /// "Seychelles"
    Seychelles,
    /// "Sierra Leone"
    SierraLeone,
    /// "Singapore"
    Singapore,
    /// "Sint Maarten (Dutch part)"
    SintMaartenDutchPart,
    /// "Slovakia"
    Slovakia,
    /// "Slovenia"
    Slovenia,
    /// "Solomon Islands"
    SolomonIslands,
    /// "Somalia"
    Somalia,
    /// "South Africa"
    SouthAfrica,
    /// "South Georgia and the South Sandwich Islands"
    SouthGeorgiaAndTheSouthSandwichIslands,
    /// "South Korea"
    SouthKorea,
    /// "South Sudan"
    SouthSudan,
    /// "Spain"
    Spain,
    /// "Sri Lanka"
    SriLanka,
    /// "Sudan"
    Sudan,
    /// "Suriname"
    Suriname,
    /// "Svalbard and Jan Mayen"
    SvalbardAndJanMayen,
    /// "Sweden"
    Sweden,
    /// "Switzerland"
    Switzerland,
    /// "Syria"
    Syria,
    /// "São Tomé and Príncipe"
    SãoToméAndPríncipe,
    /// "Taiwan"
    Taiwan,
    /// "Tajikistan"
    Tajikistan,
    /// "Tanzania"
    Tanzania,
    /// "Thailand"
    Thailand,
    /// "Timor-Leste"
    TimorLeste,
    /// "Togo"
    Togo,
    /// "Tokelau"
    Tokelau,
    /// "Tonga"
    Tonga,
    /// "Trinidad and Tobago"
    TrinidadAndTobago,
    /// "Tunisia"
    Tunisia,
    /// "Turkey"
    Turkey,
    /// "Turkmenistan"
    Turkmenistan,
    /// "Turks and Caicos Islands"
    TurksAndCaicosIslands,
    /// "Tuvalu"
    Tuvalu,
    /// "Uganda"
    Uganda,
    /// "Ukraine"
    Ukraine,
    /// "United Arab Emirates"
    UnitedArabEmirates,
    /// "United Kingdom"
    UnitedKingdom,
    /// "United States"
    UnitedStates,
    /// "United States Virgin Islands"
    UnitedStatesVirginIslands,
    /// "Uruguay"
    Uruguay,
    /// "Uzbekistan"
    Uzbekistan,
    /// "Vanuatu"
    Vanuatu,
    /// "Vatican City"
    VaticanCity,
    /// "Venezuela"
    Venezuela,
    /// "Vietnam"
    Vietnam,
    /// "Wales"
    Wales,
    /// "Wallis and Futuna"
    WallisAndFutuna,
    /// "Western Sahara"
    WesternSahara,
    /// "Yemen"
    Yemen,
    /// "Zambia"
    Zambia,
    /// "Zimbabwe"
    Zimbabwe,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Country {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Afghanistan => "Afghanistan",
            Self::Albania => "Albania",
            Self::Algeria => "Algeria",
            Self::AmericanSamoa => "American Samoa",
            Self::Andorra => "Andorra",
            Self::Angola => "Angola",
            Self::Anguilla => "Anguilla",
            Self::AntiguaAndBarbuda => "Antigua and Barbuda",
            Self::Argentina => "Argentina",
            Self::Armenia => "Armenia",
            Self::Aruba => "Aruba",
            Self::Australia => "Australia",
            Self::Austria => "Austria",
            Self::Azerbaijan => "Azerbaijan",
            Self::Bahamas => "Bahamas",
            Self::Bahrain => "Bahrain",
            Self::Bangladesh => "Bangladesh",
            Self::Barbados => "Barbados",
            Self::Belarus => "Belarus",
            Self::Belgium => "Belgium",
            Self::Belize => "Belize",
            Self::Benin => "Benin",
            Self::Bermuda => "Bermuda",
            Self::Bhutan => "Bhutan",
            Self::Bolivia => "Bolivia",
            Self::BonaireSintEustatiusAndSaba => "Bonaire, Sint Eustatius and Saba",
            Self::BosniaAndHerzegovina => "Bosnia and Herzegovina",
            Self::Botswana => "Botswana",
            Self::Brazil => "Brazil",
            Self::BritishIndianOceanTerritory => "British Indian Ocean Territory",
            Self::BritishVirginIslands => "British Virgin Islands",
            Self::BruneiDarussalam => "Brunei Darussalam",
            Self::Bulgaria => "Bulgaria",
            Self::BurkinaFaso => "Burkina Faso",
            Self::Burundi => "Burundi",
            Self::Cambodia => "Cambodia",
            Self::Cameroon => "Cameroon",
            Self::Canada => "Canada",
            Self::CapeVerde => "Cape Verde",
            Self::CaymanIslands => "Cayman Islands",
            Self::CentralAfricanRepublic => "Central African Republic",
            Self::Chad => "Chad",
            Self::ChannelIslands => "Channel Islands",
            Self::Chile => "Chile",
            Self::China => "China",
            Self::ChristmasIsland => "Christmas Island",
            Self::CocosKeelingIslands => "Cocos (Keeling) Islands",
            Self::Colombia => "Colombia",
            Self::Comoros => "Comoros",
            Self::CookIslands => "Cook Islands",
            Self::CostaRica => "Costa Rica",
            Self::Croatia => "Croatia",
            Self::Cuba => "Cuba",
            Self::Curaçao => "Curaçao",
            Self::Cyprus => "Cyprus",
            Self::CzechRepublic => "Czech Republic",
            Self::CôteDIvoire => "Côte d'Ivoire",
            Self::DemocraticRepublicOfTheCongo => "Democratic Republic of the Congo",
            Self::Denmark => "Denmark",
            Self::Djibouti => "Djibouti",
            Self::Dominica => "Dominica",
            Self::DominicanRepublic => "Dominican Republic",
            Self::Ecuador => "Ecuador",
            Self::Egypt => "Egypt",
            Self::ElSalvador => "El Salvador",
            Self::England => "England",
            Self::EquatorialGuinea => "Equatorial Guinea",
            Self::Eritrea => "Eritrea",
            Self::Estonia => "Estonia",
            Self::Eswatini => "Eswatini",
            Self::Ethiopia => "Ethiopia",
            Self::FalklandIslandsMalvinas => "Falkland Islands (Malvinas)",
            Self::FaroeIslands => "Faroe Islands",
            Self::FederatedStatesOfMicronesia => "Federated States of Micronesia",
            Self::Fiji => "Fiji",
            Self::Finland => "Finland",
            Self::France => "France",
            Self::FrenchGuiana => "French Guiana",
            Self::FrenchPolynesia => "French Polynesia",
            Self::Gabon => "Gabon",
            Self::Gambia => "Gambia",
            Self::Georgia => "Georgia",
            Self::Germany => "Germany",
            Self::Ghana => "Ghana",
            Self::Gibraltar => "Gibraltar",
            Self::Greece => "Greece",
            Self::Greenland => "Greenland",
            Self::Grenada => "Grenada",
            Self::Guadeloupe => "Guadeloupe",
            Self::Guam => "Guam",
            Self::Guatemala => "Guatemala",
            Self::Guernsey => "Guernsey",
            Self::Guinea => "Guinea",
            Self::GuineaBissau => "Guinea-Bissau",
            Self::Guyana => "Guyana",
            Self::Haiti => "Haiti",
            Self::Honduras => "Honduras",
            Self::HongKong => "Hong Kong",
            Self::Hungary => "Hungary",
            Self::Iceland => "Iceland",
            Self::India => "India",
            Self::Indonesia => "Indonesia",
            Self::Iran => "Iran",
            Self::Iraq => "Iraq",
            Self::Ireland => "Ireland",
            Self::IsleOfMan => "Isle of Man",
            Self::Israel => "Israel",
            Self::Italy => "Italy",
            Self::Jamaica => "Jamaica",
            Self::Japan => "Japan",
            Self::Jersey => "Jersey",
            Self::Jordan => "Jordan",
            Self::Kazakhstan => "Kazakhstan",
            Self::Kenya => "Kenya",
            Self::Kiribati => "Kiribati",
            Self::Kosovo => "Kosovo",
            Self::Kuwait => "Kuwait",
            Self::Kyrgyzstan => "Kyrgyzstan",
            Self::Laos => "Laos",
            Self::Latvia => "Latvia",
            Self::Lebanon => "Lebanon",
            Self::Lesotho => "Lesotho",
            Self::Liberia => "Liberia",
            Self::Libya => "Libya",
            Self::Liechtenstein => "Liechtenstein",
            Self::Lithuania => "Lithuania",
            Self::Luxembourg => "Luxembourg",
            Self::Macau => "Macau",
            Self::Madagascar => "Madagascar",
            Self::Malawi => "Malawi",
            Self::Malaysia => "Malaysia",
            Self::Maldives => "Maldives",
            Self::Mali => "Mali",
            Self::Malta => "Malta",
            Self::MarshallIslands => "Marshall Islands",
            Self::Martinique => "Martinique",
            Self::Mauritania => "Mauritania",
            Self::Mauritius => "Mauritius",
            Self::Mayotte => "Mayotte",
            Self::Mexico => "Mexico",
            Self::Moldova => "Moldova",
            Self::Monaco => "Monaco",
            Self::Mongolia => "Mongolia",
            Self::Montenegro => "Montenegro",
            Self::Montserrat => "Montserrat",
            Self::Morocco => "Morocco",
            Self::Mozambique => "Mozambique",
            Self::Myanmar => "Myanmar",
            Self::Namibia => "Namibia",
            Self::Nauru => "Nauru",
            Self::Nepal => "Nepal",
            Self::Netherlands => "Netherlands",
            Self::NewCaledonia => "New Caledonia",
            Self::NewZealand => "New Zealand",
            Self::Nicaragua => "Nicaragua",
            Self::Niger => "Niger",
            Self::Nigeria => "Nigeria",
            Self::Niue => "Niue",
            Self::NorfolkIsland => "Norfolk Island",
            Self::NorthKorea => "North Korea",
            Self::NorthMacedonia => "North Macedonia",
            Self::NorthernIreland => "Northern Ireland",
            Self::NorthernMarianaIslands => "Northern Mariana Islands",
            Self::Norway => "Norway",
            Self::Oman => "Oman",
            Self::Pakistan => "Pakistan",
            Self::Palau => "Palau",
            Self::Panama => "Panama",
            Self::PapuaNewGuinea => "Papua New Guinea",
            Self::Paraguay => "Paraguay",
            Self::Peru => "Peru",
            Self::Philippines => "Philippines",
            Self::PitcairnIslands => "Pitcairn Islands",
            Self::Poland => "Poland",
            Self::Portugal => "Portugal",
            Self::PuertoRico => "Puerto Rico",
            Self::Qatar => "Qatar",
            Self::RepublicOfTheCongo => "Republic of the Congo",
            Self::Romania => "Romania",
            Self::Russia => "Russia",
            Self::Rwanda => "Rwanda",
            Self::Réunion => "Réunion",
            Self::SaintBarthélemy => "Saint Barthélemy",
            Self::SaintHelena => "Saint Helena",
            Self::SaintKittsAndNevis => "Saint Kitts and Nevis",
            Self::SaintLucia => "Saint Lucia",
            Self::SaintMartinFrenchPart => "Saint Martin (French part)",
            Self::SaintPierreAndMiquelon => "Saint Pierre and Miquelon",
            Self::SaintVincentAndTheGrenadines => "Saint Vincent and the Grenadines",
            Self::Samoa => "Samoa",
            Self::SanMarino => "San Marino",
            Self::SaudiArabia => "Saudi Arabia",
            Self::Scotland => "Scotland",
            Self::Senegal => "Senegal",
            Self::Serbia => "Serbia",
            Self::Seychelles => "Seychelles",
            Self::SierraLeone => "Sierra Leone",
            Self::Singapore => "Singapore",
            Self::SintMaartenDutchPart => "Sint Maarten (Dutch part)",
            Self::Slovakia => "Slovakia",
            Self::Slovenia => "Slovenia",
            Self::SolomonIslands => "Solomon Islands",
            Self::Somalia => "Somalia",
            Self::SouthAfrica => "South Africa",
            Self::SouthGeorgiaAndTheSouthSandwichIslands => {
                "South Georgia and the South Sandwich Islands"
            }
            Self::SouthKorea => "South Korea",
            Self::SouthSudan => "South Sudan",
            Self::Spain => "Spain",
            Self::SriLanka => "Sri Lanka",
            Self::Sudan => "Sudan",
            Self::Suriname => "Suriname",
            Self::SvalbardAndJanMayen => "Svalbard and Jan Mayen",
            Self::Sweden => "Sweden",
            Self::Switzerland => "Switzerland",
            Self::Syria => "Syria",
            Self::SãoToméAndPríncipe => "São Tomé and Príncipe",
            Self::Taiwan => "Taiwan",
            Self::Tajikistan => "Tajikistan",
            Self::Tanzania => "Tanzania",
            Self::Thailand => "Thailand",
            Self::TimorLeste => "Timor-Leste",
            Self::Togo => "Togo",
            Self::Tokelau => "Tokelau",
            Self::Tonga => "Tonga",
            Self::TrinidadAndTobago => "Trinidad and Tobago",
            Self::Tunisia => "Tunisia",
            Self::Turkey => "Turkey",
            Self::Turkmenistan => "Turkmenistan",
            Self::TurksAndCaicosIslands => "Turks and Caicos Islands",
            Self::Tuvalu => "Tuvalu",
            Self::Uganda => "Uganda",
            Self::Ukraine => "Ukraine",
            Self::UnitedArabEmirates => "United Arab Emirates",
            Self::UnitedKingdom => "United Kingdom",
            Self::UnitedStates => "United States",
            Self::UnitedStatesVirginIslands => "United States Virgin Islands",
            Self::Uruguay => "Uruguay",
            Self::Uzbekistan => "Uzbekistan",
            Self::Vanuatu => "Vanuatu",
            Self::VaticanCity => "Vatican City",
            Self::Venezuela => "Venezuela",
            Self::Vietnam => "Vietnam",
            Self::Wales => "Wales",
            Self::WallisAndFutuna => "Wallis and Futuna",
            Self::WesternSahara => "Western Sahara",
            Self::Yemen => "Yemen",
            Self::Zambia => "Zambia",
            Self::Zimbabwe => "Zimbabwe",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Country {
    fn from(value: &str) -> Self {
        match value {
            "Afghanistan" => Self::Afghanistan,
            "Albania" => Self::Albania,
            "Algeria" => Self::Algeria,
            "American Samoa" => Self::AmericanSamoa,
            "Andorra" => Self::Andorra,
            "Angola" => Self::Angola,
            "Anguilla" => Self::Anguilla,
            "Antigua and Barbuda" => Self::AntiguaAndBarbuda,
            "Argentina" => Self::Argentina,
            "Armenia" => Self::Armenia,
            "Aruba" => Self::Aruba,
            "Australia" => Self::Australia,
            "Austria" => Self::Austria,
            "Azerbaijan" => Self::Azerbaijan,
            "Bahamas" => Self::Bahamas,
            "Bahrain" => Self::Bahrain,
            "Bangladesh" => Self::Bangladesh,
            "Barbados" => Self::Barbados,
            "Belarus" => Self::Belarus,
            "Belgium" => Self::Belgium,
            "Belize" => Self::Belize,
            "Benin" => Self::Benin,
            "Bermuda" => Self::Bermuda,
            "Bhutan" => Self::Bhutan,
            "Bolivia" => Self::Bolivia,
            "Bonaire, Sint Eustatius and Saba" => Self::BonaireSintEustatiusAndSaba,
            "Bosnia and Herzegovina" => Self::BosniaAndHerzegovina,
            "Botswana" => Self::Botswana,
            "Brazil" => Self::Brazil,
            "British Indian Ocean Territory" => Self::BritishIndianOceanTerritory,
            "British Virgin Islands" => Self::BritishVirginIslands,
            "Brunei Darussalam" => Self::BruneiDarussalam,
            "Bulgaria" => Self::Bulgaria,
            "Burkina Faso" => Self::BurkinaFaso,
            "Burundi" => Self::Burundi,
            "Cambodia" => Self::Cambodia,
            "Cameroon" => Self::Cameroon,
            "Canada" => Self::Canada,
            "Cape Verde" => Self::CapeVerde,
            "Cayman Islands" => Self::CaymanIslands,
            "Central African Republic" => Self::CentralAfricanRepublic,
            "Chad" => Self::Chad,
            "Channel Islands" => Self::ChannelIslands,
            "Chile" => Self::Chile,
            "China" => Self::China,
            "Christmas Island" => Self::ChristmasIsland,
            "Cocos (Keeling) Islands" => Self::CocosKeelingIslands,
            "Colombia" => Self::Colombia,
            "Comoros" => Self::Comoros,
            "Cook Islands" => Self::CookIslands,
            "Costa Rica" => Self::CostaRica,
            "Croatia" => Self::Croatia,
            "Cuba" => Self::Cuba,
            "Curaçao" => Self::Curaçao,
            "Cyprus" => Self::Cyprus,
            "Czech Republic" => Self::CzechRepublic,
            "Côte d'Ivoire" => Self::CôteDIvoire,
            "Democratic Republic of the Congo" => Self::DemocraticRepublicOfTheCongo,
            "Denmark" => Self::Denmark,
            "Djibouti" => Self::Djibouti,
            "Dominica" => Self::Dominica,
            "Dominican Republic" => Self::DominicanRepublic,
            "Ecuador" => Self::Ecuador,
            "Egypt" => Self::Egypt,
            "El Salvador" => Self::ElSalvador,
            "England" => Self::England,
            "Equatorial Guinea" => Self::EquatorialGuinea,
            "Eritrea" => Self::Eritrea,
            "Estonia" => Self::Estonia,
            "Eswatini" => Self::Eswatini,
            "Ethiopia" => Self::Ethiopia,
            "Falkland Islands (Malvinas)" => Self::FalklandIslandsMalvinas,
            "Faroe Islands" => Self::FaroeIslands,
            "Federated States of Micronesia" => Self::FederatedStatesOfMicronesia,
            "Fiji" => Self::Fiji,
            "Finland" => Self::Finland,
            "France" => Self::France,
            "French Guiana" => Self::FrenchGuiana,
            "French Polynesia" => Self::FrenchPolynesia,
            "Gabon" => Self::Gabon,
            "Gambia" => Self::Gambia,
            "Georgia" => Self::Georgia,
            "Germany" => Self::Germany,
            "Ghana" => Self::Ghana,
            "Gibraltar" => Self::Gibraltar,
            "Greece" => Self::Greece,
            "Greenland" => Self::Greenland,
            "Grenada" => Self::Grenada,
            "Guadeloupe" => Self::Guadeloupe,
            "Guam" => Self::Guam,
            "Guatemala" => Self::Guatemala,
            "Guernsey" => Self::Guernsey,
            "Guinea" => Self::Guinea,
            "Guinea-Bissau" => Self::GuineaBissau,
            "Guyana" => Self::Guyana,
            "Haiti" => Self::Haiti,
            "Honduras" => Self::Honduras,
            "Hong Kong" => Self::HongKong,
            "Hungary" => Self::Hungary,
            "Iceland" => Self::Iceland,
            "India" => Self::India,
            "Indonesia" => Self::Indonesia,
            "Iran" => Self::Iran,
            "Iraq" => Self::Iraq,
            "Ireland" => Self::Ireland,
            "Isle of Man" => Self::IsleOfMan,
            "Israel" => Self::Israel,
            "Italy" => Self::Italy,
            "Jamaica" => Self::Jamaica,
            "Japan" => Self::Japan,
            "Jersey" => Self::Jersey,
            "Jordan" => Self::Jordan,
            "Kazakhstan" => Self::Kazakhstan,
            "Kenya" => Self::Kenya,
            "Kiribati" => Self::Kiribati,
            "Kosovo" => Self::Kosovo,
            "Kuwait" => Self::Kuwait,
            "Kyrgyzstan" => Self::Kyrgyzstan,
            "Laos" => Self::Laos,
            "Latvia" => Self::Latvia,
            "Lebanon" => Self::Lebanon,
            "Lesotho" => Self::Lesotho,
            "Liberia" => Self::Liberia,
            "Libya" => Self::Libya,
            "Liechtenstein" => Self::Liechtenstein,
            "Lithuania" => Self::Lithuania,
            "Luxembourg" => Self::Luxembourg,
            "Macau" => Self::Macau,
            "Madagascar" => Self::Madagascar,
            "Malawi" => Self::Malawi,
            "Malaysia" => Self::Malaysia,
            "Maldives" => Self::Maldives,
            "Mali" => Self::Mali,
            "Malta" => Self::Malta,
            "Marshall Islands" => Self::MarshallIslands,
            "Martinique" => Self::Martinique,
            "Mauritania" => Self::Mauritania,
            "Mauritius" => Self::Mauritius,
            "Mayotte" => Self::Mayotte,
            "Mexico" => Self::Mexico,
            "Moldova" => Self::Moldova,
            "Monaco" => Self::Monaco,
            "Mongolia" => Self::Mongolia,
            "Montenegro" => Self::Montenegro,
            "Montserrat" => Self::Montserrat,
            "Morocco" => Self::Morocco,
            "Mozambique" => Self::Mozambique,
            "Myanmar" => Self::Myanmar,
            "Namibia" => Self::Namibia,
            "Nauru" => Self::Nauru,
            "Nepal" => Self::Nepal,
            "Netherlands" => Self::Netherlands,
            "New Caledonia" => Self::NewCaledonia,
            "New Zealand" => Self::NewZealand,
            "Nicaragua" => Self::Nicaragua,
            "Niger" => Self::Niger,
            "Nigeria" => Self::Nigeria,
            "Niue" => Self::Niue,
            "Norfolk Island" => Self::NorfolkIsland,
            "North Korea" => Self::NorthKorea,
            "North Macedonia" => Self::NorthMacedonia,
            "Northern Ireland" => Self::NorthernIreland,
            "Northern Mariana Islands" => Self::NorthernMarianaIslands,
            "Norway" => Self::Norway,
            "Oman" => Self::Oman,
            "Pakistan" => Self::Pakistan,
            "Palau" => Self::Palau,
            "Panama" => Self::Panama,
            "Papua New Guinea" => Self::PapuaNewGuinea,
            "Paraguay" => Self::Paraguay,
            "Peru" => Self::Peru,
            "Philippines" => Self::Philippines,
            "Pitcairn Islands" => Self::PitcairnIslands,
            "Poland" => Self::Poland,
            "Portugal" => Self::Portugal,
            "Puerto Rico" => Self::PuertoRico,
            "Qatar" => Self::Qatar,
            "Republic of the Congo" => Self::RepublicOfTheCongo,
            "Romania" => Self::Romania,
            "Russia" => Self::Russia,
            "Rwanda" => Self::Rwanda,
            "Réunion" => Self::Réunion,
            "Saint Barthélemy" => Self::SaintBarthélemy,
            "Saint Helena" => Self::SaintHelena,
            "Saint Kitts and Nevis" => Self::SaintKittsAndNevis,
            "Saint Lucia" => Self::SaintLucia,
            "Saint Martin (French part)" => Self::SaintMartinFrenchPart,
            "Saint Pierre and Miquelon" => Self::SaintPierreAndMiquelon,
            "Saint Vincent and the Grenadines" => Self::SaintVincentAndTheGrenadines,
            "Samoa" => Self::Samoa,
            "San Marino" => Self::SanMarino,
            "Saudi Arabia" => Self::SaudiArabia,
            "Scotland" => Self::Scotland,
            "Senegal" => Self::Senegal,
            "Serbia" => Self::Serbia,
            "Seychelles" => Self::Seychelles,
            "Sierra Leone" => Self::SierraLeone,
            "Singapore" => Self::Singapore,
            "Sint Maarten (Dutch part)" => Self::SintMaartenDutchPart,
            "Slovakia" => Self::Slovakia,
            "Slovenia" => Self::Slovenia,
            "Solomon Islands" => Self::SolomonIslands,
            "Somalia" => Self::Somalia,
            "South Africa" => Self::SouthAfrica,
            "South Georgia and the South Sandwich Islands" => {
                Self::SouthGeorgiaAndTheSouthSandwichIslands
            }
            "South Korea" => Self::SouthKorea,
            "South Sudan" => Self::SouthSudan,
            "Spain" => Self::Spain,
            "Sri Lanka" => Self::SriLanka,
            "Sudan" => Self::Sudan,
            "Suriname" => Self::Suriname,
            "Svalbard and Jan Mayen" => Self::SvalbardAndJanMayen,
            "Sweden" => Self::Sweden,
            "Switzerland" => Self::Switzerland,
            "Syria" => Self::Syria,
            "São Tomé and Príncipe" => Self::SãoToméAndPríncipe,
            "Taiwan" => Self::Taiwan,
            "Tajikistan" => Self::Tajikistan,
            "Tanzania" => Self::Tanzania,
            "Thailand" => Self::Thailand,
            "Timor-Leste" => Self::TimorLeste,
            "Togo" => Self::Togo,
            "Tokelau" => Self::Tokelau,
            "Tonga" => Self::Tonga,
            "Trinidad and Tobago" => Self::TrinidadAndTobago,
            "Tunisia" => Self::Tunisia,
            "Turkey" => Self::Turkey,
            "Turkmenistan" => Self::Turkmenistan,
            "Turks and Caicos Islands" => Self::TurksAndCaicosIslands,
            "Tuvalu" => Self::Tuvalu,
            "Uganda" => Self::Uganda,
            "Ukraine" => Self::Ukraine,
            "United Arab Emirates" => Self::UnitedArabEmirates,
            "United Kingdom" => Self::UnitedKingdom,
            "United States" => Self::UnitedStates,
            "United States Virgin Islands" => Self::UnitedStatesVirginIslands,
            "Uruguay" => Self::Uruguay,
            "Uzbekistan" => Self::Uzbekistan,
            "Vanuatu" => Self::Vanuatu,
            "Vatican City" => Self::VaticanCity,
            "Venezuela" => Self::Venezuela,
            "Vietnam" => Self::Vietnam,
            "Wales" => Self::Wales,
            "Wallis and Futuna" => Self::WallisAndFutuna,
            "Western Sahara" => Self::WesternSahara,
            "Yemen" => Self::Yemen,
            "Zambia" => Self::Zambia,
            "Zimbabwe" => Self::Zimbabwe,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Country {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Country);

/// A value of `country_iso`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CountryIso {
    /// "ABW"
    Abw,
    /// "AFG"
    Afg,
    /// "AGO"
    Ago,
    /// "AIA"
    Aia,
    /// "ALB"
    Alb,
    /// "AND"
    And,
    /// "ARE"
    Are,
    /// "ARG"
    Arg,
    /// "ARM"
    Arm,
    /// "ASM"
    Asm,
    /// "ATG"
    Atg,
    /// "AUS"
    Aus,
    /// "AUT"
    Aut,
    /// "AZE"
    Aze,
    /// "BDI"
    Bdi,
    /// "BEL"
    Bel,
    /// "BEN"
    Ben,
    /// "BES"
    Bes,
    /// "BFA"
    Bfa,
    /// "BGD"
    Bgd,
    /// "BGR"
    Bgr,
    /// "BHR"
    Bhr,
    /// "BHS"
    Bhs,
    /// "BIH"
    Bih,
    /// "BLM"
    Blm,
    /// "BLR"
    Blr,
    /// "BLZ"
    Blz,
    /// "BMU"
    Bmu,
    /// "BOL"
    Bol,
    /// "BRA"
    Bra,
    /// "BRB"
    Brb,
    /// "BRN"
    Brn,
    /// "BTN"
    Btn,
    /// "BWA"
    Bwa,
    /// "CAF"
    Caf,
    /// "CAN"
    Can,
    /// "CCK"
    Cck,
    /// "CHE"
    Che,
    /// "CHL"
    Chl,
    /// "CHN"
    Chn,
    /// "CIV"
    Civ,
    /// "CMR"
    Cmr,
    /// "COD"
    Cod,
    /// "COG"
    Cog,
    /// "COK"
    Cok,
    /// "COL"
    Col,
    /// "COM"
    Com,
    /// "CPV"
    Cpv,
    /// "CRI"
    Cri,
    /// "CUB"
    Cub,
    /// "CUW"
    Cuw,
    /// "CXR"
    Cxr,
    /// "CYM"
    Cym,
    /// "CYP"
    Cyp,
    /// "CZE"
    Cze,
    /// "DEU"
    Deu,
    /// "DJI"
    Dji,
    /// "DMA"
    Dma,
    /// "DNK"
    Dnk,
    /// "DOM"
    Dom,
    /// "DZA"
    Dza,
    /// "ECU"
    Ecu,
    /// "EGY"
    Egy,
    /// "ERI"
    Eri,
    /// "ESH"
    Esh,
    /// "ESP"
    Esp,
    /// "EST"
    Est,
    /// "ETH"
    Eth,
    /// "FIN"
    Fin,
    /// "FJI"
    Fji,
    /// "FLK"
    Flk,
    /// "FRA"
    Fra,
    /// "FRO"
    Fro,
    /// "FSM"
    Fsm,
    /// "GAB"
    Gab,
    /// "GBR"
    Gbr,
    /// "GEO"
    Geo,
    /// "GGY"
    Ggy,
    /// "GHA"
    Gha,
    /// "GIB"
    Gib,
    /// "GIN"
    Gin,
    /// "GLP"
    Glp,
    /// "GMB"
    Gmb,
    /// "GNB"
    Gnb,
    /// "GNQ"
    Gnq,
    /// "GRC"
    Grc,
    /// "GRD"
    Grd,
    /// "GRL"
    Grl,
    /// "GTM"
    Gtm,
    /// "GUF"
    Guf,
    /// "GUM"
    Gum,
    /// "GUY"
    Guy,
    /// "HKG"
    Hkg,
    /// "HND"
    Hnd,
    /// "HRV"
    Hrv,
    /// "HTI"
    Hti,
    /// "HUN"
    Hun,
    /// "IDN"
    Idn,
    /// "IMN"
    Imn,
    /// "IND"
    Ind,
    /// "IOT"
    Iot,
    /// "IRL"
    Irl,
    /// "IRN"
    Irn,
    /// "IRQ"
    Irq,
    /// "ISL"
    Isl,
    /// "ISR"
    Isr,
    /// "ITA"
    Ita,
    /// "JAM"
    Jam,
    /// "JEY"
    Jey,
    /// "JOR"
    Jor,
    /// "JPN"
    Jpn,
    /// "KAZ"
    Kaz,
    /// "KEN"
    Ken,
    /// "KGZ"
    Kgz,
    /// "KHM"
    Khm,
    /// "KIR"
    Kir,
    /// "KNA"
    Kna,
    /// "KOR"
    Kor,
    /// "KWT"
    Kwt,
    /// "LAO"
    Lao,
    /// "LBN"
    Lbn,
    /// "LBR"
    Lbr,
    /// "LBY"
    Lby,
    /// "LCA"
    Lca,
    /// "LIE"
    Lie,
    /// "LKA"
    Lka,
    /// "LSO"
    Lso,
    /// "LTU"
    Ltu,
    /// "LUX"
    Lux,
    /// "LVA"
    Lva,
    /// "MAC"
    Mac,
    /// "MAF"
    Maf,
    /// "MAR"
    Mar,
    /// "MCO"
    Mco,
    /// "MDA"
    Mda,
    /// "MDG"
    Mdg,
    /// "MDV"
    Mdv,
    /// "MEX"
    Mex,
    /// "MHL"
    Mhl,
    /// "MKD"
    Mkd,
    /// "MLI"
    Mli,
    /// "MLT"
    Mlt,
    /// "MMR"
    Mmr,
    /// "MNE"
    Mne,
    /// "MNG"
    Mng,
    /// "MNP"
    Mnp,
    /// "MOZ"
    Moz,
    /// "MRT"
    Mrt,
    /// "MSR"
    Msr,
    /// "MTQ"
    Mtq,
    /// "MUS"
    Mus,
    /// "MWI"
    Mwi,
    /// "MYS"
    Mys,
    /// "MYT"
    Myt,
    /// "NAM"
    Nam,
    /// "NCL"
    Ncl,
    /// "NER"
    Ner,
    /// "NFK"
    Nfk,
    /// "NGA"
    Nga,
    /// "NIC"
    Nic,
    /// "NIU"
    Niu,
    /// "NLD"
    Nld,
    /// "NOR"
    Nor,
    /// "NPL"
    Npl,
    /// "NRU"
    Nru,
    /// "NZL"
    Nzl,
    /// "OMN"
    Omn,
    /// "PAK"
    Pak,
    /// "PAN"
    Pan,
    /// "PCN"
    Pcn,
    /// "PER"
    Per,
    /// "PHL"
    Phl,
    /// "PLW"
    Plw,
    /// "PNG"
    Png,
    /// "POL"
    Pol,
    /// "PRI"
    Pri,
    /// "PRK"
    Prk,
    /// "PRT"
    Prt,
    /// "PRY"
    Pry,
    /// "PYF"
    Pyf,
    /// "QAT"
    Qat,
    /// "REU"
    Reu,
    /// "ROU"
    Rou,
    /// "RUS"
    Rus,
    /// "RWA"
    Rwa,
    /// "SAU"
    Sau,
    /// "SDN"
    Sdn,
    /// "SEN"
    Sen,
    /// "SGP"
    Sgp,
    /// "SGS"
    Sgs,
    /// "SHN"
    Shn,
    /// "SJM"
    Sjm,
    /// "SLB"
    Slb,
    /// "SLE"
    Sle,
    /// "SLV"
    Slv,
    /// "SMR"
    Smr,
    /// "SOM"
    Som,
    /// "SPM"
    Spm,
    /// "SRB"
    Srb,
    /// "SSD"
    Ssd,
    /// "STP"
    Stp,
    /// "SUR"
    Sur,
    /// "SVK"
    Svk,
    /// "SVN"
    Svn,
    /// "SWE"
    Swe,
    /// "SWZ"
    Swz,
    /// "SXM"
    Sxm,
    /// "SYC"
    Syc,
    /// "SYR"
    Syr,
    /// "TCA"
    Tca,
    /// "TCD"
    Tcd,
    /// "TGO"
    Tgo,
    /// "THA"
    Tha,
    /// "TJK"
    Tjk,
    /// "TKL"
    Tkl,
    /// "TKM"
    Tkm,
    /// "TLS"
    Tls,
    /// "TON"
    Ton,
    /// "TTO"
    Tto,
    /// "TUN"
    Tun,
    /// "TUR"
    Tur,
    /// "TUV"
    Tuv,
    /// "TWN"
    Twn,
    /// "TZA"
    Tza,
    /// "UGA"
    Uga,
    /// "UKR"
    Ukr,
    /// "URY"
    Ury,
    /// "USA"
    Usa,
    /// "UZB"
    Uzb,
    /// "VAT"
    Vat,
    /// "VCT"
    Vct,
    /// "VEN"
    Ven,
    /// "VGB"
    Vgb,
    /// "VIR"
    Vir,
    /// "VNM"
    Vnm,
    /// "VUT"
    Vut,
    /// "WLF"
    Wlf,
    /// "WSM"
    Wsm,
    /// "XKX"
    Xkx,
    /// "YEM"
    Yem,
    /// "ZAF"
    Zaf,
    /// "ZMB"
    Zmb,
    /// "ZWE"
    Zwe,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl CountryIso {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Abw => "ABW",
            Self::Afg => "AFG",
            Self::Ago => "AGO",
            Self::Aia => "AIA",
            Self::Alb => "ALB",
            Self::And => "AND",
            Self::Are => "ARE",
            Self::Arg => "ARG",
            Self::Arm => "ARM",
            Self::Asm => "ASM",
            Self::Atg => "ATG",
            Self::Aus => "AUS",
            Self::Aut => "AUT",
            Self::Aze => "AZE",
            Self::Bdi => "BDI",
            Self::Bel => "BEL",
            Self::Ben => "BEN",
            Self::Bes => "BES",
            Self::Bfa => "BFA",
            Self::Bgd => "BGD",
            Self::Bgr => "BGR",
            Self::Bhr => "BHR",
            Self::Bhs => "BHS",
            Self::Bih => "BIH",
            Self::Blm => "BLM",
            Self::Blr => "BLR",
            Self::Blz => "BLZ",
            Self::Bmu => "BMU",
            Self::Bol => "BOL",
            Self::Bra => "BRA",
            Self::Brb => "BRB",
            Self::Brn => "BRN",
            Self::Btn => "BTN",
            Self::Bwa => "BWA",
            Self::Caf => "CAF",
            Self::Can => "CAN",
            Self::Cck => "CCK",
            Self::Che => "CHE",
            Self::Chl => "CHL",
            Self::Chn => "CHN",
            Self::Civ => "CIV",
            Self::Cmr => "CMR",
            Self::Cod => "COD",
            Self::Cog => "COG",
            Self::Cok => "COK",
            Self::Col => "COL",
            Self::Com => "COM",
            Self::Cpv => "CPV",
            Self::Cri => "CRI",
            Self::Cub => "CUB",
            Self::Cuw => "CUW",
            Self::Cxr => "CXR",
            Self::Cym => "CYM",
            Self::Cyp => "CYP",
            Self::Cze => "CZE",
            Self::Deu => "DEU",
            Self::Dji => "DJI",
            Self::Dma => "DMA",
            Self::Dnk => "DNK",
            Self::Dom => "DOM",
            Self::Dza => "DZA",
            Self::Ecu => "ECU",
            Self::Egy => "EGY",
            Self::Eri => "ERI",
            Self::Esh => "ESH",
            Self::Esp => "ESP",
            Self::Est => "EST",
            Self::Eth => "ETH",
            Self::Fin => "FIN",
            Self::Fji => "FJI",
            Self::Flk => "FLK",
            Self::Fra => "FRA",
            Self::Fro => "FRO",
            Self::Fsm => "FSM",
            Self::Gab => "GAB",
            Self::Gbr => "GBR",
            Self::Geo => "GEO",
            Self::Ggy => "GGY",
            Self::Gha => "GHA",
            Self::Gib => "GIB",
            Self::Gin => "GIN",
            Self::Glp => "GLP",
            Self::Gmb => "GMB",
            Self::Gnb => "GNB",
            Self::Gnq => "GNQ",
            Self::Grc => "GRC",
            Self::Grd => "GRD",
            Self::Grl => "GRL",
            Self::Gtm => "GTM",
            Self::Guf => "GUF",
            Self::Gum => "GUM",
            Self::Guy => "GUY",
            Self::Hkg => "HKG",
            Self::Hnd => "HND",
            Self::Hrv => "HRV",
            Self::Hti => "HTI",
            Self::Hun => "HUN",
            Self::Idn => "IDN",
            Self::Imn => "IMN",
            Self::Ind => "IND",
            Self::Iot => "IOT",
            Self::Irl => "IRL",
            Self::Irn => "IRN",
            Self::Irq => "IRQ",
            Self::Isl => "ISL",
            Self::Isr => "ISR",
            Self::Ita => "ITA",
            Self::Jam => "JAM",
            Self::Jey => "JEY",
            Self::Jor => "JOR",
            Self::Jpn => "JPN",
            Self::Kaz => "KAZ",
            Self::Ken => "KEN",
            Self::Kgz => "KGZ",
            Self::Khm => "KHM",
            Self::Kir => "KIR",
            Self::Kna => "KNA",
            Self::Kor => "KOR",
            Self::Kwt => "KWT",
            Self::Lao => "LAO",
            Self::Lbn => "LBN",
            Self::Lbr => "LBR",
            Self::Lby => "LBY",
            Self::Lca => "LCA",
            Self::Lie => "LIE",
            Self::Lka => "LKA",
            Self::Lso => "LSO",
            Self::Ltu => "LTU",
            Self::Lux => "LUX",
            Self::Lva => "LVA",
            Self::Mac => "MAC",
            Self::Maf => "MAF",
            Self::Mar => "MAR",
            Self::Mco => "MCO",
            Self::Mda => "MDA",
            Self::Mdg => "MDG",
            Self::Mdv => "MDV",
            Self::Mex => "MEX",
            Self::Mhl => "MHL",
            Self::Mkd => "MKD",
            Self::Mli => "MLI",
            Self::Mlt => "MLT",
            Self::Mmr => "MMR",
            Self::Mne => "MNE",
            Self::Mng => "MNG",
            Self::Mnp => "MNP",
            Self::Moz => "MOZ",
            Self::Mrt => "MRT",
            Self::Msr => "MSR",
            Self::Mtq => "MTQ",
            Self::Mus => "MUS",
            Self::Mwi => "MWI",
            Self::Mys => "MYS",
            Self::Myt => "MYT",
            Self::Nam => "NAM",
            Self::Ncl => "NCL",
            Self::Ner => "NER",
            Self::Nfk => "NFK",
            Self::Nga => "NGA",
            Self::Nic => "NIC",
            Self::Niu => "NIU",
            Self::Nld => "NLD",
            Self::Nor => "NOR",
            Self::Npl => "NPL",
            Self::Nru => "NRU",
            Self::Nzl => "NZL",
            Self::Omn => "OMN",
            Self::Pak => "PAK",
            Self::Pan => "PAN",
            Self::Pcn => "PCN",
            Self::Per => "PER",
            Self::Phl => "PHL",
            Self::Plw => "PLW",
            Self::Png => "PNG",
            Self::Pol => "POL",
            Self::Pri => "PRI",
            Self::Prk => "PRK",
            Self::Prt => "PRT",
            Self::Pry => "PRY",
            Self::Pyf => "PYF",
            Self::Qat => "QAT",
            Self::Reu => "REU",
            Self::Rou => "ROU",
            Self::Rus => "RUS",
            Self::Rwa => "RWA",
            Self::Sau => "SAU",
            Self::Sdn => "SDN",
            Self::Sen => "SEN",
            Self::Sgp => "SGP",
            Self::Sgs => "SGS",
            Self::Shn => "SHN",
            Self::Sjm => "SJM",
            Self::Slb => "SLB",
            Self::Sle => "SLE",
            Self::Slv => "SLV",
            Self::Smr => "SMR",
            Self::Som => "SOM",
            Self::Spm => "SPM",
            Self::Srb => "SRB",
            Self::Ssd => "SSD",
            Self::Stp => "STP",
            Self::Sur => "SUR",
            Self::Svk => "SVK",
            Self::Svn => "SVN",
            Self::Swe => "SWE",
            Self::Swz => "SWZ",
            Self::Sxm => "SXM",
            Self::Syc => "SYC",
            Self::Syr => "SYR",
            Self::Tca => "TCA",
            Self::Tcd => "TCD",
            Self::Tgo => "TGO",
            Self::Tha => "THA",
            Self::Tjk => "TJK",
            Self::Tkl => "TKL",
            Self::Tkm => "TKM",
            Self::Tls => "TLS",
            Self::Ton => "TON",
            Self::Tto => "TTO",
            Self::Tun => "TUN",
            Self::Tur => "TUR",
            Self::Tuv => "TUV",
            Self::Twn => "TWN",
            Self::Tza => "TZA",
            Self::Uga => "UGA",
            Self::Ukr => "UKR",
            Self::Ury => "URY",
            Self::Usa => "USA",
            Self::Uzb => "UZB",
            Self::Vat => "VAT",
            Self::Vct => "VCT",
            Self::Ven => "VEN",
            Self::Vgb => "VGB",
            Self::Vir => "VIR",
            Self::Vnm => "VNM",
            Self::Vut => "VUT",
            Self::Wlf => "WLF",
            Self::Wsm => "WSM",
            Self::Xkx => "XKX",
            Self::Yem => "YEM",
            Self::Zaf => "ZAF",
            Self::Zmb => "ZMB",
            Self::Zwe => "ZWE",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for CountryIso {
    fn from(value: &str) -> Self {
        match value {
            "ABW" => Self::Abw,
            "AFG" => Self::Afg,
            "AGO" => Self::Ago,
            "AIA" => Self::Aia,
            "ALB" => Self::Alb,
            "AND" => Self::And,
            "ARE" => Self::Are,
            "ARG" => Self::Arg,
            "ARM" => Self::Arm,
            "ASM" => Self::Asm,
            "ATG" => Self::Atg,
            "AUS" => Self::Aus,
            "AUT" => Self::Aut,
            "AZE" => Self::Aze,
            "BDI" => Self::Bdi,
            "BEL" => Self::Bel,
            "BEN" => Self::Ben,
            "BES" => Self::Bes,
            "BFA" => Self::Bfa,
            "BGD" => Self::Bgd,
            "BGR" => Self::Bgr,
            "BHR" => Self::Bhr,
            "BHS" => Self::Bhs,
            "BIH" => Self::Bih,
            "BLM" => Self::Blm,
            "BLR" => Self::Blr,
            "BLZ" => Self::Blz,
            "BMU" => Self::Bmu,
            "BOL" => Self::Bol,
            "BRA" => Self::Bra,
            "BRB" => Self::Brb,
            "BRN" => Self::Brn,
            "BTN" => Self::Btn,
            "BWA" => Self::Bwa,
            "CAF" => Self::Caf,
            "CAN" => Self::Can,
            "CCK" => Self::Cck,
            "CHE" => Self::Che,
            "CHL" => Self::Chl,
            "CHN" => Self::Chn,
            "CIV" => Self::Civ,
            "CMR" => Self::Cmr,
            "COD" => Self::Cod,
            "COG" => Self::Cog,
            "COK" => Self::Cok,
            "COL" => Self::Col,
            "COM" => Self::Com,
            "CPV" => Self::Cpv,
            "CRI" => Self::Cri,
            "CUB" => Self::Cub,
            "CUW" => Self::Cuw,
            "CXR" => Self::Cxr,
            "CYM" => Self::Cym,
            "CYP" => Self::Cyp,
            "CZE" => Self::Cze,
            "DEU" => Self::Deu,
            "DJI" => Self::Dji,
            "DMA" => Self::Dma,
            "DNK" => Self::Dnk,
            "DOM" => Self::Dom,
            "DZA" => Self::Dza,
            "ECU" => Self::Ecu,
            "EGY" => Self::Egy,
            "ERI" => Self::Eri,
            "ESH" => Self::Esh,
            "ESP" => Self::Esp,
            "EST" => Self::Est,
            "ETH" => Self::Eth,
            "FIN" => Self::Fin,
            "FJI" => Self::Fji,
            "FLK" => Self::Flk,
            "FRA" => Self::Fra,
            "FRO" => Self::Fro,
            "FSM" => Self::Fsm,
            "GAB" => Self::Gab,
            "GBR" => Self::Gbr,
            "GEO" => Self::Geo,
            "GGY" => Self::Ggy,
            "GHA" => Self::Gha,
            "GIB" => Self::Gib,
            "GIN" => Self::Gin,
            "GLP" => Self::Glp,
            "GMB" => Self::Gmb,
            "GNB" => Self::Gnb,
            "GNQ" => Self::Gnq,
            "GRC" => Self::Grc,
            "GRD" => Self::Grd,
            "GRL" => Self::Grl,
            "GTM" => Self::Gtm,
            "GUF" => Self::Guf,
            "GUM" => Self::Gum,
            "GUY" => Self::Guy,
            "HKG" => Self::Hkg,
            "HND" => Self::Hnd,
            "HRV" => Self::Hrv,
            "HTI" => Self::Hti,
            "HUN" => Self::Hun,
            "IDN" => Self::Idn,
            "IMN" => Self::Imn,
            "IND" => Self::Ind,
            "IOT" => Self::Iot,
            "IRL" => Self::Irl,
            "IRN" => Self::Irn,
            "IRQ" => Self::Irq,
            "ISL" => Self::Isl,
            "ISR" => Self::Isr,
            "ITA" => Self::Ita,
            "JAM" => Self::Jam,
            "JEY" => Self::Jey,
            "JOR" => Self::Jor,
            "JPN" => Self::Jpn,
            "KAZ" => Self::Kaz,
            "KEN" => Self::Ken,
            "KGZ" => Self::Kgz,
            "KHM" => Self::Khm,
            "KIR" => Self::Kir,
            "KNA" => Self::Kna,
            "KOR" => Self::Kor,
            "KWT" => Self::Kwt,
            "LAO" => Self::Lao,
            "LBN" => Self::Lbn,
            "LBR" => Self::Lbr,
            "LBY" => Self::Lby,
            "LCA" => Self::Lca,
            "LIE" => Self::Lie,
            "LKA" => Self::Lka,
            "LSO" => Self::Lso,
            "LTU" => Self::Ltu,
            "LUX" => Self::Lux,
            "LVA" => Self::Lva,
            "MAC" => Self::Mac,
            "MAF" => Self::Maf,
            "MAR" => Self::Mar,
            "MCO" => Self::Mco,
            "MDA" => Self::Mda,
            "MDG" => Self::Mdg,
            "MDV" => Self::Mdv,
            "MEX" => Self::Mex,
            "MHL" => Self::Mhl,
            "MKD" => Self::Mkd,
            "MLI" => Self::Mli,
            "MLT" => Self::Mlt,
            "MMR" => Self::Mmr,
            "MNE" => Self::Mne,
            "MNG" => Self::Mng,
            "MNP" => Self::Mnp,
            "MOZ" => Self::Moz,
            "MRT" => Self::Mrt,
            "MSR" => Self::Msr,
            "MTQ" => Self::Mtq,
            "MUS" => Self::Mus,
            "MWI" => Self::Mwi,
            "MYS" => Self::Mys,
            "MYT" => Self::Myt,
            "NAM" => Self::Nam,
            "NCL" => Self::Ncl,
            "NER" => Self::Ner,
            "NFK" => Self::Nfk,
            "NGA" => Self::Nga,
            "NIC" => Self::Nic,
            "NIU" => Self::Niu,
            "NLD" => Self::Nld,
            "NOR" => Self::Nor,
            "NPL" => Self::Npl,
            "NRU" => Self::Nru,
            "NZL" => Self::Nzl,
            "OMN" => Self::Omn,
            "PAK" => Self::Pak,
            "PAN" => Self::Pan,
            "PCN" => Self::Pcn,
            "PER" => Self::Per,
            "PHL" => Self::Phl,
            "PLW" => Self::Plw,
            "PNG" => Self::Png,
            "POL" => Self::Pol,
            "PRI" => Self::Pri,
            "PRK" => Self::Prk,
            "PRT" => Self::Prt,
            "PRY" => Self::Pry,
            "PYF" => Self::Pyf,
            "QAT" => Self::Qat,
            "REU" => Self::Reu,
            "ROU" => Self::Rou,
            "RUS" => Self::Rus,
            "RWA" => Self::Rwa,
            "SAU" => Self::Sau,
            "SDN" => Self::Sdn,
            "SEN" => Self::Sen,
            "SGP" => Self::Sgp,
            "SGS" => Self::Sgs,
            "SHN" => Self::Shn,
            "SJM" => Self::Sjm,
            "SLB" => Self::Slb,
            "SLE" => Self::Sle,
            "SLV" => Self::Slv,
            "SMR" => Self::Smr,
            "SOM" => Self::Som,
            "SPM" => Self::Spm,
            "SRB" => Self::Srb,
            "SSD" => Self::Ssd,
            "STP" => Self::Stp,
            "SUR" => Self::Sur,
            "SVK" => Self::Svk,
            "SVN" => Self::Svn,
            "SWE" => Self::Swe,
            "SWZ" => Self::Swz,
            "SXM" => Self::Sxm,
            "SYC" => Self::Syc,
            "SYR" => Self::Syr,
            "TCA" => Self::Tca,
            "TCD" => Self::Tcd,
            "TGO" => Self::Tgo,
            "THA" => Self::Tha,
            "TJK" => Self::Tjk,
            "TKL" => Self::Tkl,
            "TKM" => Self::Tkm,
            "TLS" => Self::Tls,
            "TON" => Self::Ton,
            "TTO" => Self::Tto,
            "TUN" => Self::Tun,
            "TUR" => Self::Tur,
            "TUV" => Self::Tuv,
            "TWN" => Self::Twn,
            "TZA" => Self::Tza,
            "UGA" => Self::Uga,
            "UKR" => Self::Ukr,
            "URY" => Self::Ury,
            "USA" => Self::Usa,
            "UZB" => Self::Uzb,
            "VAT" => Self::Vat,
            "VCT" => Self::Vct,
            "VEN" => Self::Ven,
            "VGB" => Self::Vgb,
            "VIR" => Self::Vir,
            "VNM" => Self::Vnm,
            "VUT" => Self::Vut,
            "WLF" => Self::Wlf,
            "WSM" => Self::Wsm,
            "XKX" => Self::Xkx,
            "YEM" => Self::Yem,
            "ZAF" => Self::Zaf,
            "ZMB" => Self::Zmb,
            "ZWE" => Self::Zwe,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for CountryIso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(CountryIso);

/// A value of `country_iso_2`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CountryIso2 {
    /// "AD"
    Ad,
    /// "AE"
    Ae,
    /// "AF"
    Af,
    /// "AG"
    Ag,
    /// "AI"
    Ai,
    /// "AL"
    Al,
    /// "AM"
    Am,
    /// "AO"
    Ao,
    /// "AR"
    Ar,
    /// "AS"
    As,
    /// "AT"
    At,
    /// "AU"
    Au,
    /// "AW"
    Aw,
    /// "AZ"
    Az,
    /// "BA"
    Ba,
    /// "BB"
    Bb,
    /// "BD"
    Bd,
    /// "BE"
    Be,
    /// "BF"
    Bf,
    /// "BG"
    Bg,
    /// "BH"
    Bh,
    /// "BI"
    Bi,
    /// "BJ"
    Bj,
    /// "BL"
    Bl,
    /// "BM"
    Bm,
    /// "BN"
    Bn,
    /// "BO"
    Bo,
    /// "BQ"
    Bq,
    /// "BR"
    Br,
    /// "BS"
    Bs,
    /// "BT"
    Bt,
    /// "BW"
    Bw,
    /// "BY"
    By,
    /// "BZ"
    Bz,
    /// "CA"
    Ca,
    /// "CC"
    Cc,
    /// "CD"
    Cd,
    /// "CF"
    Cf,
    /// "CG"
    Cg,
    /// "CH"
    Ch,
    /// "CI"
    Ci,
    /// "CK"
    Ck,
    /// "CL"
    Cl,
    /// "CM"
    Cm,
    /// "CN"
    Cn,
    /// "CO"
    Co,
    /// "CR"
    Cr,
    /// "CU"
    Cu,
    /// "CV"
    Cv,
    /// "CW"
    Cw,
    /// "CX"
    Cx,
    /// "CY"
    Cy,
    /// "CZ"
    Cz,
    /// "DE"
    De,
    /// "DJ"
    Dj,
    /// "DK"
    Dk,
    /// "DM"
    Dm,
    /// "DO"
    Do,
    /// "DZ"
    Dz,
    /// "EC"
    Ec,
    /// "EE"
    Ee,
    /// "EG"
    Eg,
    /// "EH"
    Eh,
    /// "ER"
    Er,
    /// "ES"
    Es,
    /// "ET"
    Et,
    /// "FI"
    Fi,
    /// "FJ"
    Fj,
    /// "FK"
    Fk,
    /// "FM"
    Fm,
    /// "FO"
    Fo,
    /// "FR"
    Fr,
    /// "GA"
    Ga,
    /// "GB"
    Gb,
    /// "GD"
    Gd,
    /// "GE"
    Ge,
    /// "GF"
    Gf,
    /// "GG"
    Gg,
    /// "GH"
    Gh,
    /// "GI"
    Gi,
    /// "GL"
    Gl,
    /// "GM"
    Gm,
    /// "GN"
    Gn,
    /// "GP"
    Gp,
    /// "GQ"
    Gq,
    /// "GR"
    Gr,
    /// "GS"
    Gs,
    /// "GT"
    Gt,
    /// "GU"
    Gu,
    /// "GW"
    Gw,
    /// "GY"
    Gy,
    /// "HK"
    Hk,
    /// "HN"
    Hn,
    /// "HR"
    Hr,
    /// "HT"
    Ht,
    /// "HU"
    Hu,
    /// "ID"
    Id,
    /// "IE"
    Ie,
    /// "IL"
    Il,
    /// "IM"
    Im,
    /// "IN"
    In,
    /// "IO"
    Io,
    /// "IQ"
    Iq,
    /// "IR"
    Ir,
    /// "IS"
    Is,
    /// "IT"
    It,
    /// "JE"
    Je,
    /// "JM"
    Jm,
    /// "JO"
    Jo,
    /// "JP"
    Jp,
    /// "KE"
    Ke,
    /// "KG"
    Kg,
    /// "KH"
    Kh,
    /// "KI"
    Ki,
    /// "KM"
    Km,
    /// "KN"
    Kn,
    /// "KP"
    Kp,
    /// "KR"
    Kr,
    /// "KW"
    Kw,
    /// "KY"
    Ky,
    /// "KZ"
    Kz,
    /// "LA"
    La,
    /// "LB"
    Lb,
    /// "LC"
    Lc,
    /// "LI"
    Li,
    /// "LK"
    Lk,
    /// "LR"
    Lr,
    /// "LS"
    Ls,
    /// "LT"
    Lt,
    /// "LU"
    Lu,
    /// "LV"
    Lv,
    /// "LY"
    Ly,
    /// "MA"
    Ma,
    /// "MC"
    Mc,
    /// "MD"
    Md,
    /// "ME"
    Me,
    /// "MF"
    Mf,
    /// "MG"
    Mg,
    /// "MH"
    Mh,
    /// "MK"
    Mk,
    /// "ML"
    Ml,
    /// "MM"
    Mm,
    /// "MN"
    Mn,
    /// "MO"
    Mo,
    /// "MP"
    Mp,
    /// "MQ"
    Mq,
    /// "MR"
    Mr,
    /// "MS"
    Ms,
    /// "MT"
    Mt,
    /// "MU"
    Mu,
    /// "MV"
    Mv,
    /// "MW"
    Mw,
    /// "MX"
    Mx,
    /// "MY"
    My,
    /// "MZ"
    Mz,
    /// "NA"
    Na,
    /// "NC"
    Nc,
    /// "NE"
    Ne,
    /// "NF"
    Nf,
    /// "NG"
    Ng,
    /// "NI"
    Ni,
    /// "NL"
    Nl,
    /// "NO"
    No,
    /// "NP"
    Np,
    /// "NR"
    Nr,
    /// "NU"
    Nu,
    /// "NZ"
    Nz,
    /// "OM"
    Om,
    /// "PA"
    Pa,
    /// "PE"
    Pe,
    /// "PF"
    Pf,
    /// "PG"
    Pg,
    /// "PH"
    Ph,
    /// "PK"
    Pk,
    /// "PL"
    Pl,
    /// "PM"
    Pm,
    /// "PN"
    Pn,
    /// "PR"
    Pr,
    /// "PT"
    Pt,
    /// "PW"
    Pw,
    /// "PY"
    Py,
    /// "QA"
    Qa,
    /// "RE"
    Re,
    /// "RO"
    Ro,
    /// "RS"
    Rs,
    /// "RU"
    Ru,
    /// "RW"
    Rw,
    /// "SA"
    Sa,
    /// "SB"
    Sb,
    /// "SC"
    Sc,
    /// "SD"
    Sd,
    /// "SE"
    Se,
    /// "SG"
    Sg,
    /// "SH"
    Sh,
    /// "SI"
    Si,
    /// "SJ"
    Sj,
    /// "SK"
    Sk,
    /// "SL"
    Sl,
    /// "SM"
    Sm,
    /// "SN"
    Sn,
    /// "SO"
    So,
    /// "SR"
    Sr,
    /// "SS"
    Ss,
    /// "ST"
    St,
    /// "SV"
    Sv,
    /// "SX"
    Sx,
    /// "SY"
    Sy,
    /// "SZ"
    Sz,
    /// "TC"
    Tc,
    /// "TD"
    Td,
    /// "TG"
    Tg,
    /// "TH"
    Th,
    /// "TJ"
    Tj,
    /// "TK"
    Tk,
    /// "TL"
    Tl,
    /// "TM"
    Tm,
    /// "TN"
    Tn,
    /// "TO"
    To,
    /// "TR"
    Tr,
    /// "TT"
    Tt,
    /// "TV"
    Tv,
    /// "TW"
    Tw,
    /// "TZ"
    Tz,
    /// "UA"
    Ua,
    /// "UG"
    Ug,
    /// "US"
    Us,
    /// "UY"
    Uy,
    /// "UZ"
    Uz,
    /// "VA"
    Va,
    /// "VC"
    Vc,
    /// "VE"
    Ve,
    /// "VG"
    Vg,
    /// "VI"
    Vi,
    /// "VN"
    Vn,
    /// "VU"
    Vu,
    /// "WF"
    Wf,
    /// "WS"
    Ws,
    /// "XK"
    Xk,
    /// "YE"
    Ye,
    /// "YT"
    Yt,
    /// "ZA"
    Za,
    /// "ZM"
    Zm,
    /// "ZW"
    Zw,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl CountryIso2 {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ad => "AD",
            Self::Ae => "AE",
            Self::Af => "AF",
            Self::Ag => "AG",
            Self::Ai => "AI",
            Self::Al => "AL",
            Self::Am => "AM",
            Self::Ao => "AO",
            Self::Ar => "AR",
            Self::As => "AS",
            Self::At => "AT",
            Self::Au => "AU",
            Self::Aw => "AW",
            Self::Az => "AZ",
            Self::Ba => "BA",
            Self::Bb => "BB",
            Self::Bd => "BD",
            Self::Be => "BE",
            Self::Bf => "BF",
            Self::Bg => "BG",
            Self::Bh => "BH",
            Self::Bi => "BI",
            Self::Bj => "BJ",
            Self::Bl => "BL",
            Self::Bm => "BM",
            Self::Bn => "BN",
            Self::Bo => "BO",
            Self::Bq => "BQ",
            Self::Br => "BR",
            Self::Bs => "BS",
            Self::Bt => "BT",
            Self::Bw => "BW",
            Self::By => "BY",
            Self::Bz => "BZ",
            Self::Ca => "CA",
            Self::Cc => "CC",
            Self::Cd => "CD",
            Self::Cf => "CF",
            Self::Cg => "CG",
            Self::Ch => "CH",
            Self::Ci => "CI",
            Self::Ck => "CK",
            Self::Cl => "CL",
            Self::Cm => "CM",
            Self::Cn => "CN",
            Self::Co => "CO",
            Self::Cr => "CR",
            Self::Cu => "CU",
            Self::Cv => "CV",
            Self::Cw => "CW",
            Self::Cx => "CX",
            Self::Cy => "CY",
            Self::Cz => "CZ",
            Self::De => "DE",
            Self::Dj => "DJ",
            Self::Dk => "DK",
            Self::Dm => "DM",
            Self::Do => "DO",
            Self::Dz => "DZ",
            Self::Ec => "EC",
            Self::Ee => "EE",
            Self::Eg => "EG",
            Self::Eh => "EH",
            Self::Er => "ER",
            Self::Es => "ES",
            Self::Et => "ET",
            Self::Fi => "FI",
            Self::Fj => "FJ",
            Self::Fk => "FK",
            Self::Fm => "FM",
            Self::Fo => "FO",
            Self::Fr => "FR",
            Self::Ga => "GA",
            Self::Gb => "GB",
            Self::Gd => "GD",
            Self::Ge => "GE",
            Self::Gf => "GF",
            Self::Gg => "GG",
            Self::Gh => "GH",
            Self::Gi => "GI",
            Self::Gl => "GL",
            Self::Gm => "GM",
            Self::Gn => "GN",
            Self::Gp => "GP",
            Self::Gq => "GQ",
            Self::Gr => "GR",
            Self::Gs => "GS",
            Self::Gt => "GT",
            Self::Gu => "GU",
            Self::Gw => "GW",
            Self::Gy => "GY",
            Self::Hk => "HK",
            Self::Hn => "HN",
            Self::Hr => "HR",
            Self::Ht => "HT",
            Self::Hu => "HU",
            Self::Id => "ID",
            Self::Ie => "IE",
            Self::Il => "IL",
            Self::Im => "IM",
            Self::In => "IN",
            Self::Io => "IO",
            Self::Iq => "IQ",
            Self::Ir => "IR",
            Self::Is => "IS",
            Self::It => "IT",
            Self::Je => "JE",
            Self::Jm => "JM",
            Self::Jo => "JO",
            Self::Jp => "JP",
            Self::Ke => "KE",
            Self::Kg => "KG",
            Self::Kh => "KH",
            Self::Ki => "KI",
            Self::Km => "KM",
            Self::Kn => "KN",
            Self::Kp => "KP",
            Self::Kr => "KR",
            Self::Kw => "KW",
            Self::Ky => "KY",
            Self::Kz => "KZ",
            Self::La => "LA",
            Self::Lb => "LB",
            Self::Lc => "LC",
            Self::Li => "LI",
            Self::Lk => "LK",
            Self::Lr => "LR",
            Self::Ls => "LS",
            Self::Lt => "LT",
            Self::Lu => "LU",
            Self::Lv => "LV",
            Self::Ly => "LY",
            Self::Ma => "MA",
            Self::Mc => "MC",
            Self::Md => "MD",
            Self::Me => "ME",
            Self::Mf => "MF",
            Self::Mg => "MG",
            Self::Mh => "MH",
            Self::Mk => "MK",
            Self::Ml => "ML",
            Self::Mm => "MM",
            Self::Mn => "MN",
            Self::Mo => "MO",
            Self::Mp => "MP",
            Self::Mq => "MQ",
            Self::Mr => "MR",
            Self::Ms => "MS",
            Self::Mt => "MT",
            Self::Mu => "MU",
            Self::Mv => "MV",
            Self::Mw => "MW",
            Self::Mx => "MX",
            Self::My => "MY",
            Self::Mz => "MZ",
            Self::Na => "NA",
            Self::Nc => "NC",
            Self::Ne => "NE",
            Self::Nf => "NF",
            Self::Ng => "NG",
            Self::Ni => "NI",
            Self::Nl => "NL",
            Self::No => "NO",
            Self::Np => "NP",
            Self::Nr => "NR",
            Self::Nu => "NU",
            Self::Nz => "NZ",
            Self::Om => "OM",
            Self::Pa => "PA",
            Self::Pe => "PE",
            Self::Pf => "PF",
            Self::Pg => "PG",
            Self::Ph => "PH",
            Self::Pk => "PK",
            Self::Pl => "PL",
            Self::Pm => "PM",
            Self::Pn => "PN",
            Self::Pr => "PR",
            Self::Pt => "PT",
            Self::Pw => "PW",
            Self::Py => "PY",
            Self::Qa => "QA",
            Self::Re => "RE",
            Self::Ro => "RO",
            Self::Rs => "RS",
            Self::Ru => "RU",
            Self::Rw => "RW",
            Self::Sa => "SA",
            Self::Sb => "SB",
            Self::Sc => "SC",
            Self::Sd => "SD",
            Self::Se => "SE",
            Self::Sg => "SG",
            Self::Sh => "SH",
            Self::Si => "SI",
            Self::Sj => "SJ",
            Self::Sk => "SK",
            Self::Sl => "SL",
            Self::Sm => "SM",
            Self::Sn => "SN",
            Self::So => "SO",
            Self::Sr => "SR",
            Self::Ss => "SS",
            Self::St => "ST",
            Self::Sv => "SV",
            Self::Sx => "SX",
            Self::Sy => "SY",
            Self::Sz => "SZ",
            Self::Tc => "TC",
            Self::Td => "TD",
            Self::Tg => "TG",
            Self::Th => "TH",
            Self::Tj => "TJ",
            Self::Tk => "TK",
            Self::Tl => "TL",
            Self::Tm => "TM",
            Self::Tn => "TN",
            Self::To => "TO",
            Self::Tr => "TR",
            Self::Tt => "TT",
            Self::Tv => "TV",
            Self::Tw => "TW",
            Self::Tz => "TZ",
            Self::Ua => "UA",
            Self::Ug => "UG",
            Self::Us => "US",
            Self::Uy => "UY",
            Self::Uz => "UZ",
            Self::Va => "VA",
            Self::Vc => "VC",
            Self::Ve => "VE",
            Self::Vg => "VG",
            Self::Vi => "VI",
            Self::Vn => "VN",
            Self::Vu => "VU",
            Self::Wf => "WF",
            Self::Ws => "WS",
            Self::Xk => "XK",
            Self::Ye => "YE",
            Self::Yt => "YT",
            Self::Za => "ZA",
            Self::Zm => "ZM",
            Self::Zw => "ZW",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for CountryIso2 {
    fn from(value: &str) -> Self {
        match value {
            "AD" => Self::Ad,
            "AE" => Self::Ae,
            "AF" => Self::Af,
            "AG" => Self::Ag,
            "AI" => Self::Ai,
            "AL" => Self::Al,
            "AM" => Self::Am,
            "AO" => Self::Ao,
            "AR" => Self::Ar,
            "AS" => Self::As,
            "AT" => Self::At,
            "AU" => Self::Au,
            "AW" => Self::Aw,
            "AZ" => Self::Az,
            "BA" => Self::Ba,
            "BB" => Self::Bb,
            "BD" => Self::Bd,
            "BE" => Self::Be,
            "BF" => Self::Bf,
            "BG" => Self::Bg,
            "BH" => Self::Bh,
            "BI" => Self::Bi,
            "BJ" => Self::Bj,
            "BL" => Self::Bl,
            "BM" => Self::Bm,
            "BN" => Self::Bn,
            "BO" => Self::Bo,
            "BQ" => Self::Bq,
            "BR" => Self::Br,
            "BS" => Self::Bs,
            "BT" => Self::Bt,
            "BW" => Self::Bw,
            "BY" => Self::By,
            "BZ" => Self::Bz,
            "CA" => Self::Ca,
            "CC" => Self::Cc,
            "CD" => Self::Cd,
            "CF" => Self::Cf,
            "CG" => Self::Cg,
            "CH" => Self::Ch,
            "CI" => Self::Ci,
            "CK" => Self::Ck,
            "CL" => Self::Cl,
            "CM" => Self::Cm,
            "CN" => Self::Cn,
            "CO" => Self::Co,
            "CR" => Self::Cr,
            "CU" => Self::Cu,
            "CV" => Self::Cv,
            "CW" => Self::Cw,
            "CX" => Self::Cx,
            "CY" => Self::Cy,
            "CZ" => Self::Cz,
            "DE" => Self::De,
            "DJ" => Self::Dj,
            "DK" => Self::Dk,
            "DM" => Self::Dm,
            "DO" => Self::Do,
            "DZ" => Self::Dz,
            "EC" => Self::Ec,
            "EE" => Self::Ee,
            "EG" => Self::Eg,
            "EH" => Self::Eh,
            "ER" => Self::Er,
            "ES" => Self::Es,
            "ET" => Self::Et,
            "FI" => Self::Fi,
            "FJ" => Self::Fj,
            "FK" => Self::Fk,
            "FM" => Self::Fm,
            "FO" => Self::Fo,
            "FR" => Self::Fr,
            "GA" => Self::Ga,
            "GB" => Self::Gb,
            "GD" => Self::Gd,
            "GE" => Self::Ge,
            "GF" => Self::Gf,
            "GG" => Self::Gg,
            "GH" => Self::Gh,
            "GI" => Self::Gi,
            "GL" => Self::Gl,
            "GM" => Self::Gm,
            "GN" => Self::Gn,
            "GP" => Self::Gp,
            "GQ" => Self::Gq,
            "GR" => Self::Gr,
            "GS" => Self::Gs,
            "GT" => Self::Gt,
            "GU" => Self::Gu,
            "GW" => Self::Gw,
            "GY" => Self::Gy,
            "HK" => Self::Hk,
            "HN" => Self::Hn,
            "HR" => Self::Hr,
            "HT" => Self::Ht,
            "HU" => Self::Hu,
            "ID" => Self::Id,
            "IE" => Self::Ie,
            "IL" => Self::Il,
            "IM" => Self::Im,
            "IN" => Self::In,
            "IO" => Self::Io,
            "IQ" => Self::Iq,
            "IR" => Self::Ir,
            "IS" => Self::Is,
            "IT" => Self::It,
            "JE" => Self::Je,
            "JM" => Self::Jm,
            "JO" => Self::Jo,
            "JP" => Self::Jp,
            "KE" => Self::Ke,
            "KG" => Self::Kg,
            "KH" => Self::Kh,
            "KI" => Self::Ki,
            "KM" => Self::Km,
            "KN" => Self::Kn,
            "KP" => Self::Kp,
            "KR" => Self::Kr,
            "KW" => Self::Kw,
            "KY" => Self::Ky,
            "KZ" => Self::Kz,
            "LA" => Self::La,
            "LB" => Self::Lb,
            "LC" => Self::Lc,
            "LI" => Self::Li,
            "LK" => Self::Lk,
            "LR" => Self::Lr,
            "LS" => Self::Ls,
            "LT" => Self::Lt,
            "LU" => Self::Lu,
            "LV" => Self::Lv,
            "LY" => Self::Ly,
            "MA" => Self::Ma,
            "MC" => Self::Mc,
            "MD" => Self::Md,
            "ME" => Self::Me,
            "MF" => Self::Mf,
            "MG" => Self::Mg,
            "MH" => Self::Mh,
            "MK" => Self::Mk,
            "ML" => Self::Ml,
            "MM" => Self::Mm,
            "MN" => Self::Mn,
            "MO" => Self::Mo,
            "MP" => Self::Mp,
            "MQ" => Self::Mq,
            "MR" => Self::Mr,
            "MS" => Self::Ms,
            "MT" => Self::Mt,
            "MU" => Self::Mu,
            "MV" => Self::Mv,
            "MW" => Self::Mw,
            "MX" => Self::Mx,
            "MY" => Self::My,
            "MZ" => Self::Mz,
            "NA" => Self::Na,
            "NC" => Self::Nc,
            "NE" => Self::Ne,
            "NF" => Self::Nf,
            "NG" => Self::Ng,
            "NI" => Self::Ni,
            "NL" => Self::Nl,
            "NO" => Self::No,
            "NP" => Self::Np,
            "NR" => Self::Nr,
            "NU" => Self::Nu,
            "NZ" => Self::Nz,
            "OM" => Self::Om,
            "PA" => Self::Pa,
            "PE" => Self::Pe,
            "PF" => Self::Pf,
            "PG" => Self::Pg,
            "PH" => Self::Ph,
            "PK" => Self::Pk,
            "PL" => Self::Pl,
            "PM" => Self::Pm,
            "PN" => Self::Pn,
            "PR" => Self::Pr,
            "PT" => Self::Pt,
            "PW" => Self::Pw,
            "PY" => Self::Py,
            "QA" => Self::Qa,
            "RE" => Self::Re,
            "RO" => Self::Ro,
            "RS" => Self::Rs,
            "RU" => Self::Ru,
            "RW" => Self::Rw,
            "SA" => Self::Sa,
            "SB" => Self::Sb,
            "SC" => Self::Sc,
            "SD" => Self::Sd,
            "SE" => Self::Se,
            "SG" => Self::Sg,
            "SH" => Self::Sh,
            "SI" => Self::Si,
            "SJ" => Self::Sj,
            "SK" => Self::Sk,
            "SL" => Self::Sl,
            "SM" => Self::Sm,
            "SN" => Self::Sn,
            "SO" => Self::So,
            "SR" => Self::Sr,
            "SS" => Self::Ss,
            "ST" => Self::St,
            "SV" => Self::Sv,
            "SX" => Self::Sx,
            "SY" => Self::Sy,
            "SZ" => Self::Sz,
            "TC" => Self::Tc,
            "TD" => Self::Td,
            "TG" => Self::Tg,
            "TH" => Self::Th,
            "TJ" => Self::Tj,
            "TK" => Self::Tk,
            "TL" => Self::Tl,
            "TM" => Self::Tm,
            "TN" => Self::Tn,
            "TO" => Self::To,
            "TR" => Self::Tr,
            "TT" => Self::Tt,
            "TV" => Self::Tv,
            "TW" => Self::Tw,
            "TZ" => Self::Tz,
            "UA" => Self::Ua,
            "UG" => Self::Ug,
            "US" => Self::Us,
            "UY" => Self::Uy,
            "UZ" => Self::Uz,
            "VA" => Self::Va,
            "VC" => Self::Vc,
            "VE" => Self::Ve,
            "VG" => Self::Vg,
            "VI" => Self::Vi,
            "VN" => Self::Vn,
            "VU" => Self::Vu,
            "WF" => Self::Wf,
            "WS" => Self::Ws,
            "XK" => Self::Xk,
            "YE" => Self::Ye,
            "YT" => Self::Yt,
            "ZA" => Self::Za,
            "ZM" => Self::Zm,
            "ZW" => Self::Zw,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for CountryIso2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(CountryIso2);

/// A value of `dataset`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Dataset {
    /// "ab"
    Ab,
    /// "abp"
    Abp,
    /// "ban"
    Ban,
    /// "bev"
    Bev,
    /// "cannar"
    Cannar,
    /// "ecad"
    Ecad,
    /// "ecaf"
    Ecaf,
    /// "fodbosa"
    Fodbosa,
    /// "gnaf"
    Gnaf,
    /// "hereap"
    Hereap,
    /// "hereee"
    Hereee,
    /// "herehk"
    Herehk,
    /// "herei"
    Herei,
    /// "herem"
    Herem,
    /// "heremea"
    Heremea,
    /// "heremeas"
    Heremeas,
    /// "herena"
    Herena,
    /// "hereo"
    Hereo,
    /// "heresa"
    Heresa,
    /// "heret"
    Heret,
    /// "herewe"
    Herewe,
    /// "kadaster"
    Kadaster,
    /// "kartverket"
    Kartverket,
    /// "mois"
    Mois,
    /// "mr"
    Mr,
    /// "nyb"
    Nyb,
    /// "paf"
    Paf,
    /// "pafa"
    Pafa,
    /// "pafw"
    Pafw,
    /// "sdfi"
    Sdfi,
    /// "serp"
    Serp,
    /// "swt"
    Swt,
    /// "upujp"
    Upujp,
    /// "usps"
    Usps,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Dataset {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ab => "ab",
            Self::Abp => "abp",
            Self::Ban => "ban",
            Self::Bev => "bev",
            Self::Cannar => "cannar",
            Self::Ecad => "ecad",
            Self::Ecaf => "ecaf",
            Self::Fodbosa => "fodbosa",
            Self::Gnaf => "gnaf",
            Self::Hereap => "hereap",
            Self::Hereee => "hereee",
            Self::Herehk => "herehk",
            Self::Herei => "herei",
            Self::Herem => "herem",
            Self::Heremea => "heremea",
            Self::Heremeas => "heremeas",
            Self::Herena => "herena",
            Self::Hereo => "hereo",
            Self::Heresa => "heresa",
            Self::Heret => "heret",
            Self::Herewe => "herewe",
            Self::Kadaster => "kadaster",
            Self::Kartverket => "kartverket",
            Self::Mois => "mois",
            Self::Mr => "mr",
            Self::Nyb => "nyb",
            Self::Paf => "paf",
            Self::Pafa => "pafa",
            Self::Pafw => "pafw",
            Self::Sdfi => "sdfi",
            Self::Serp => "serp",
            Self::Swt => "swt",
            Self::Upujp => "upujp",
            Self::Usps => "usps",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Dataset {
    fn from(value: &str) -> Self {
        match value {
            "ab" => Self::Ab,
            "abp" => Self::Abp,
            "ban" => Self::Ban,
            "bev" => Self::Bev,
            "cannar" => Self::Cannar,
            "ecad" => Self::Ecad,
            "ecaf" => Self::Ecaf,
            "fodbosa" => Self::Fodbosa,
            "gnaf" => Self::Gnaf,
            "hereap" => Self::Hereap,
            "hereee" => Self::Hereee,
            "herehk" => Self::Herehk,
            "herei" => Self::Herei,
            "herem" => Self::Herem,
            "heremea" => Self::Heremea,
            "heremeas" => Self::Heremeas,
            "herena" => Self::Herena,
            "hereo" => Self::Hereo,
            "heresa" => Self::Heresa,
            "heret" => Self::Heret,
            "herewe" => Self::Herewe,
            "kadaster" => Self::Kadaster,
            "kartverket" => Self::Kartverket,
            "mois" => Self::Mois,
            "mr" => Self::Mr,
            "nyb" => Self::Nyb,
            "paf" => Self::Paf,
            "pafa" => Self::Pafa,
            "pafw" => Self::Pafw,
            "sdfi" => Self::Sdfi,
            "serp" => Self::Serp,
            "swt" => Self::Swt,
            "upujp" => Self::Upujp,
            "usps" => Self::Usps,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Dataset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Dataset);

/// A value of `feature_class`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FeatureClass {
    /// "A"
    A,
    /// "P"
    P,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl FeatureClass {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::A => "A",
            Self::P => "P",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for FeatureClass {
    fn from(value: &str) -> Self {
        match value {
            "A" => Self::A,
            "P" => Self::P,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for FeatureClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(FeatureClass);

/// A value of `government_building_indicator`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GovernmentBuildingIndicator {
    /// ""
    Empty,
    /// "A"
    A,
    /// "B"
    B,
    /// "C"
    C,
    /// "D"
    D,
    /// "E"
    E,
    /// "F"
    F,
    /// "G"
    G,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl GovernmentBuildingIndicator {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for GovernmentBuildingIndicator {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "A" => Self::A,
            "B" => Self::B,
            "C" => Self::C,
            "D" => Self::D,
            "E" => Self::E,
            "F" => Self::F,
            "G" => Self::G,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for GovernmentBuildingIndicator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(GovernmentBuildingIndicator);

/// A value of `holiday_home`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HolidayHome {
    /// ""
    Empty,
    /// "N"
    N,
    /// "Y"
    Y,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl HolidayHome {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::N => "N",
            Self::Y => "Y",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for HolidayHome {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "N" => Self::N,
            "Y" => Self::Y,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for HolidayHome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(HolidayHome);

/// A value of `lacs_status_indicator`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LacsStatusIndicator {
    /// ""
    Empty,
    /// "L"
    L,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl LacsStatusIndicator {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::L => "L",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for LacsStatusIndicator {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "L" => Self::L,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for LacsStatusIndicator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(LacsStatusIndicator);

/// A value of `language`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Language {
    /// "ar"
    Ar,
    /// "as"
    As,
    /// "az"
    Az,
    /// "be"
    Be,
    /// "bg"
    Bg,
    /// "bn"
    Bn,
    /// "bs"
    Bs,
    /// "ca"
    Ca,
    /// "cs"
    Cs,
    /// "cy"
    Cy,
    /// "da"
    Da,
    /// "de"
    De,
    /// "el"
    El,
    /// "en"
    En,
    /// "es"
    Es,
    /// "et"
    Et,
    /// "eu"
    Eu,
    /// "fi"
    Fi,
    /// "fo"
    Fo,
    /// "fr"
    Fr,
    /// "ga"
    Ga,
    /// "gl"
    Gl,
    /// "gn"
    Gn,
    /// "he"
    He,
    /// "hi"
    Hi,
    /// "hr"
    Hr,
    /// "hu"
    Hu,
    /// "hy"
    Hy,
    /// "id"
    Id,
    /// "is"
    Is,
    /// "it"
    It,
    /// "ja"
    Ja,
    /// "ka"
    Ka,
    /// "kk"
    Kk,
    /// "km"
    Km,
    /// "kn"
    Kn,
    /// "ko"
    Ko,
    /// "lt"
    Lt,
    /// "lv"
    Lv,
    /// "mk"
    Mk,
    /// "mn"
    Mn,
    /// "ms"
    Ms,
    /// "mt"
    Mt,
    /// "my"
    My,
    /// "nl"
    Nl,
    /// "no"
    No,
    /// "pl"
    Pl,
    /// "pt"
    Pt,
    /// "rm"
    Rm,
    /// "ro"
    Ro,
    /// "ru"
    Ru,
    /// "sk"
    Sk,
    /// "sl"
    Sl,
    /// "sq"
    Sq,
    /// "sr"
    Sr,
    /// "sv"
    Sv,
    /// "ta"
    Ta,
    /// "th"
    Th,
    /// "tr"
    Tr,
    /// "uk"
    Uk,
    /// "uz"
    Uz,
    /// "vi"
    Vi,
    /// "wa"
    Wa,
    /// "zh"
    Zh,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Language {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ar => "ar",
            Self::As => "as",
            Self::Az => "az",
            Self::Be => "be",
            Self::Bg => "bg",
            Self::Bn => "bn",
            Self::Bs => "bs",
            Self::Ca => "ca",
            Self::Cs => "cs",
            Self::Cy => "cy",
            Self::Da => "da",
            Self::De => "de",
            Self::El => "el",
            Self::En => "en",
            Self::Es => "es",
            Self::Et => "et",
            Self::Eu => "eu",
            Self::Fi => "fi",
            Self::Fo => "fo",
            Self::Fr => "fr",
            Self::Ga => "ga",
            Self::Gl => "gl",
            Self::Gn => "gn",
            Self::He => "he",
            Self::Hi => "hi",
            Self::Hr => "hr",
            Self::Hu => "hu",
            Self::Hy => "hy",
            Self::Id => "id",
            Self::Is => "is",
            Self::It => "it",
            Self::Ja => "ja",
            Self::Ka => "ka",
            Self::Kk => "kk",
            Self::Km => "km",
            Self::Kn => "kn",
            Self::Ko => "ko",
            Self::Lt => "lt",
            Self::Lv => "lv",
            Self::Mk => "mk",
            Self::Mn => "mn",
            Self::Ms => "ms",
            Self::Mt => "mt",
            Self::My => "my",
            Self::Nl => "nl",
            Self::No => "no",
            Self::Pl => "pl",
            Self::Pt => "pt",
            Self::Rm => "rm",
            Self::Ro => "ro",
            Self::Ru => "ru",
            Self::Sk => "sk",
            Self::Sl => "sl",
            Self::Sq => "sq",
            Self::Sr => "sr",
            Self::Sv => "sv",
            Self::Ta => "ta",
            Self::Th => "th",
            Self::Tr => "tr",
            Self::Uk => "uk",
            Self::Uz => "uz",
            Self::Vi => "vi",
            Self::Wa => "wa",
            Self::Zh => "zh",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Language {
    fn from(value: &str) -> Self {
        match value {
            "ar" => Self::Ar,
            "as" => Self::As,
            "az" => Self::Az,
            "be" => Self::Be,
            "bg" => Self::Bg,
            "bn" => Self::Bn,
            "bs" => Self::Bs,
            "ca" => Self::Ca,
            "cs" => Self::Cs,
            "cy" => Self::Cy,
            "da" => Self::Da,
            "de" => Self::De,
            "el" => Self::El,
            "en" => Self::En,
            "es" => Self::Es,
            "et" => Self::Et,
            "eu" => Self::Eu,
            "fi" => Self::Fi,
            "fo" => Self::Fo,
            "fr" => Self::Fr,
            "ga" => Self::Ga,
            "gl" => Self::Gl,
            "gn" => Self::Gn,
            "he" => Self::He,
            "hi" => Self::Hi,
            "hr" => Self::Hr,
            "hu" => Self::Hu,
            "hy" => Self::Hy,
            "id" => Self::Id,
            "is" => Self::Is,
            "it" => Self::It,
            "ja" => Self::Ja,
            "ka" => Self::Ka,
            "kk" => Self::Kk,
            "km" => Self::Km,
            "kn" => Self::Kn,
            "ko" => Self::Ko,
            "lt" => Self::Lt,
            "lv" => Self::Lv,
            "mk" => Self::Mk,
            "mn" => Self::Mn,
            "ms" => Self::Ms,
            "mt" => Self::Mt,
            "my" => Self::My,
            "nl" => Self::Nl,
            "no" => Self::No,
            "pl" => Self::Pl,
            "pt" => Self::Pt,
            "rm" => Self::Rm,
            "ro" => Self::Ro,
            "ru" => Self::Ru,
            "sk" => Self::Sk,
            "sl" => Self::Sl,
            "sq" => Self::Sq,
            "sr" => Self::Sr,
            "sv" => Self::Sv,
            "ta" => Self::Ta,
            "th" => Self::Th,
            "tr" => Self::Tr,
            "uk" => Self::Uk,
            "uz" => Self::Uz,
            "vi" => Self::Vi,
            "wa" => Self::Wa,
            "zh" => Self::Zh,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Language);

/// A value of `locality_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LocalityMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl LocalityMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for LocalityMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for LocalityMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(LocalityMatch);

/// A value of `network_type`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NetworkType {
    /// "landline"
    Landline,
    /// "landline_premium"
    LandlinePremium,
    /// "landline_tollfree"
    LandlineTollfree,
    /// "mobile"
    Mobile,
    /// "mobile_or_landline"
    MobileOrLandline,
    /// "pager"
    Pager,
    /// "shared_cost"
    SharedCost,
    /// "uan"
    Uan,
    /// "unknown"
    Unknown,
    /// "virtual"
    Virtual,
    /// "voicemail"
    Voicemail,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl NetworkType {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Landline => "landline",
            Self::LandlinePremium => "landline_premium",
            Self::LandlineTollfree => "landline_tollfree",
            Self::Mobile => "mobile",
            Self::MobileOrLandline => "mobile_or_landline",
            Self::Pager => "pager",
            Self::SharedCost => "shared_cost",
            Self::Uan => "uan",
            Self::Unknown => "unknown",
            Self::Virtual => "virtual",
            Self::Voicemail => "voicemail",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for NetworkType {
    fn from(value: &str) -> Self {
        match value {
            "landline" => Self::Landline,
            "landline_premium" => Self::LandlinePremium,
            "landline_tollfree" => Self::LandlineTollfree,
            "mobile" => Self::Mobile,
            "mobile_or_landline" => Self::MobileOrLandline,
            "pager" => Self::Pager,
            "shared_cost" => Self::SharedCost,
            "uan" => Self::Uan,
            "unknown" => Self::Unknown,
            "virtual" => Self::Virtual,
            "voicemail" => Self::Voicemail,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for NetworkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(NetworkType);

/// A value of `org_vacant`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OrgVacant {
    /// ""
    Empty,
    /// "N"
    N,
    /// "Y"
    Y,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl OrgVacant {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::N => "N",
            Self::Y => "Y",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for OrgVacant {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "N" => Self::N,
            "Y" => Self::Y,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for OrgVacant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(OrgVacant);

/// A value of `organisation_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OrganisationMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl OrganisationMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for OrganisationMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for OrganisationMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(OrganisationMatch);

/// A value of `post_town_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PostTownMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl PostTownMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for PostTownMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for PostTownMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(PostTownMatch);

/// A value of `postcode_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PostcodeMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl PostcodeMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for PostcodeMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for PostcodeMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(PostcodeMatch);

/// A value of `postcode_type`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PostcodeType {
    /// ""
    Empty,
    /// "L"
    L,
    /// "S"
    S,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl PostcodeType {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::L => "L",
            Self::S => "S",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for PostcodeType {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "L" => Self::L,
            "S" => Self::S,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for PostcodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(PostcodeType);

/// A value of `premise_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PremiseMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl PremiseMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for PremiseMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for PremiseMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(PremiseMatch);

/// A value of `provincie`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Provincie {
    /// ""
    Empty,
    /// "Drenthe"
    Drenthe,
    /// "Flevoland"
    Flevoland,
    /// "Friesland"
    Friesland,
    /// "Gelderland"
    Gelderland,
    /// "Groningen"
    Groningen,
    /// "Limburg"
    Limburg,
    /// "Noord-Brabant"
    NoordBrabant,
    /// "Noord-Holland"
    NoordHolland,
    /// "Overijssel"
    Overijssel,
    /// "Utrecht"
    Utrecht,
    /// "Zeeland"
    Zeeland,
    /// "Zuid-Holland"
    ZuidHolland,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Provincie {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::Drenthe => "Drenthe",
            Self::Flevoland => "Flevoland",
            Self::Friesland => "Friesland",
            Self::Gelderland => "Gelderland",
            Self::Groningen => "Groningen",
            Self::Limburg => "Limburg",
            Self::NoordBrabant => "Noord-Brabant",
            Self::NoordHolland => "Noord-Holland",
            Self::Overijssel => "Overijssel",
            Self::Utrecht => "Utrecht",
            Self::Zeeland => "Zeeland",
            Self::ZuidHolland => "Zuid-Holland",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Provincie {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "Drenthe" => Self::Drenthe,
            "Flevoland" => Self::Flevoland,
            "Friesland" => Self::Friesland,
            "Gelderland" => Self::Gelderland,
            "Groningen" => Self::Groningen,
            "Limburg" => Self::Limburg,
            "Noord-Brabant" => Self::NoordBrabant,
            "Noord-Holland" => Self::NoordHolland,
            "Overijssel" => Self::Overijssel,
            "Utrecht" => Self::Utrecht,
            "Zeeland" => Self::Zeeland,
            "Zuid-Holland" => Self::ZuidHolland,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Provincie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Provincie);

/// A value of `record_type_code`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RecordTypeCode {
    /// ""
    Empty,
    /// "F"
    F,
    /// "G"
    G,
    /// "H"
    H,
    /// "M"
    M,
    /// "P"
    P,
    /// "R"
    R,
    /// "S"
    S,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl RecordTypeCode {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::M => "M",
            Self::P => "P",
            Self::R => "R",
            Self::S => "S",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for RecordTypeCode {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "F" => Self::F,
            "G" => Self::G,
            "H" => Self::H,
            "M" => Self::M,
            "P" => Self::P,
            "R" => Self::R,
            "S" => Self::S,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for RecordTypeCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(RecordTypeCode);

/// A value of `result`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EmailResult {
    /// "deliverable"
    Deliverable,
    /// "not_deliverable"
    NotDeliverable,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl EmailResult {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Deliverable => "deliverable",
            Self::NotDeliverable => "not_deliverable",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for EmailResult {
    fn from(value: &str) -> Self {
        match value {
            "deliverable" => Self::Deliverable,
            "not_deliverable" => Self::NotDeliverable,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for EmailResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(EmailResult);

/// A value of `script`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Script {
    /// "Hani"
    Hani,
    /// "Hira"
    Hira,
    /// "Latn"
    Latn,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Script {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Hani => "Hani",
            Self::Hira => "Hira",
            Self::Latn => "Latn",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Script {
    fn from(value: &str) -> Self {
        match value {
            "Hani" => Self::Hani,
            "Hira" => Self::Hira,
            "Latn" => Self::Latn,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Script);

/// A value of `thoroughfare_match`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ThoroughfareMatch {
    /// "FULL"
    Full,
    /// "INCORRECT"
    Incorrect,
    /// "MISSING"
    Missing,
    /// "NA"
    Na,
    /// "PARTIAL"
    Partial,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl ThoroughfareMatch {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Incorrect => "INCORRECT",
            Self::Missing => "MISSING",
            Self::Na => "NA",
            Self::Partial => "PARTIAL",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for ThoroughfareMatch {
    fn from(value: &str) -> Self {
        match value {
            "FULL" => Self::Full,
            "INCORRECT" => Self::Incorrect,
            "MISSING" => Self::Missing,
            "NA" => Self::Na,
            "PARTIAL" => Self::Partial,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for ThoroughfareMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(ThoroughfareMatch);

/// A value of `under_construction`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnderConstruction {
    /// ""
    Empty,
    /// "N"
    N,
    /// "Y"
    Y,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl UnderConstruction {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::N => "N",
            Self::Y => "Y",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for UnderConstruction {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "N" => Self::N,
            "Y" => Self::Y,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for UnderConstruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(UnderConstruction);

/// A value of `vacant`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Vacant {
    /// ""
    Empty,
    /// "N"
    N,
    /// "Y"
    Y,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl Vacant {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::N => "N",
            Self::Y => "Y",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for Vacant {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "N" => Self::N,
            "Y" => Self::Y,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for Vacant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(Vacant);

/// A value of `zip_classification_code`. Values this version does not know are kept in `Other`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ZipClassificationCode {
    /// ""
    Empty,
    /// "M"
    M,
    /// "P"
    P,
    /// "U"
    U,
    /// A value this version does not know, kept as sent. Never holds a value a named variant covers.
    Other(String),
}

impl ZipClassificationCode {
    /// The value as the API sends it.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::M => "M",
            Self::P => "P",
            Self::U => "U",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for ZipClassificationCode {
    fn from(value: &str) -> Self {
        match value {
            "" => Self::Empty,
            "M" => Self::M,
            "P" => Self::P,
            "U" => Self::U,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl std::fmt::Display for ZipClassificationCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

crate::runtime::open_enum!(ZipClassificationCode);
