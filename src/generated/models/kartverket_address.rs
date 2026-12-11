// Generated from the OpenAPI spec. Do not edit.

/// An address from Matrikkelen, Norway's official cadastre and address register, published by Kartverket (the Norwegian Mapping Authority).
///
/// Covers Norway (`NOR`) and Svalbard and Jan Mayen (`SJM`). Records come from the cadastre address, apartment level and road address files, so the fields available depend on which file the address came from. Any field which is not present is returned as an empty string `""`.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct KartverketAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Sent values: `"Norway"`, `"Svalbard and Jan Mayen"`.
    ///
    /// Always sent by the API.
    pub country: Option<super::Country>,
    /// 3 letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"NOR"`, `"SJM"`.
    ///
    /// Always sent by the API.
    pub country_iso: Option<super::CountryIso>,
    /// 2 letter country code (ISO 3166-1)
    ///
    ///
    /// Sent values: `"NO"`, `"SJ"`.
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<super::CountryIso2>,
    /// First address line. `adressetilleggsnavn` where present, otherwise the official address text without it.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Second address line. The official address text without `adressetilleggsnavn`, where line 1 carries that name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub line_2: Option<String>,
    /// Language represented by 2 letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// Number uniquely identifying the address within its street or farm. `nummer` and `bokstav` for a vegadresse, otherwise the cadastral `gardsnummer`/`bruksnummer`. Any `bruksenhetsnummer_tekst` is appended after a hyphen.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// The latitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. `51.5083983`.
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub latitude: Option<crate::StringOrNumber>,
    /// The longitude of the address or postcode (WGS84).
    ///
    /// Can be a positive or negative decimal. E.g. -0.1283983
    ///
    /// Returns an empty string if no location data is available.
    ///
    /// Always sent by the API.
    pub longitude: Option<crate::StringOrNumber>,
    /// Local identifier assigned by the data supplier.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub lokal_id: Option<String>,
    /// Kommune (municipality) number.
    ///
    ///
    /// Always sent by the API.
    pub kommunenummer: Option<String>,
    /// Kommune (municipality) name.
    ///
    ///
    /// Always sent by the API.
    pub kommunenavn: Option<String>,
    /// `vegadresse` = street address, `matrikkeladresse` = land registry address
    ///
    ///
    /// Always sent by the API.
    pub adressetype: Option<String>,
    /// A local place name used in a road address.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adressetilleggsnavn: Option<String>,
    /// Code for adressetilleggsnavn origin.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adressetilleggsnavn_kilde: Option<String>,
    /// Always sent by the API.
    pub adressekode: Option<crate::StringOrNumber>,
    /// Name of street, road, path, place or area entered in the land register.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adressenavn: Option<String>,
    /// Always sent by the API.
    pub nummer: Option<crate::StringOrNumber>,
    /// A subsequent letter that may be used in addition to a number.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bokstav: Option<String>,
    /// The number of a farm unit in the land register, unique within each municipality.
    ///
    ///
    /// Always sent by the API.
    pub gardsnummer: Option<i64>,
    /// A unique identification number automatically assigned to each individual unit within a farm.
    ///
    ///
    /// Always sent by the API.
    pub bruksnummer: Option<i64>,
    /// Always sent by the API.
    pub festenummer: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub seksjonsnummer: Option<crate::StringOrNumber>,
    /// Always sent by the API.
    pub undernummer: Option<crate::StringOrNumber>,
    /// Official address text without bruksenhetsnummer, unique within a kommune.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adresse_tekst: Option<String>,
    /// Official address text without bruksenhetsnummer and adressetilleggsnavn, unique within a kommune.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub adresse_tekst_uten_adressetilleggsnavn: Option<String>,
    /// Local identifier for a unit within a building.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bruksenhet_id: Option<String>,
    /// Unit number, e.g. an apartment in a multi-dwelling building.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub bruksenhetsnummer_tekst: Option<String>,
    /// Official address text with bruksenhetsnummer, unique within a kommune.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub offisiell_adresse_tekst: Option<String>,
    /// Official address text with bruksenhetsnummer and without adressetilleggsnavn, unique within a kommune.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub offisiell_adresse_tekst_uten_adressetilleggsnavn: Option<String>,
    /// EPSG code of the coordinate reference system used by `nord` and `oest`. `25833` = EUREF89 UTM zone 33.
    ///
    ///
    /// Always sent by the API.
    pub epsg_kode: Option<i64>,
    /// Northward (northing) coordinate of address, in the coordinate reference system given by `epsg_kode`.
    ///
    ///
    /// Always sent by the API.
    pub nord: Option<String>,
    /// Eastward (easting) coordinate of address, in the coordinate reference system given by `epsg_kode`.
    ///
    ///
    /// Always sent by the API.
    pub oest: Option<String>,
    /// Postal code.
    ///
    ///
    /// Always sent by the API.
    pub postnummer: Option<String>,
    /// Name of postal town according to Posten.
    ///
    ///
    /// Always sent by the API.
    pub poststed: Option<String>,
    /// Identifier consisting of 8 digits, where the first four are the kommunenummer, the next two are the delområdenummer and the last two indicate the grunnkrets.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub grunnkretsnummer: Option<String>,
    /// Official grunnkrets name from Statistics Norway (SSB).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub grunnkretsnavn: Option<String>,
    /// Unique 8 digit identifier of a parish.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub soknenummer: Option<String>,
    /// Parish name.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub soknenavn: Option<String>,
    /// Unique identifier of organisation in the Brønnøysund Register.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub organisasjonsnummer: Option<String>,
    /// 4 digit code for tettsted (urban settlement).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub tettstednummer: Option<String>,
    /// Name of tettsted (urban settlement).
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub tettstednavn: Option<String>,
    /// Always sent by the API.
    pub valgkretsnummer: Option<crate::StringOrNumber>,
    /// Name of constituency.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub valgkretsnavn: Option<String>,
    /// Date of last change to the object data.
    ///
    ///
    /// Always sent by the API.
    pub oppdateringsdato: Option<String>,
    /// Date of extraction from database.
    ///
    ///
    /// Always sent by the API.
    pub datauttaksdato: Option<String>,
    /// Address local identifier assigned by the data supplier.
    ///
    ///
    /// Always sent by the API.
    pub adresse_id: Option<String>,
    /// Address identifier realised as UUID managed by the cadastral system.
    ///
    ///
    /// Always sent by the API.
    pub uuid_adresse: Option<String>,
    /// Unit of usage identifier realised as UUID managed by the cadastral system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub uuid_bruksenhet: Option<String>,
    /// Local identifier for means of access to a property.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub atkomst_id: Option<String>,
    /// Identifier of the means of access to a property realised as UUID in the cadastral system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub uuid_atkomst: Option<String>,
    /// Northward coordinate of the means of access to a property.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub atkomst_nord: Option<String>,
    /// Eastward coordinate of the means of access to a property.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub atkomst_oest: Option<String>,
    /// Local identifier for means of access to a property in summer.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sommeratkomst_id: Option<String>,
    /// Identifier of the means of access to a property in summer realised as UUID in the cadastral system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub uuid_sommeratkomst: Option<String>,
    /// Northward coordinate of the means of access to a property in summer.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sommeratkomst_nord: Option<String>,
    /// Eastward coordinate of the means of access to a property in summer.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub sommeratkomst_oest: Option<String>,
    /// Local identifier for means of access to a property in winter.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub vinteratkomst_id: Option<String>,
    /// Identifier of the means of access to a property in winter realised as UUID in the cadastral system.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub uuid_vinteratkomst: Option<String>,
    /// Northward coordinate of the means of access to a property in winter.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub vinteratkomst_nord: Option<String>,
    /// Eastward coordinate of the means of access to a property in winter.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub vinteratkomst_oest: Option<String>,
    /// Name of county. Derived from `kommunenummer`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub fylke: Option<String>,
    /// Name of region. Derived from `fylke`.
    ///
    /// Can be empty string `""` if not present.
    ///
    ///
    /// Always sent by the API.
    pub landsdel: Option<String>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for KartverketAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            line_2: crate::runtime::take(&mut m, "line_2"),
            language: crate::runtime::take(&mut m, "language"),
            address: crate::runtime::take(&mut m, "address"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            lokal_id: crate::runtime::take(&mut m, "lokal_id"),
            kommunenummer: crate::runtime::take(&mut m, "kommunenummer"),
            kommunenavn: crate::runtime::take(&mut m, "kommunenavn"),
            adressetype: crate::runtime::take(&mut m, "adressetype"),
            adressetilleggsnavn: crate::runtime::take(&mut m, "adressetilleggsnavn"),
            adressetilleggsnavn_kilde: crate::runtime::take(&mut m, "adressetilleggsnavn_kilde"),
            adressekode: crate::runtime::take(&mut m, "adressekode"),
            adressenavn: crate::runtime::take(&mut m, "adressenavn"),
            nummer: crate::runtime::take(&mut m, "nummer"),
            bokstav: crate::runtime::take(&mut m, "bokstav"),
            gardsnummer: crate::runtime::take(&mut m, "gardsnummer"),
            bruksnummer: crate::runtime::take(&mut m, "bruksnummer"),
            festenummer: crate::runtime::take(&mut m, "festenummer"),
            seksjonsnummer: crate::runtime::take(&mut m, "seksjonsnummer"),
            undernummer: crate::runtime::take(&mut m, "undernummer"),
            adresse_tekst: crate::runtime::take(&mut m, "adresse_tekst"),
            adresse_tekst_uten_adressetilleggsnavn: crate::runtime::take(
                &mut m,
                "adresse_tekst_uten_adressetilleggsnavn",
            ),
            bruksenhet_id: crate::runtime::take(&mut m, "bruksenhet_id"),
            bruksenhetsnummer_tekst: crate::runtime::take(&mut m, "bruksenhetsnummer_tekst"),
            offisiell_adresse_tekst: crate::runtime::take(&mut m, "offisiell_adresse_tekst"),
            offisiell_adresse_tekst_uten_adressetilleggsnavn: crate::runtime::take(
                &mut m,
                "offisiell_adresse_tekst_uten_adressetilleggsnavn",
            ),
            epsg_kode: crate::runtime::take(&mut m, "epsg_kode"),
            nord: crate::runtime::take(&mut m, "nord"),
            oest: crate::runtime::take(&mut m, "oest"),
            postnummer: crate::runtime::take(&mut m, "postnummer"),
            poststed: crate::runtime::take(&mut m, "poststed"),
            grunnkretsnummer: crate::runtime::take(&mut m, "grunnkretsnummer"),
            grunnkretsnavn: crate::runtime::take(&mut m, "grunnkretsnavn"),
            soknenummer: crate::runtime::take(&mut m, "soknenummer"),
            soknenavn: crate::runtime::take(&mut m, "soknenavn"),
            organisasjonsnummer: crate::runtime::take(&mut m, "organisasjonsnummer"),
            tettstednummer: crate::runtime::take(&mut m, "tettstednummer"),
            tettstednavn: crate::runtime::take(&mut m, "tettstednavn"),
            valgkretsnummer: crate::runtime::take(&mut m, "valgkretsnummer"),
            valgkretsnavn: crate::runtime::take(&mut m, "valgkretsnavn"),
            oppdateringsdato: crate::runtime::take(&mut m, "oppdateringsdato"),
            datauttaksdato: crate::runtime::take(&mut m, "datauttaksdato"),
            adresse_id: crate::runtime::take(&mut m, "adresse_id"),
            uuid_adresse: crate::runtime::take(&mut m, "uuid_adresse"),
            uuid_bruksenhet: crate::runtime::take(&mut m, "uuid_bruksenhet"),
            atkomst_id: crate::runtime::take(&mut m, "atkomst_id"),
            uuid_atkomst: crate::runtime::take(&mut m, "uuid_atkomst"),
            atkomst_nord: crate::runtime::take(&mut m, "atkomst_nord"),
            atkomst_oest: crate::runtime::take(&mut m, "atkomst_oest"),
            sommeratkomst_id: crate::runtime::take(&mut m, "sommeratkomst_id"),
            uuid_sommeratkomst: crate::runtime::take(&mut m, "uuid_sommeratkomst"),
            sommeratkomst_nord: crate::runtime::take(&mut m, "sommeratkomst_nord"),
            sommeratkomst_oest: crate::runtime::take(&mut m, "sommeratkomst_oest"),
            vinteratkomst_id: crate::runtime::take(&mut m, "vinteratkomst_id"),
            uuid_vinteratkomst: crate::runtime::take(&mut m, "uuid_vinteratkomst"),
            vinteratkomst_nord: crate::runtime::take(&mut m, "vinteratkomst_nord"),
            vinteratkomst_oest: crate::runtime::take(&mut m, "vinteratkomst_oest"),
            fylke: crate::runtime::take(&mut m, "fylke"),
            landsdel: crate::runtime::take(&mut m, "landsdel"),
            extra: m,
        }
    }

    fn to_map(&self) -> serde_json::Map<String, serde_json::Value> {
        let mut m = self.extra.clone();
        crate::runtime::put(&mut m, "id", &self.id);
        crate::runtime::put(&mut m, "dataset", &self.dataset);
        crate::runtime::put(&mut m, "country", &self.country);
        crate::runtime::put(&mut m, "country_iso", &self.country_iso);
        crate::runtime::put(&mut m, "country_iso_2", &self.country_iso_2);
        crate::runtime::put(&mut m, "line_1", &self.line_1);
        crate::runtime::put(&mut m, "line_2", &self.line_2);
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "lokal_id", &self.lokal_id);
        crate::runtime::put(&mut m, "kommunenummer", &self.kommunenummer);
        crate::runtime::put(&mut m, "kommunenavn", &self.kommunenavn);
        crate::runtime::put(&mut m, "adressetype", &self.adressetype);
        crate::runtime::put(&mut m, "adressetilleggsnavn", &self.adressetilleggsnavn);
        crate::runtime::put(
            &mut m,
            "adressetilleggsnavn_kilde",
            &self.adressetilleggsnavn_kilde,
        );
        crate::runtime::put(&mut m, "adressekode", &self.adressekode);
        crate::runtime::put(&mut m, "adressenavn", &self.adressenavn);
        crate::runtime::put(&mut m, "nummer", &self.nummer);
        crate::runtime::put(&mut m, "bokstav", &self.bokstav);
        crate::runtime::put(&mut m, "gardsnummer", &self.gardsnummer);
        crate::runtime::put(&mut m, "bruksnummer", &self.bruksnummer);
        crate::runtime::put(&mut m, "festenummer", &self.festenummer);
        crate::runtime::put(&mut m, "seksjonsnummer", &self.seksjonsnummer);
        crate::runtime::put(&mut m, "undernummer", &self.undernummer);
        crate::runtime::put(&mut m, "adresse_tekst", &self.adresse_tekst);
        crate::runtime::put(
            &mut m,
            "adresse_tekst_uten_adressetilleggsnavn",
            &self.adresse_tekst_uten_adressetilleggsnavn,
        );
        crate::runtime::put(&mut m, "bruksenhet_id", &self.bruksenhet_id);
        crate::runtime::put(
            &mut m,
            "bruksenhetsnummer_tekst",
            &self.bruksenhetsnummer_tekst,
        );
        crate::runtime::put(
            &mut m,
            "offisiell_adresse_tekst",
            &self.offisiell_adresse_tekst,
        );
        crate::runtime::put(
            &mut m,
            "offisiell_adresse_tekst_uten_adressetilleggsnavn",
            &self.offisiell_adresse_tekst_uten_adressetilleggsnavn,
        );
        crate::runtime::put(&mut m, "epsg_kode", &self.epsg_kode);
        crate::runtime::put(&mut m, "nord", &self.nord);
        crate::runtime::put(&mut m, "oest", &self.oest);
        crate::runtime::put(&mut m, "postnummer", &self.postnummer);
        crate::runtime::put(&mut m, "poststed", &self.poststed);
        crate::runtime::put(&mut m, "grunnkretsnummer", &self.grunnkretsnummer);
        crate::runtime::put(&mut m, "grunnkretsnavn", &self.grunnkretsnavn);
        crate::runtime::put(&mut m, "soknenummer", &self.soknenummer);
        crate::runtime::put(&mut m, "soknenavn", &self.soknenavn);
        crate::runtime::put(&mut m, "organisasjonsnummer", &self.organisasjonsnummer);
        crate::runtime::put(&mut m, "tettstednummer", &self.tettstednummer);
        crate::runtime::put(&mut m, "tettstednavn", &self.tettstednavn);
        crate::runtime::put(&mut m, "valgkretsnummer", &self.valgkretsnummer);
        crate::runtime::put(&mut m, "valgkretsnavn", &self.valgkretsnavn);
        crate::runtime::put(&mut m, "oppdateringsdato", &self.oppdateringsdato);
        crate::runtime::put(&mut m, "datauttaksdato", &self.datauttaksdato);
        crate::runtime::put(&mut m, "adresse_id", &self.adresse_id);
        crate::runtime::put(&mut m, "uuid_adresse", &self.uuid_adresse);
        crate::runtime::put(&mut m, "uuid_bruksenhet", &self.uuid_bruksenhet);
        crate::runtime::put(&mut m, "atkomst_id", &self.atkomst_id);
        crate::runtime::put(&mut m, "uuid_atkomst", &self.uuid_atkomst);
        crate::runtime::put(&mut m, "atkomst_nord", &self.atkomst_nord);
        crate::runtime::put(&mut m, "atkomst_oest", &self.atkomst_oest);
        crate::runtime::put(&mut m, "sommeratkomst_id", &self.sommeratkomst_id);
        crate::runtime::put(&mut m, "uuid_sommeratkomst", &self.uuid_sommeratkomst);
        crate::runtime::put(&mut m, "sommeratkomst_nord", &self.sommeratkomst_nord);
        crate::runtime::put(&mut m, "sommeratkomst_oest", &self.sommeratkomst_oest);
        crate::runtime::put(&mut m, "vinteratkomst_id", &self.vinteratkomst_id);
        crate::runtime::put(&mut m, "uuid_vinteratkomst", &self.uuid_vinteratkomst);
        crate::runtime::put(&mut m, "vinteratkomst_nord", &self.vinteratkomst_nord);
        crate::runtime::put(&mut m, "vinteratkomst_oest", &self.vinteratkomst_oest);
        crate::runtime::put(&mut m, "fylke", &self.fylke);
        crate::runtime::put(&mut m, "landsdel", &self.landsdel);
        m
    }
}

crate::runtime::object_serde!(KartverketAddress);
