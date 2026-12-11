// Generated from the OpenAPI spec. Do not edit.

/// A Netherlands address as recorded in the Kadaster BAG (Basisregistratie Adressen en Gebouwen), the Dutch national register of addresses and buildings.
///
/// Fields are grouped by the BAG object they originate from: the verblijfsobject (unprefixed) and the related `nummeraanduidingen_`, `pand_`, `openbare_ruimte_` and `woonplaats_` objects.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct KadasterAddress {
    /// Globally unique internally generated identifier for an address
    ///
    /// Always sent by the API.
    pub id: Option<String>,
    /// Dataset the address originates from.
    ///
    ///
    /// Always sent by the API.
    pub dataset: Option<String>,
    /// Full country names (ISO 3166)
    ///
    ///
    /// Always sent by the API.
    pub country: Option<String>,
    /// 3 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso: Option<String>,
    /// 2 letter country code (ISO 3166-1)
    ///
    ///
    /// Always sent by the API.
    pub country_iso_2: Option<String>,
    /// First address line: street name followed by house number.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub line_1: Option<String>,
    /// Language represented by 2 letter ISO Code (639-1)
    ///
    ///
    /// Always sent by the API.
    pub language: Option<String>,
    /// House number, uniquely identifying the address along the specified street. Combines huisnummer, huisletter and huisnummertoevoeging.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub address: Option<String>,
    /// The unique identifier of a BAG verblijfsobject.
    ///
    ///
    /// Always sent by the API.
    pub identificatie: Option<String>,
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
    /// The purpose of use of the verblijfsobject. E.g. `woonfunctie` (residential), `kantoorfunctie` (office), `winkelfunctie` (retail).
    ///
    ///
    /// Always sent by the API.
    pub gebruiksdoel: Option<String>,
    /// The floor area of the verblijfsobject in square metres.
    ///
    ///
    /// Always sent by the API.
    pub oppervlakte: Option<i64>,
    /// Verblijfsobject status. E.g. `Verblijfsobject in gebruik` (in use).
    ///
    ///
    /// Always sent by the API.
    pub status: Option<String>,
    /// Indicates that a verblijfsobject has been included in the registry as a result of an observation, without there being a regular source document for this inclusion at the time of registration.
    ///
    ///
    /// Always sent by the API.
    pub geconstateerd: Option<bool>,
    /// Date on which the verblijfsobject source document was created.
    ///
    ///
    /// Always sent by the API.
    pub documentdatum: Option<String>,
    /// The unique identifier of the verblijfsobject source document.
    ///
    ///
    /// Always sent by the API.
    pub documentnummer: Option<String>,
    /// Always sent by the API.
    pub voorkomenidentificatie: Option<crate::StringOrNumber>,
    /// The time at which a version of a verblijfsobject is valid in reality in accordance with the effective date in the source document. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub begin_geldigheid: Option<String>,
    /// The time at which a version of a verblijfsobject is no longer valid in reality. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub eind_geldigheid: Option<String>,
    /// The time at which a version of a verblijfsobject is registered by the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub tijdstip_registratie: Option<String>,
    /// The time at which a version of a verblijfsobject is no longer valid according to the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub eind_registratie: Option<String>,
    /// The time at which a version of a verblijfsobject is registered in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub tijdstip_registratie_lv: Option<String>,
    /// The time at which a version of a verblijfsobject is no longer valid in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub tijdstip_eind_registratie_lv: Option<String>,
    /// The unique identifier of a BAG nummeraanduidingen object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_identificatie: Option<String>,
    /// The house number assigned to a nummeraanduiding object by or on behalf of the municipal council.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_huisnummer: Option<String>,
    /// A further addition to a house number, or to a combination of house number and house letter, granted by or on behalf of the municipal council with regard to a nummeraanduiding object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_huisnummertoevoeging: Option<String>,
    /// An addition to a house number in the form of an alphanumeric character assigned by or on behalf of the municipal council with regard to a nummeraanduiding object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_huisletter: Option<String>,
    /// A code determined by PostNL associated with a specific combination of a street name and a house number. Normalised to `1234 AB`.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_postcode: Option<String>,
    /// The nature of the nummeraanduiding object. Currently always `Verblijfsobject`.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_type_adresseerbaar_object: Option<String>,
    /// The status of the nummeraanduiding object. E.g. `Naamgeving uitgegeven` (name issued), `Naamgeving ingetrokken` (name withdrawn).
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_status: Option<String>,
    /// Indicates that a nummeraanduidingen object has been included in the registry as a result of an observation, without there being a regular source document for this inclusion at the time of registration.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_geconstateerd: Option<bool>,
    /// Date on which the nummeraanduidingen object source document was created. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_documentdatum: Option<String>,
    /// The unique identifier of the nummeraanduidingen object source document.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_documentnummer: Option<String>,
    /// Always sent by the API.
    pub nummeraanduidingen_voorkomenidentificatie: Option<crate::StringOrNumber>,
    /// The time at which a version of a nummeraanduidingen object is valid in reality in accordance with the effective date in the source document. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_begin_geldigheid: Option<String>,
    /// The time at which a version of a nummeraanduidingen object is no longer valid in reality. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_eind_geldigheid: Option<String>,
    /// The time at which a version of a nummeraanduidingen object is registered by the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_tijdstip_registratie: Option<String>,
    /// The time at which a version of a nummeraanduidingen object is no longer valid according to the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_eind_registratie: Option<String>,
    /// The time at which a version of a nummeraanduidingen object is registered in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_tijdstip_registratie_lv: Option<String>,
    /// The time at which a version of a nummeraanduidingen object is no longer valid in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub nummeraanduidingen_tijdstip_eind_registratie_lv: Option<String>,
    /// The unique identifier of a BAG pand object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_identificatie: Option<String>,
    /// Always sent by the API.
    pub pand_oorspronkelijk_bouwjaar: Option<crate::StringOrNumber>,
    /// The status of the pand object. E.g. `Pand in gebruik` (building in use).
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_status: Option<String>,
    /// Indicates that a pand object has been included in the registry as a result of an observation, without there being a regular source document for this inclusion at the time of registration.
    ///
    ///
    /// Always sent by the API.
    pub pand_geconstateerd: Option<bool>,
    /// Date on which the pand object source document was created. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_documentdatum: Option<String>,
    /// The unique identifier of the pand object source document.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_documentnummer: Option<String>,
    /// Always sent by the API.
    pub pand_voorkomenidentificatie: Option<crate::StringOrNumber>,
    /// The time at which a version of a pand object is valid in reality in accordance with the effective date in the source document. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_begin_geldigheid: Option<String>,
    /// The time at which a version of a pand object is no longer valid in reality. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_eind_geldigheid: Option<String>,
    /// The time at which a version of a pand object is registered by the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_tijdstip_registratie: Option<String>,
    /// The time at which a version of a pand object is no longer valid according to the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_eind_registratie: Option<String>,
    /// The time at which a version of a pand object is registered in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_tijdstip_registratie_lv: Option<String>,
    /// The time at which a version of a pand object is no longer valid in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub pand_tijdstip_eind_registratie_lv: Option<String>,
    /// The unique identifier of a BAG openbare ruimte object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_identificatie: Option<String>,
    /// The name assigned to an openbare ruimte object by or on behalf of the municipal council. Usually the street name.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_naam: Option<String>,
    /// The nature of the openbare ruimte object. E.g. `Weg` (road), `Water`, `Spoorbaan` (railway).
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_type: Option<String>,
    /// The status of the openbare ruimte object. E.g. `Naamgeving uitgegeven` (name issued).
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_status: Option<String>,
    /// Indicates that an openbare ruimte object has been included in the registry as a result of an observation, without there being a regular source document for this inclusion at the time of registration.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_geconstateerd: Option<bool>,
    /// Date on which the openbare ruimte object source document was created. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_documentdatum: Option<String>,
    /// The unique identifier of the openbare ruimte object source document.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_documentnummer: Option<String>,
    /// Always sent by the API.
    pub openbare_ruimte_voorkomenidentificatie: Option<crate::StringOrNumber>,
    /// The time at which a version of an openbare ruimte object is valid in reality in accordance with the effective date in the source document. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_begin_geldigheid: Option<String>,
    /// The time at which a version of an openbare ruimte object is no longer valid in reality. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_eind_geldigheid: Option<String>,
    /// The time at which a version of an openbare ruimte object is registered by the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_tijdstip_registratie: Option<String>,
    /// The time at which a version of an openbare ruimte object is no longer valid according to the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_eind_registratie: Option<String>,
    /// The time at which a version of an openbare ruimte object is registered in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_tijdstip_registratie_lv: Option<String>,
    /// The time at which a version of an openbare ruimte object is no longer valid in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_tijdstip_eind_registratie_lv: Option<String>,
    /// An abbreviated name assigned to an openbare ruimte object if its name is longer than 24 characters.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub openbare_ruimte_verkorte_naam: Option<String>,
    /// The unique identifier of a BAG woonplaats object.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_identificatie: Option<String>,
    /// The name assigned to a woonplaats object by or on behalf of the municipal council. The town or city name.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_naam: Option<String>,
    /// The status of the woonplaats object. E.g. `Woonplaats aangewezen` (place of residence designated).
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_status: Option<String>,
    /// Indicates that a woonplaats object has been included in the registry as a result of an observation, without there being a regular source document for this inclusion at the time of registration.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_geconstateerd: Option<bool>,
    /// Date on which the woonplaats object source document was created. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_documentdatum: Option<String>,
    /// The unique identifier of the woonplaats object source document.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_documentnummer: Option<String>,
    /// Always sent by the API.
    pub woonplaats_voorkomenidentificatie: Option<crate::StringOrNumber>,
    /// The time at which a version of a woonplaats object is valid in reality in accordance with the effective date in the source document. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_begin_geldigheid: Option<String>,
    /// The time at which a version of a woonplaats object is no longer valid in reality. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_eind_geldigheid: Option<String>,
    /// The time at which a version of a woonplaats object is registered by the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_tijdstip_registratie: Option<String>,
    /// The time at which a version of a woonplaats object is no longer valid according to the bronhouder. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_eind_registratie: Option<String>,
    /// The time at which a version of a woonplaats object is registered in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_tijdstip_registratie_lv: Option<String>,
    /// The time at which a version of a woonplaats object is no longer valid in the Landelijke Voorziening BAG. ISO 8601 timestamp.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub woonplaats_tijdstip_eind_registratie_lv: Option<String>,
    /// Province the address falls in, derived from the postcode.
    ///
    /// Empty string `""` if not available.
    ///
    ///
    /// Always sent by the API.
    pub provincie: Option<super::Provincie>,
    /// Keys this type does not declare, and declared keys whose value had an unexpected type.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl crate::runtime::Object for KadasterAddress {
    fn from_map(mut m: serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            id: crate::runtime::take(&mut m, "id"),
            dataset: crate::runtime::take(&mut m, "dataset"),
            country: crate::runtime::take(&mut m, "country"),
            country_iso: crate::runtime::take(&mut m, "country_iso"),
            country_iso_2: crate::runtime::take(&mut m, "country_iso_2"),
            line_1: crate::runtime::take(&mut m, "line_1"),
            language: crate::runtime::take(&mut m, "language"),
            address: crate::runtime::take(&mut m, "address"),
            identificatie: crate::runtime::take(&mut m, "identificatie"),
            latitude: crate::runtime::take(&mut m, "latitude"),
            longitude: crate::runtime::take(&mut m, "longitude"),
            gebruiksdoel: crate::runtime::take(&mut m, "gebruiksdoel"),
            oppervlakte: crate::runtime::take(&mut m, "oppervlakte"),
            status: crate::runtime::take(&mut m, "status"),
            geconstateerd: crate::runtime::take(&mut m, "geconstateerd"),
            documentdatum: crate::runtime::take(&mut m, "documentdatum"),
            documentnummer: crate::runtime::take(&mut m, "documentnummer"),
            voorkomenidentificatie: crate::runtime::take(&mut m, "voorkomenidentificatie"),
            begin_geldigheid: crate::runtime::take(&mut m, "begin_geldigheid"),
            eind_geldigheid: crate::runtime::take(&mut m, "eind_geldigheid"),
            tijdstip_registratie: crate::runtime::take(&mut m, "tijdstip_registratie"),
            eind_registratie: crate::runtime::take(&mut m, "eind_registratie"),
            tijdstip_registratie_lv: crate::runtime::take(&mut m, "tijdstip_registratie_lv"),
            tijdstip_eind_registratie_lv: crate::runtime::take(
                &mut m,
                "tijdstip_eind_registratie_lv",
            ),
            nummeraanduidingen_identificatie: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_identificatie",
            ),
            nummeraanduidingen_huisnummer: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_huisnummer",
            ),
            nummeraanduidingen_huisnummertoevoeging: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_huisnummertoevoeging",
            ),
            nummeraanduidingen_huisletter: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_huisletter",
            ),
            nummeraanduidingen_postcode: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_postcode",
            ),
            nummeraanduidingen_type_adresseerbaar_object: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_type_adresseerbaar_object",
            ),
            nummeraanduidingen_status: crate::runtime::take(&mut m, "nummeraanduidingen_status"),
            nummeraanduidingen_geconstateerd: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_geconstateerd",
            ),
            nummeraanduidingen_documentdatum: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_documentdatum",
            ),
            nummeraanduidingen_documentnummer: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_documentnummer",
            ),
            nummeraanduidingen_voorkomenidentificatie: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_voorkomenidentificatie",
            ),
            nummeraanduidingen_begin_geldigheid: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_begin_geldigheid",
            ),
            nummeraanduidingen_eind_geldigheid: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_eind_geldigheid",
            ),
            nummeraanduidingen_tijdstip_registratie: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_tijdstip_registratie",
            ),
            nummeraanduidingen_eind_registratie: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_eind_registratie",
            ),
            nummeraanduidingen_tijdstip_registratie_lv: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_tijdstip_registratie_lv",
            ),
            nummeraanduidingen_tijdstip_eind_registratie_lv: crate::runtime::take(
                &mut m,
                "nummeraanduidingen_tijdstip_eind_registratie_lv",
            ),
            pand_identificatie: crate::runtime::take(&mut m, "pand_identificatie"),
            pand_oorspronkelijk_bouwjaar: crate::runtime::take(
                &mut m,
                "pand_oorspronkelijk_bouwjaar",
            ),
            pand_status: crate::runtime::take(&mut m, "pand_status"),
            pand_geconstateerd: crate::runtime::take(&mut m, "pand_geconstateerd"),
            pand_documentdatum: crate::runtime::take(&mut m, "pand_documentdatum"),
            pand_documentnummer: crate::runtime::take(&mut m, "pand_documentnummer"),
            pand_voorkomenidentificatie: crate::runtime::take(
                &mut m,
                "pand_voorkomenidentificatie",
            ),
            pand_begin_geldigheid: crate::runtime::take(&mut m, "pand_begin_geldigheid"),
            pand_eind_geldigheid: crate::runtime::take(&mut m, "pand_eind_geldigheid"),
            pand_tijdstip_registratie: crate::runtime::take(&mut m, "pand_tijdstip_registratie"),
            pand_eind_registratie: crate::runtime::take(&mut m, "pand_eind_registratie"),
            pand_tijdstip_registratie_lv: crate::runtime::take(
                &mut m,
                "pand_tijdstip_registratie_lv",
            ),
            pand_tijdstip_eind_registratie_lv: crate::runtime::take(
                &mut m,
                "pand_tijdstip_eind_registratie_lv",
            ),
            openbare_ruimte_identificatie: crate::runtime::take(
                &mut m,
                "openbare_ruimte_identificatie",
            ),
            openbare_ruimte_naam: crate::runtime::take(&mut m, "openbare_ruimte_naam"),
            openbare_ruimte_type: crate::runtime::take(&mut m, "openbare_ruimte_type"),
            openbare_ruimte_status: crate::runtime::take(&mut m, "openbare_ruimte_status"),
            openbare_ruimte_geconstateerd: crate::runtime::take(
                &mut m,
                "openbare_ruimte_geconstateerd",
            ),
            openbare_ruimte_documentdatum: crate::runtime::take(
                &mut m,
                "openbare_ruimte_documentdatum",
            ),
            openbare_ruimte_documentnummer: crate::runtime::take(
                &mut m,
                "openbare_ruimte_documentnummer",
            ),
            openbare_ruimte_voorkomenidentificatie: crate::runtime::take(
                &mut m,
                "openbare_ruimte_voorkomenidentificatie",
            ),
            openbare_ruimte_begin_geldigheid: crate::runtime::take(
                &mut m,
                "openbare_ruimte_begin_geldigheid",
            ),
            openbare_ruimte_eind_geldigheid: crate::runtime::take(
                &mut m,
                "openbare_ruimte_eind_geldigheid",
            ),
            openbare_ruimte_tijdstip_registratie: crate::runtime::take(
                &mut m,
                "openbare_ruimte_tijdstip_registratie",
            ),
            openbare_ruimte_eind_registratie: crate::runtime::take(
                &mut m,
                "openbare_ruimte_eind_registratie",
            ),
            openbare_ruimte_tijdstip_registratie_lv: crate::runtime::take(
                &mut m,
                "openbare_ruimte_tijdstip_registratie_lv",
            ),
            openbare_ruimte_tijdstip_eind_registratie_lv: crate::runtime::take(
                &mut m,
                "openbare_ruimte_tijdstip_eind_registratie_lv",
            ),
            openbare_ruimte_verkorte_naam: crate::runtime::take(
                &mut m,
                "openbare_ruimte_verkorte_naam",
            ),
            woonplaats_identificatie: crate::runtime::take(&mut m, "woonplaats_identificatie"),
            woonplaats_naam: crate::runtime::take(&mut m, "woonplaats_naam"),
            woonplaats_status: crate::runtime::take(&mut m, "woonplaats_status"),
            woonplaats_geconstateerd: crate::runtime::take(&mut m, "woonplaats_geconstateerd"),
            woonplaats_documentdatum: crate::runtime::take(&mut m, "woonplaats_documentdatum"),
            woonplaats_documentnummer: crate::runtime::take(&mut m, "woonplaats_documentnummer"),
            woonplaats_voorkomenidentificatie: crate::runtime::take(
                &mut m,
                "woonplaats_voorkomenidentificatie",
            ),
            woonplaats_begin_geldigheid: crate::runtime::take(
                &mut m,
                "woonplaats_begin_geldigheid",
            ),
            woonplaats_eind_geldigheid: crate::runtime::take(&mut m, "woonplaats_eind_geldigheid"),
            woonplaats_tijdstip_registratie: crate::runtime::take(
                &mut m,
                "woonplaats_tijdstip_registratie",
            ),
            woonplaats_eind_registratie: crate::runtime::take(
                &mut m,
                "woonplaats_eind_registratie",
            ),
            woonplaats_tijdstip_registratie_lv: crate::runtime::take(
                &mut m,
                "woonplaats_tijdstip_registratie_lv",
            ),
            woonplaats_tijdstip_eind_registratie_lv: crate::runtime::take(
                &mut m,
                "woonplaats_tijdstip_eind_registratie_lv",
            ),
            provincie: crate::runtime::take(&mut m, "provincie"),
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
        crate::runtime::put(&mut m, "language", &self.language);
        crate::runtime::put(&mut m, "address", &self.address);
        crate::runtime::put(&mut m, "identificatie", &self.identificatie);
        crate::runtime::put(&mut m, "latitude", &self.latitude);
        crate::runtime::put(&mut m, "longitude", &self.longitude);
        crate::runtime::put(&mut m, "gebruiksdoel", &self.gebruiksdoel);
        crate::runtime::put(&mut m, "oppervlakte", &self.oppervlakte);
        crate::runtime::put(&mut m, "status", &self.status);
        crate::runtime::put(&mut m, "geconstateerd", &self.geconstateerd);
        crate::runtime::put(&mut m, "documentdatum", &self.documentdatum);
        crate::runtime::put(&mut m, "documentnummer", &self.documentnummer);
        crate::runtime::put(
            &mut m,
            "voorkomenidentificatie",
            &self.voorkomenidentificatie,
        );
        crate::runtime::put(&mut m, "begin_geldigheid", &self.begin_geldigheid);
        crate::runtime::put(&mut m, "eind_geldigheid", &self.eind_geldigheid);
        crate::runtime::put(&mut m, "tijdstip_registratie", &self.tijdstip_registratie);
        crate::runtime::put(&mut m, "eind_registratie", &self.eind_registratie);
        crate::runtime::put(
            &mut m,
            "tijdstip_registratie_lv",
            &self.tijdstip_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "tijdstip_eind_registratie_lv",
            &self.tijdstip_eind_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_identificatie",
            &self.nummeraanduidingen_identificatie,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_huisnummer",
            &self.nummeraanduidingen_huisnummer,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_huisnummertoevoeging",
            &self.nummeraanduidingen_huisnummertoevoeging,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_huisletter",
            &self.nummeraanduidingen_huisletter,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_postcode",
            &self.nummeraanduidingen_postcode,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_type_adresseerbaar_object",
            &self.nummeraanduidingen_type_adresseerbaar_object,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_status",
            &self.nummeraanduidingen_status,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_geconstateerd",
            &self.nummeraanduidingen_geconstateerd,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_documentdatum",
            &self.nummeraanduidingen_documentdatum,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_documentnummer",
            &self.nummeraanduidingen_documentnummer,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_voorkomenidentificatie",
            &self.nummeraanduidingen_voorkomenidentificatie,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_begin_geldigheid",
            &self.nummeraanduidingen_begin_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_eind_geldigheid",
            &self.nummeraanduidingen_eind_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_tijdstip_registratie",
            &self.nummeraanduidingen_tijdstip_registratie,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_eind_registratie",
            &self.nummeraanduidingen_eind_registratie,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_tijdstip_registratie_lv",
            &self.nummeraanduidingen_tijdstip_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "nummeraanduidingen_tijdstip_eind_registratie_lv",
            &self.nummeraanduidingen_tijdstip_eind_registratie_lv,
        );
        crate::runtime::put(&mut m, "pand_identificatie", &self.pand_identificatie);
        crate::runtime::put(
            &mut m,
            "pand_oorspronkelijk_bouwjaar",
            &self.pand_oorspronkelijk_bouwjaar,
        );
        crate::runtime::put(&mut m, "pand_status", &self.pand_status);
        crate::runtime::put(&mut m, "pand_geconstateerd", &self.pand_geconstateerd);
        crate::runtime::put(&mut m, "pand_documentdatum", &self.pand_documentdatum);
        crate::runtime::put(&mut m, "pand_documentnummer", &self.pand_documentnummer);
        crate::runtime::put(
            &mut m,
            "pand_voorkomenidentificatie",
            &self.pand_voorkomenidentificatie,
        );
        crate::runtime::put(&mut m, "pand_begin_geldigheid", &self.pand_begin_geldigheid);
        crate::runtime::put(&mut m, "pand_eind_geldigheid", &self.pand_eind_geldigheid);
        crate::runtime::put(
            &mut m,
            "pand_tijdstip_registratie",
            &self.pand_tijdstip_registratie,
        );
        crate::runtime::put(&mut m, "pand_eind_registratie", &self.pand_eind_registratie);
        crate::runtime::put(
            &mut m,
            "pand_tijdstip_registratie_lv",
            &self.pand_tijdstip_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "pand_tijdstip_eind_registratie_lv",
            &self.pand_tijdstip_eind_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_identificatie",
            &self.openbare_ruimte_identificatie,
        );
        crate::runtime::put(&mut m, "openbare_ruimte_naam", &self.openbare_ruimte_naam);
        crate::runtime::put(&mut m, "openbare_ruimte_type", &self.openbare_ruimte_type);
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_status",
            &self.openbare_ruimte_status,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_geconstateerd",
            &self.openbare_ruimte_geconstateerd,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_documentdatum",
            &self.openbare_ruimte_documentdatum,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_documentnummer",
            &self.openbare_ruimte_documentnummer,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_voorkomenidentificatie",
            &self.openbare_ruimte_voorkomenidentificatie,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_begin_geldigheid",
            &self.openbare_ruimte_begin_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_eind_geldigheid",
            &self.openbare_ruimte_eind_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_tijdstip_registratie",
            &self.openbare_ruimte_tijdstip_registratie,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_eind_registratie",
            &self.openbare_ruimte_eind_registratie,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_tijdstip_registratie_lv",
            &self.openbare_ruimte_tijdstip_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_tijdstip_eind_registratie_lv",
            &self.openbare_ruimte_tijdstip_eind_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "openbare_ruimte_verkorte_naam",
            &self.openbare_ruimte_verkorte_naam,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_identificatie",
            &self.woonplaats_identificatie,
        );
        crate::runtime::put(&mut m, "woonplaats_naam", &self.woonplaats_naam);
        crate::runtime::put(&mut m, "woonplaats_status", &self.woonplaats_status);
        crate::runtime::put(
            &mut m,
            "woonplaats_geconstateerd",
            &self.woonplaats_geconstateerd,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_documentdatum",
            &self.woonplaats_documentdatum,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_documentnummer",
            &self.woonplaats_documentnummer,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_voorkomenidentificatie",
            &self.woonplaats_voorkomenidentificatie,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_begin_geldigheid",
            &self.woonplaats_begin_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_eind_geldigheid",
            &self.woonplaats_eind_geldigheid,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_tijdstip_registratie",
            &self.woonplaats_tijdstip_registratie,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_eind_registratie",
            &self.woonplaats_eind_registratie,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_tijdstip_registratie_lv",
            &self.woonplaats_tijdstip_registratie_lv,
        );
        crate::runtime::put(
            &mut m,
            "woonplaats_tijdstip_eind_registratie_lv",
            &self.woonplaats_tijdstip_eind_registratie_lv,
        );
        crate::runtime::put(&mut m, "provincie", &self.provincie);
        m
    }
}

crate::runtime::object_serde!(KadasterAddress);
